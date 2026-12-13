use std::ffi::c_void;

use crate::auto_script::wasm_thread::WasmData;
use crate::uptime_in_ms::uptime_in_ms;
use esp_idf_svc::hal::delay::FreeRtos;
use log::info;
use std::sync::atomic::Ordering;
use the_beginner_car_wasm_protocol::host::WasmExports;
use wamr_rust_sdk::sys::{
    WASMExecEnv, wasm_runtime_addr_app_to_native, wasm_runtime_get_custom_data,
    wasm_runtime_get_module_inst, wasm_runtime_terminate, wasm_runtime_validate_app_addr,
};

macro_rules! wasm_hardware_lock {
    ($exec_env:expr) => {{
        if $exec_env.is_null() {
            panic!("exec_env is null, we're about to crash!");
        }
        let exec_env = $exec_env.cast::<WASMExecEnv>();
        let wasm_data: &mut WasmData = get_wasm_data(exec_env);
        wasm_data
            .last_host_fn_call_ticks_ms
            .store(uptime_in_ms(), Ordering::Relaxed);

        if wasm_data.ct.is_cancelled() {
            unsafe { terminate(exec_env) };
        }

        wasm_data
    }};
}

pub struct TheBeginnerCarExports;

impl WasmExports for TheBeginnerCarExports {
    /// # Safety
    ///
    /// Must be called from within a WASM runtime with a valid exec_env.
    #[unsafe(no_mangle)]
    unsafe extern "C" fn delay(exec_env: *mut c_void, milliseconds: u8) {
        let _ = wasm_hardware_lock!(exec_env);
        FreeRtos::delay_ms(milliseconds as u32);
    }

    /// # Safety
    ///
    /// Must be called from within a WASM runtime with a valid exec_env.
    #[unsafe(no_mangle)]
    unsafe extern "C" fn print(exec_env: *mut c_void, ptr: u32, len: u32) {
        let _ = wasm_hardware_lock!(exec_env);
        let exec_env = exec_env.cast::<WASMExecEnv>();

        let mut value = "";
        unsafe {
            let module_inst = wasm_runtime_get_module_inst(exec_env);

            let native_ptr = wasm_runtime_validate_app_addr(module_inst, ptr as u64, len as u64);

            if !native_ptr {
                return;
            }

            let native_ptr = wasm_runtime_addr_app_to_native(module_inst, ptr as u64);

            if native_ptr.is_null() {
                return;
            }

            let slice = core::slice::from_raw_parts(native_ptr as *const u8, len as usize);

            match core::str::from_utf8(slice) {
                Ok(text) => value = text,
                Err(_) => log::error!("<invalid UTF-8>"),
            }
        }

        info!("{}", value);
    }

    /// # Safety
    ///
    /// Must be called from within a WASM runtime with a valid exec_env.
    unsafe extern "C" fn get_ir_back_center_value(exec_env: *mut c_void) -> u16 {
        let hardware = &wasm_hardware_lock!(exec_env).hardware;
        hardware.get_ir_back_center_value()
    }

    unsafe extern "C" fn get_ir_front_left_value(exec_env: *mut c_void) -> u16 {
        let hardware = &wasm_hardware_lock!(exec_env).hardware;
        hardware.get_ir_front_left_value()
    }

    unsafe extern "C" fn get_ir_front_center_value(exec_env: *mut c_void) -> u16 {
        let hardware = &wasm_hardware_lock!(exec_env).hardware;
        hardware.get_ir_front_center_value()
    }

    unsafe extern "C" fn get_ir_front_right_value(exec_env: *mut c_void) -> u16 {
        let hardware = &wasm_hardware_lock!(exec_env).hardware;
        hardware.get_ir_front_right_value()
    }

    unsafe extern "C" fn get_ir_front_far_left_value(exec_env: *mut c_void) -> u16 {
        let hardware = &wasm_hardware_lock!(exec_env).hardware;
        hardware.get_ir_front_far_left_value()
    }

    unsafe extern "C" fn get_ir_front_far_right_value(exec_env: *mut c_void) -> u16 {
        let hardware = &wasm_hardware_lock!(exec_env).hardware;
        hardware.get_ir_front_far_right_value()
    }

    unsafe extern "C" fn get_ir_back_left_value(exec_env: *mut c_void) -> u16 {
        let hardware = &wasm_hardware_lock!(exec_env).hardware;
        hardware.get_ir_back_left_value()
    }

    unsafe extern "C" fn get_left_wheel_circumference_cm(exec_env: *mut c_void) -> f32 {
        // let hardware = &wasm_hardware_lock!(exec_env).hardware;
        // hardware
        //     .wheel_left()
        //     .tachometer()
        //     .get_wheel_circumference_cm()
        0.0
    }

    unsafe extern "C" fn get_left_wheel_encoder_pulses_per_rotation(exec_env: *mut c_void) -> u32 {
        // let hardware = &wasm_hardware_lock!(exec_env).hardware;
        // hardware.wheel_left().tachometer().get_pulses_per_rotation()
        0
    }

    unsafe extern "C" fn get_left_wheel_encoder_total_pulses(exec_env: *mut c_void) -> i32 {
        // let hardware = &wasm_hardware_lock!(exec_env).hardware;
        // hardware.wheel_left().tachometer().get_total_pulses()
        0
    }

    unsafe extern "C" fn set_left_motor_pwm(exec_env: *mut c_void, duty_cycle: i8) {
        let hardware = &wasm_hardware_lock!(exec_env).hardware;
        let _ = hardware.wheel_left().motor().set_pwm(duty_cycle);
    }

    unsafe extern "C" fn get_right_wheel_circumference_cm(exec_env: *mut c_void) -> f32 {
        // let hardware = &wasm_hardware_lock!(exec_env).hardware;
        // hardware
        //     .wheel_right()
        //     .tachometer()
        //     .get_wheel_circumference_cm()
        0.0
    }

    unsafe extern "C" fn get_right_wheel_encoder_pulses_per_rotation(exec_env: *mut c_void) -> u32 {
        // let hardware = &wasm_hardware_lock!(exec_env).hardware;
        // hardware
        //     .wheel_right()
        //     .tachometer()
        //     .get_pulses_per_rotation()
        0
    }

    unsafe extern "C" fn get_right_wheel_encoder_total_pulses(exec_env: *mut c_void) -> i32 {
        // let hardware = &wasm_hardware_lock!(exec_env).hardware;
        // hardware.wheel_right().tachometer().get_total_pulses()
        0
    }

    unsafe extern "C" fn set_right_motor_pwm(exec_env: *mut c_void, duty_cycle: i8) {
        let hardware = &wasm_hardware_lock!(exec_env).hardware;
        hardware.wheel_right().motor().set_pwm(duty_cycle);
    }

    // unsafe extern "C" fn get_official_position(
    //     exec_env: *mut c_void,
    //     &mut x_cm: f32,
    //     &mut y_cm: f32,
    //     &mut heading: f32,
    // ) -> f32 {
    //     todo!()
    // }

    unsafe extern "C" fn get_official_position_x_cm(exec_env: *mut c_void) -> f32 {
        todo!()
    }

    unsafe extern "C" fn get_official_position_y_cm(exec_env: *mut c_void) -> f32 {
        todo!()
    }

    unsafe extern "C" fn get_official_heading_radians(exec_env: *mut c_void) -> f32 {
        todo!()
    }

    unsafe extern "C" fn get_official_position(exec_env: *mut c_void) -> u32 {
        let wasm_data = wasm_hardware_lock!(exec_env);
        wasm_data.hardware.get_official_position()
    }

    unsafe extern "C" fn putchar(exec_env: *mut c_void, value: u8) {
        let wasm_data = wasm_hardware_lock!(exec_env);

        match value {
            b'\n' => {
                let line = String::from_utf8_lossy(&wasm_data.putchar_stdout_buf);
                info!("{}", line);
                wasm_data.putchar_stdout_buf.clear();
            }
            b'\r' => {} // Ignore carriage returns so \r\n doesn't leave stray \r
            _ => {
                wasm_data.putchar_stdout_buf.push(value);

                // Prevent unbounded RAM growth if the WASM guest prints without newlines
                if wasm_data.putchar_stdout_buf.len() >= 256 {
                    let line = String::from_utf8_lossy(&wasm_data.putchar_stdout_buf);
                    info!("{}", line);
                    wasm_data.putchar_stdout_buf.clear();
                }
            }
        }
    }

    unsafe extern "C" fn get_i32(exec_env: *mut c_void, key: u32, user: u32) -> i32 {
        let hardware = &wasm_hardware_lock!(exec_env).hardware;
        let value = hardware.user_storage().get_i32(key, user);
        let Some(value) = value else {
            return i32::MAX;
        };

        value
    }

    unsafe extern "C" fn set_i32(exec_env: *mut c_void, key: u32, value: i32) {
        let hardware = &wasm_hardware_lock!(exec_env).hardware;
        let user_storage = hardware.user_storage();
        let current_user = user_storage.get_current_user();
        user_storage.set_i32(key, current_user, value);
    }

    unsafe extern "C" fn test_multi_return_values(
        exec_env: *mut core::ffi::c_void,
        out: *mut (u32, u32),
    ) {
        let app_offset = out as u32;
        let len = core::mem::size_of::<(u32, u32)>() as u64;

        unsafe {
            let module_inst = wasm_runtime_get_module_inst(exec_env as _);
            if module_inst.is_null() {
                return;
            }

            if !wasm_runtime_validate_app_addr(module_inst, app_offset as u64, len) {
                return;
            }

            let native_ptr =
                wasm_runtime_addr_app_to_native(module_inst, app_offset as u64) as *mut (u32, u32);
            if !native_ptr.is_null() {
                native_ptr.write_unaligned((10, 20));
            }
        }
    }
}

unsafe fn terminate(exec_env: *mut WASMExecEnv) {
    if exec_env.is_null() {
        return;
    }
    let instance = unsafe { wasm_runtime_get_module_inst(exec_env) };
    unsafe { wasm_runtime_terminate(instance) };
}

fn get_wasm_data<'a>(exec_env: *mut WASMExecEnv) -> &'a mut WasmData {
    //  TODO: disable WAMR_BUILD_LIB_PTHREAD because this is not thread safe
    unsafe {
        let module_inst = wasm_runtime_get_module_inst(exec_env);
        let custom_data = wasm_runtime_get_custom_data(module_inst);

        &mut *(custom_data as *mut WasmData)
    }
}
