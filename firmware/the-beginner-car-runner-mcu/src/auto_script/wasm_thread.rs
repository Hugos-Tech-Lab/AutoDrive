use std::{
    ffi::c_void,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicU32, AtomicUsize, Ordering},
        mpsc::Receiver,
    },
};

use crate::{
    auto_script::{
        atomic_auto_script_state::AtomicAutoScriptState, cancellation_token::CancellationToken,
        exposed_functions::TheBeginnerCarExports,
    },
    logger::LogBuffer,
    the_beginner_car_hardware::TheBeginnerCarHardware,
    uptime_in_ms::uptime_in_ms,
};
use anyhow::{Context, Result, anyhow};
use log::{error, info};
use the_beginner_car_spi_protocol::AutoScriptRunnerState;
use the_beginner_car_wasm_protocol::host::host_functions;
use wamr_rust_sdk::{
    function::Function,
    instance::Instance,
    module::Module,
    runtime::Runtime,
    sys::{
        mem_alloc_info_t, wasm_runtime_get_exec_env_singleton, wasm_runtime_get_mem_alloc_info,
        wasm_runtime_set_custom_data,
    },
};

pub enum WasmThreadCommand {
    Run { data: Vec<u8> },
}

pub struct WasmData {
    pub ct: CancellationToken,
    pub hardware: Arc<TheBeginnerCarHardware>,
    pub last_host_fn_call_ticks_ms: Arc<AtomicU32>,
    pub putchar_stdout_buf: Vec<u8>,
}

impl Drop for WasmData {
    fn drop(&mut self) {
        // OnBoardLed::set_color(RGB8 { r: 0, g: 0, b: 0 })
    }
}

pub struct WasmThread {
    hardware: Arc<TheBeginnerCarHardware>,
    runtime: Rc<Runtime>,
    on_stopped_running: Box<dyn Fn() + Send + 'static>,
    ct: CancellationToken,
    active_wasm_instance: Arc<AtomicUsize>,
    last_host_fn_call_ticks_ms: Arc<AtomicU32>,
    state: Arc<AtomicAutoScriptState>,
    log_buffer: LogBuffer,
}

fn log_runtime_pool_stats(tag: &str) {
    let mut info = mem_alloc_info_t {
        total_size: 0,
        total_free_size: 0,
        highmark_size: 0,
    };
    let ok = unsafe { wasm_runtime_get_mem_alloc_info(&mut info) };
    dbg!(ok);
    if ok {
        info!(
            "[{}] runtime_pool: total={} B, free={} B, peak_used={} B",
            tag, info.total_size, info.total_free_size, info.highmark_size
        );
    }
}

impl WasmThread {
    pub fn new(
        hardware: Arc<TheBeginnerCarHardware>,
        active_wasm_instance: Arc<AtomicUsize>,
        on_stopped_running: impl Fn() + Send + 'static,
        last_host_fn_call_ticks_ms: Arc<AtomicU32>,
        state: Arc<AtomicAutoScriptState>,
        log_buffer: LogBuffer,
        ct: CancellationToken,
    ) -> Result<Self> {
        let runtime_pool = vec![0u8; 1024 * 1024].into_boxed_slice();
        // 64kb is one page
        // ~1kb for static strings
        // ~1kb for allocator header
        let linear_pool = vec![0u8; 1024 * 1024].into_boxed_slice();

        let mut runtime = Runtime::builder().use_memory_pool(runtime_pool, linear_pool);

        for native_sybol in host_functions::<TheBeginnerCarExports>() {
            runtime = runtime.register_host_function(native_sybol.f_name, native_sybol.f_pointer)
        }
        let runtime = runtime.build()?;

        log_runtime_pool_stats("init");

        Ok(Self {
            hardware,
            runtime: Rc::new(runtime),
            ct,
            on_stopped_running: Box::new(on_stopped_running),
            last_host_fn_call_ticks_ms,
            active_wasm_instance,
            state,
            log_buffer,
        })
    }

    pub fn listen(&mut self, receiver: &Receiver<WasmThreadCommand>) -> Result<()> {
        info!("WASM runtime started listening for requests.");
        loop {
            match receiver.recv() {
                Ok(command) => match command {
                    WasmThreadCommand::Run { data } => {
                        let ret = self.run(data, self.log_buffer.clone(), self.ct.clone());
                        if let Err(ret) = ret {
                            error!("{:?}", ret);
                        }
                        self.state.store(AutoScriptRunnerState::Exited);

                        (self.on_stopped_running)();
                    }
                },
                Err(error) => {
                    return Err(anyhow!("error listening in wasm thread: {:?}", error));
                }
            }
        }
    }

    pub fn run(
        &mut self,
        data: Vec<u8>,
        log_buffer: LogBuffer,
        ct: CancellationToken,
    ) -> Result<()> {
        info!(
            "WasmThread::run start: wasm_bytes_len={}, hdr={:02x?}",
            data.len(),
            &data[..data.len().min(8)]
        );
        log_runtime_pool_stats("before_module");

        self.state.store(AutoScriptRunnerState::CreatingWasmModule);

        let module = Module::from_vec(self.runtime.clone(), data, "env")
            .map_err(|e| anyhow::anyhow!("failed to create module: {e:?}"))?;

        self.state
            .store(AutoScriptRunnerState::InstantiatingWasmModule);

        let instance = Instance::new(module.into(), 1024 * 32)
            .with_context(|| "failed to create instance".to_string())?;

        let instance = Rc::new(instance);
        self.state
            .store(AutoScriptRunnerState::PreparingToRunWasmMain);

        let mut wasm_data = Box::new(WasmData {
            ct,
            hardware: self.hardware.clone(),
            last_host_fn_call_ticks_ms: self.last_host_fn_call_ticks_ms.clone(),
            putchar_stdout_buf: vec![],
        });

        unsafe {
            wasm_runtime_set_custom_data(
                instance.get_inner_instance(),
                wasm_data.as_mut() as *mut WasmData as *mut c_void,
            )
        };

        self.state.store(AutoScriptRunnerState::FindingWasmMain);

        let main_function = Function::find_export_func(instance.clone(), "main")
            .with_context(|| "failed to find function".to_string())?;

        self.state.store(AutoScriptRunnerState::RunningWasmMain);

        self.last_host_fn_call_ticks_ms
            .store(uptime_in_ms(), Ordering::Release);

        self.active_wasm_instance
            .store(instance.get_inner_instance() as usize, Ordering::Release);

        let mut sp_probe: usize = 0;
        let current_sp = &mut sp_probe as *mut usize as usize;
        unsafe {
            let exec_env = wasm_runtime_get_exec_env_singleton(instance.get_inner_instance());
            info!(
                "Pre-call check: current_sp=0x{:08x}, exec_env={:?}",
                current_sp, exec_env
            );
        }
        log_runtime_pool_stats("pre_call");

        let res = main_function.call(&vec![]);

        self.active_wasm_instance.swap(0, Ordering::AcqRel);

        log::info!("{:?}", res);

        // cleanup after cancellation
        if wasm_data.ct.is_cancelled() {
            log::info!("cancelled");
        }

        {
            wasm_data.hardware.stop_all();
        }

        log_buffer.force_flush();

        self.state.store(AutoScriptRunnerState::Exited);

        log::info!("done");
        Ok(())
    }
}
