use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicU32, AtomicUsize, Ordering},
        mpsc::{self, SyncSender},
    },
    thread::JoinHandle,
};

use crate::{
    auto_script::{
        atomic_auto_script_state::AtomicAutoScriptState,
        cancellation_token::CancellationToken,
        wasm_thread::{WasmThread, WasmThreadCommand},
    },
    logger::LogBuffer,
    spawn_thread::spawn_thread,
    the_beginner_car_hardware::TheBeginnerCarHardware,
    uptime_in_ms::uptime_in_ms,
};
use anyhow::{Context, Result, bail};
use esp_idf_svc::hal::delay::FreeRtos;
use log::{error, info, warn};
use the_beginner_car_spi_protocol::AutoScriptRunnerState;
use wamr_rust_sdk::sys::{WASMModuleInstanceCommon, wasm_runtime_terminate};

pub mod atomic_auto_script_state;
pub mod cancellation_token;
pub mod exposed_functions;
pub mod wasm_thread;

#[derive(Debug)]
pub enum WasmResponse {
    SuccessfullyInstalled,
    SuccessfullyRun,
    InstallError(String),
    StartError(String),
    InternalError(String),
}

pub struct AutoScript {
    _wasm_thread: JoinHandle<()>,
    running: Arc<Mutex<bool>>,
    auto_script_state: Arc<AtomicAutoScriptState>,
    sender: SyncSender<WasmThreadCommand>,
    ct: CancellationToken,
}

impl AutoScript {
    pub fn new(
        the_beginner_car: Arc<TheBeginnerCarHardware>,
        on_stopped_running: impl Fn() + Send + 'static,
        auto_script_state: Arc<AtomicAutoScriptState>,
        log_buffer: LogBuffer,
    ) -> Result<Self> {
        let (sender, receiver) = mpsc::sync_channel::<WasmThreadCommand>(1);
        let ct = CancellationToken::new();
        let running = Arc::new(Mutex::new(false));
        let last_host_fn_call_ticks_ms = Arc::new(AtomicU32::new(uptime_in_ms()));
        let active_wasm_instance = Arc::new(AtomicUsize::new(0));

        spawn_thread(c"wasm_supervisor", 6, 2_000, {
            let last_host_fn_call_ticks_ms = last_host_fn_call_ticks_ms.clone();
            let active_wasm_instance = active_wasm_instance.clone();
            move || {
                loop {
                    if active_wasm_instance.load(Ordering::Acquire) != 0 {
                        let current_ticks_ms = uptime_in_ms();
                        let last_ticks = last_host_fn_call_ticks_ms.load(Ordering::Acquire);
                        let elapsed_ms = current_ticks_ms.wrapping_sub(last_ticks);

                        if elapsed_ms > 2000 {
                            let inst_ptr = active_wasm_instance.swap(0, Ordering::AcqRel);
                            if inst_ptr != 0 {
                                warn!("Timeout! Terminate runtime");
                                unsafe {
                                    wasm_runtime_terminate(
                                        inst_ptr as *mut WASMModuleInstanceCommon,
                                    );
                                }
                            }
                        }
                    }
                    FreeRtos::delay_ms(1000);
                }
            }
        })
        .context("Failed to spawn wasm_supervisor thread")?;

        let wasm_thread = spawn_thread(c"wasm", 5, 30 * 1024, {
            let ct = ct.clone();
            let running = running.clone();
            let auto_script_state = auto_script_state.clone();

            move || {
                let mut auto_script_wasm = WasmThread::new(
                    the_beginner_car,
                    active_wasm_instance,
                    {
                        let auto_script_state = auto_script_state.clone();
                        move || {
                            {
                                let mut running_guard = running.lock().unwrap();
                                *running_guard = false;
                                auto_script_state.store(AutoScriptRunnerState::Exited);
                            }

                            on_stopped_running();
                        }
                    },
                    last_host_fn_call_ticks_ms,
                    auto_script_state,
                    log_buffer,
                    ct,
                )
                .expect("Failed to init WasmThread");

                loop {
                    match auto_script_wasm.listen(&receiver) {
                        Ok(_) => {
                            info!("wasm thread processed command successfully");
                        }
                        Err(err) => {
                            panic!("wasm thread crashed: '{:?}'", err);
                        }
                    }
                }
            }
        })?;

        Ok(Self {
            sender,
            _wasm_thread: wasm_thread,
            running,
            auto_script_state,
            ct,
        })
    }

    pub fn run(&self, data: Vec<u8>) -> Result<()> {
        let mut running_guard = self.running.lock().unwrap();
        if *running_guard {
            bail!("already running");
        }
        *running_guard = true;

        self.auto_script_state
            .store(AutoScriptRunnerState::NeverReceived);

        self.ct.reset();

        if let Err(err) = self.sender.send(WasmThreadCommand::Run { data }) {
            *running_guard = false;
            error!("Error running script: {}", err);
            return Err(err).context("Failed to send script to wasm thread");
        }

        self.auto_script_state
            .store(AutoScriptRunnerState::ReceivedByWasmMcu);

        Ok(())
    }

    pub fn cancel(&self) {
        self.ct.cancel();
    }

    pub fn is_running(&self) -> bool {
        let running_guard = self.running.lock().unwrap();
        *running_guard
    }
}
