use std::{
    sync::{Arc, atomic::AtomicBool, mpsc::SyncSender},
    thread,
    time::Duration,
};
pub mod battery_monitor;

use esp_idf_svc::{
    eventloop::EspSystemEventLoop,
    hal::gpio::{PinDriver, Pull},
    sntp::{EspSntp, OperatingMode, SntpConf, SyncMode, SyncStatus},
    wifi::{BlockingWifi, EspWifi},
};
#[cfg(all(esp_idf_app_compile_time_date, not(esp_idf_app_reproducible_build)))]
use esp_idf_svc::{hal::peripherals::Peripherals, nvs::EspDefaultNvsPartition};
use the_beginner_car_spi_protocol::{RequestToHardware, ResponseFromHardware};
use the_beginner_car_tcp_protocol::TheBeginnerCarOutgoingMessages;

use crate::{
    auto_script_driver::AutoScriptDriver,
    connect_to_wifi::connect_to_wifi,
    edge_connection::tcp_server::{EDGE_IP, TcpServer},
    health_monitor::HealthMonitor,
    ir_sensor_array::{IrSensorArray, IrSensorArrayHardware},
    log_manager::LogManager,
    logger::init_logging,
    official_position::OfficialPosition,
    runtime_mcu_connection::RuntimeMcuConnection,
};

use esp_idf_sys::esp_reset_reason;
use log::info;
pub mod auto_script_driver;
pub mod connect_to_wifi;
pub mod edge_connection;
pub mod health_monitor;
pub mod ir_sensor_array;
pub mod log_manager;
pub mod logger;
pub mod official_position;
pub mod position_tracker;
pub mod runtime_mcu_connection;
pub mod utils;
pub mod vehicle;
pub mod verify_device_is_registered;

pub struct HardwareMessage {
    request: RequestToHardware,
    response_tx: SyncSender<anyhow::Result<ResponseFromHardware>>,
}

// struct AutoScriptState {
//     run_uuid: String,
// }

// struct VehicleState {
//     current_script: Option<AutoScript>, //
// }

pub mod health;
pub mod spawn_thread;

pub fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    unsafe {
        let config = esp_idf_sys::esp_vfs_eventfd_config_t { max_fds: 16 };

        let ret = esp_idf_sys::esp_vfs_eventfd_register(&config);

        assert_eq!(
            ret,
            esp_idf_sys::ESP_OK,
            "esp_vfs_eventfd_register failed: {:?}",
            ret
        );
    }

    let device_metadata = verify_device_is_registered::verify_device_is_registered()?;

    let reason = unsafe { esp_reset_reason() };
    println!("Last reset reason: {:?}", reason);

    let log_receiver = init_logging();
    info!("starting");
    let peripherals = Peripherals::take()?;
    let sys_loop = EspSystemEventLoop::take()?;
    let nvs = EspDefaultNvsPartition::take()?;

    thread::sleep(Duration::from_secs(1));

    if reason == 9 {
        thread::sleep(Duration::from_secs(1));
    }

    let mut wifi = BlockingWifi::wrap(
        EspWifi::new(peripherals.modem, sys_loop.clone(), Some(nvs))?,
        sys_loop,
    )?;

    connect_to_wifi(
        format!("the-beginner-car-{}", device_metadata.number_plate),
        &mut wifi,
    )?;

    let sntp_conf = SntpConf {
        servers: [EDGE_IP],
        operating_mode: OperatingMode::Poll,
        sync_mode: SyncMode::Immediate,
    };

    let _sntp = EspSntp::new(&sntp_conf)?;

    while _sntp.get_sync_status() != SyncStatus::Completed {
        thread::sleep(Duration::from_millis(100));
    }

    info!("setting host name");
    let (hardware_sender, hardware_receiver) =
        std::sync::mpsc::sync_channel::<HardwareMessage>(100);

    let runtime_mcu_connection = RuntimeMcuConnection::new(
        // TODO: cleanup this similar to SpiSlave.
        peripherals.spi2,
        peripherals.pins.gpio15.into(),
        peripherals.pins.gpio23.into(),
        peripherals.pins.gpio22.into(),
        PinDriver::input(peripherals.pins.gpio21, Pull::Down)
            .unwrap()
            .into(),
        peripherals.pins.gpio20.into(),
        PinDriver::output(peripherals.pins.gpio19).unwrap().into(),
    );

    let edge_connection = TcpServer::new();

    let log_manager = LogManager::new(
        edge_connection.clone(),
        runtime_mcu_connection.clone(),
        log_receiver,
    );

    let is_inside_boundaries: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));

    let auto_script_driver = AutoScriptDriver::new(
        runtime_mcu_connection.clone(),
        edge_connection.clone(),
        log_manager,
        is_inside_boundaries.clone(),
    );

    let official_position = OfficialPosition::new(
        runtime_mcu_connection.clone(),
        edge_connection.clone(),
        is_inside_boundaries,
    );
    official_position.start().unwrap();

    HealthMonitor::new(runtime_mcu_connection.clone(), edge_connection.clone());
    // let auto_script_offical_position

    //

    // let emergency_stop

    // let position_poll_handle = std::thread::Builder::new()
    //     .name("position_poll_handle".to_string())
    //     .stack_size(4 * 1000)
    //     .spawn({
    //         let hardware_sender = hardware_sender.clone();
    //         let sender_tx = sender_tx.clone();
    //         move || {
    //             loop {
    //                 let (sender, receiver) = std::sync::mpsc::sync_channel::<
    //                     Result<ResponseFromHardware, anyhow::Error>,
    //                 >(1);

    //                 hardware_sender
    //                     .send(HardwareMessage {
    //                         request: RequestToHardware::GetPosition {},
    //                         response_tx: sender,
    //                     })
    //                     .unwrap();

    //                 let receive = match receiver.recv_timeout(Duration::from_secs(2)) {
    //                     Ok(Ok(response)) => response,
    //                     Ok(Err(e)) => {
    //                         log::error!("{e}");
    //                         thread::sleep(Duration::from_secs(1));
    //                         continue;
    //                     }
    //                     Err(e) => {
    //                         log::error!("{e}");
    //                         continue;
    //                     }
    //                 };

    //                 match receive {
    //                     ResponseFromHardware::Position { position } => {
    //                         if let Some(position) = position {
    //                             sender_tx
    //                                 .send(TheBeginnerCarOutgoingMessages::Position {
    //                                     x: position.x,
    //                                     y: position.y,
    //                                     rotation_radians: position.rotation_radians,
    //                                     timestamp_unix_epoch_ms: position.timestamp_unix_epoch_ms,
    //                                 })
    //                                 .unwrap();
    //                         }
    //                     }
    //                     _ => {}
    //                 }

    //                 thread::sleep(Duration::from_millis(100));
    //             }
    //         }
    //     });

    // let battery_poll_handle = std::thread::Builder::new()
    //     .name("battery_poll_handle".to_string())
    //     .stack_size(4 * 1000)
    //     .spawn({
    //         let hardware_sender = hardware_sender.clone();
    //         let sender_tx = sender_tx.clone();
    //         move || {
    //             let adc = AdcDriver::new(peripherals.adc1).unwrap();
    //             let mut battery = Battery::new(&adc, peripherals.pins.gpio4).unwrap();

    //             loop {
    //                 let motor_battery_reading = battery.read().unwrap();

    //                 {
    //                     sender_tx
    //                         .send(TheBeginnerCarOutgoingMessages::BatteryReading {
    //                             voltage: motor_battery_reading.voltage,
    //                         })
    //                         .unwrap();
    //                 }

    //                 let (sender, receiver) = std::sync::mpsc::sync_channel::<
    //                     Result<ResponseFromHardware, anyhow::Error>,
    //                 >(1);

    //                 hardware_sender
    //                     .send(HardwareMessage {
    //                         request: RequestToHardware::NotifyBatteryReadings {
    //                             voltage: motor_battery_reading.voltage,
    //                         },
    //                         response_tx: sender,
    //                     })
    //                     .unwrap();

    //                 let receive = match receiver.recv_timeout(Duration::from_secs(2)) {
    //                     Ok(Ok(response)) => response,
    //                     Ok(Err(e)) => {
    //                         log::error!("{e}");
    //                         thread::sleep(Duration::from_secs(1));
    //                         continue;
    //                     }
    //                     Err(e) => {
    //                         log::error!("{e}");
    //                         continue;
    //                     }
    //                 };

    //                 if !matches!(receive, ResponseFromHardware::Ok) {
    //                     log::error!("response other than ok?"); // Received response other than ok
    //                 }

    //                 // TODO: keep track of battery reading for the PC

    //                 thread::sleep(Duration::from_secs(1));
    //             }
    //         }
    //     })?;

    // let spi_handle = std::thread::Builder::new()
    //     .name("spi_driver".into())
    //     .stack_size(16 * 1024)
    //     .spawn(move || {})?;

    info!("init done");

    let hardware = IrSensorArrayHardware {
        adc: peripherals.adc1,
        front_far_left: peripherals.pins.gpio0,
        front_left: peripherals.pins.gpio5,
        front_center: peripherals.pins.gpio6,
        front_right: peripherals.pins.gpio3,
        front_far_right: peripherals.pins.gpio4,
    };

    IrSensorArray::new(hardware, runtime_mcu_connection);

    loop {
        edge_connection
            .clone()
            .send(TheBeginnerCarOutgoingMessages::BatteryReading { voltage: 0.0 });
        thread::sleep(Duration::from_secs(1));
    }
    // spi_handle.join().unwrap();
    // battery_poll_handle.join().unwrap();
    // drain_events_handle.join().unwrap();
    Ok(())
}
