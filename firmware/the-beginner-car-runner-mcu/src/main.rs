use std::{sync::Arc, thread, time::Duration};

use common_firmware::spi_slave::SpiSlaveHardware;
#[cfg(all(esp_idf_app_compile_time_date, not(esp_idf_app_reproducible_build)))]
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::{delay::FreeRtos, task::thread::ThreadSpawnConfiguration};
use the_beginner_car_spi_protocol::AutoScriptRunnerState;

use crate::{
    auto_script::{AutoScript, atomic_auto_script_state::AtomicAutoScriptState},
    hardware_config::load_hardware_config,
    health::Health,
    logger::init_logging,
    server_spi::ServerSpi,
    the_beginner_car_hardware::{
        TheBeginnerCarHardware,
        ir_sensor_array::{IrSensorArray, IrSensorArrayData},
        wheel::{Wheel, motor::Motor, tachometer::Tachometer},
    },
};

use esp_idf_sys::esp_reset_reason;
use log::info;
pub mod auto_script;
pub mod get_fw_sha256;
pub mod hardware_config;
pub mod health;
pub mod logger;
pub mod server_spi;
pub mod spawn_thread;
pub mod the_beginner_car_hardware;
pub mod uptime_in_ms;
pub mod user_storage;

pub fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    // let fw_sha256 = get_fw_sha256().unwrap();

    unsafe {
        let config = esp_idf_sys::esp_vfs_eventfd_config_t { max_fds: 5 };
        esp_idf_sys::esp_vfs_eventfd_register(&config);
    }

    let reason = unsafe { esp_reset_reason() };
    println!("Last reset reason: {:?}", reason);

    let log_buffer = init_logging();

    info!("starting");
    let peripherals = Peripherals::take()?;

    let hardware_config = load_hardware_config()?.unwrap_or_default();

    let wheel_left_tachometer = Tachometer::new(
        peripherals.pins.gpio1.into(),
        peripherals.pins.gpio2.into(),
        19.478,
        12,
    );

    let wheel_right_tachometer = Tachometer::new(
        peripherals.pins.gpio47.into(),
        peripherals.pins.gpio21.into(),
        19.478,
        12,
    );

    // let kalman_filter = KalmanFilter::new(
    //     wheel_left_tachometer.clone(),
    //     wheel_right_tachometer.clone(),
    // );

    let motor_left = Motor::new(
        peripherals.pins.gpio42.into(),
        peripherals.pins.gpio41.into(),
        peripherals.ledc.channel1,
        peripherals.ledc.timer2,
        hardware_config.right_motor.clone(),
    );

    let motor_right = Motor::new(
        peripherals.pins.gpio40.into(),
        peripherals.pins.gpio39.into(),
        peripherals.ledc.channel0,
        peripherals.ledc.timer1,
        hardware_config.left_motor.clone(),
    );

    // let wheel_right_tachometer = Tachometer::new(peripherals.pins.gpio13.into());

    let wheel_left = Wheel::new(motor_left, wheel_left_tachometer);
    let wheel_right = Wheel::new(motor_right, wheel_right_tachometer);

    if reason == 9 {
        // pin.set_color(9, 0, 200);
        FreeRtos::delay_ms(1000);
    }

    // let ir_sensor_array = Arc::new(IrSensorArray {}); // TODO construct with new

    let the_beginner_car = Arc::new(TheBeginnerCarHardware::new(
        wheel_left,
        wheel_right,
        // led_right,
        Arc::new(IrSensorArrayData::default()),
        // kalman_filter.clone(),
        hardware_config,
    ));

    // let latest_position: Arc<Mutex<Option<Position>>> = Arc::new(Mutex::new(None));
    let logs = log_buffer.shared_logs();

    let auto_script_state = Arc::new(AtomicAutoScriptState::new(
        AutoScriptRunnerState::NeverReceived,
    ));

    let auto_script = Arc::new(AutoScript::new(
        the_beginner_car.clone(),
        {
            let logs = logs.clone();
            move || {
                // let mut logs = logs.lock().unwrap();
                // logs.push(Event::AutoScriptStopped);
            }
        },
        auto_script_state.clone(),
        log_buffer.clone(),
    )?);

    ThreadSpawnConfiguration {
        name: Some(c"position"),
        priority: 5,
        ..Default::default()
    }
    .set()
    .unwrap();

    // spawn_thread(c"position", 5, 2_000, {
    //     let logs = logs.clone();

    //     move || {
    //         let mut kalman_filter_state = kalman_filter.create_iterate_state();

    //         loop {
    //             let _ = kalman_filter.iterate(&mut kalman_filter_state);
    //             // TODO: SAFETY?? check position isn't out of bounds or anything like that.
    //             // {

    //             // let latest_position =
    //             // }
    //             // let Some(position) {
    //             //     //
    //             // }

    //             // if let Some(position) = position {
    //             //     {
    //             //         let mut event_guard = logs.lock().unwrap();
    //             //         let timestamp_unix_epoch_ms = std::time::SystemTime::now()
    //             //             .duration_since(std::time::UNIX_EPOCH)
    //             //             .expect("Time went backwards")
    //             //             .as_millis()
    //             //             as u64;

    //             //         // event_guard.push(Position {
    //             //         //     x: position.x,
    //             //         //     y: position.y,
    //             //         //     rotation_radians: position.rotation_radians,
    //             //         //     timestamp_unix_epoch_ms,
    //             //         // });
    //             //     }
    //             //     // TODO: check if out of bounds
    //             // }

    //             FreeRtos::delay_ms(100);
    //         }
    //     }
    // })
    // .unwrap();

    // loop {
    //     sample_cpu_usage();
    //     print_task_stats();
    //     print_unallocated_memory();
    //     FreeRtos::delay_ms(1000);
    // }
    // //

    let spi_hardware = SpiSlaveHardware {
        spi_2: peripherals.spi2,
        a_sclk: peripherals.pins.gpio4,
        b_sdi: peripherals.pins.gpio5,
        c_sdo: peripherals.pins.gpio6,
        d_slave_ready_pin: peripherals.pins.gpio7,
        e_cs: peripherals.pins.gpio15,
        f_master_ready_pin: peripherals.pins.gpio16,
    };

    let server_spi = ServerSpi::new(
        spi_hardware,
        the_beginner_car,
        auto_script,
        log_buffer,
        auto_script_state,
    )?;

    loop {
        let health = Health::analyze();
        println!("{health}");
        thread::sleep(Duration::from_millis(5000));
    }
    server_spi.handle.join().unwrap();
    // reading.join().unwrap();
    Ok(())
}
