use std::{thread, time::Duration};

use esp_idf_hal::sys;
use log::warn;
use the_beginner_car_spi_protocol::RequestToHardware;
use the_beginner_car_tcp_protocol::{
    McuHealth, TheBeginnerCarIncomingMessages, TheBeginnerCarOutgoingMessages,
};

use crate::{
    edge_connection::tcp_server::TcpServer, health::Health,
    runtime_mcu_connection::RuntimeMcuConnection, spawn_thread::spawn_thread,
};

pub struct HealthMonitor {
    // runtime_mcu_connection: RuntimeMcuConnection,
    // edge_connection: TcpServer,
}

impl HealthMonitor {
    pub fn new(runtime_mcu_connection: RuntimeMcuConnection, edge_connection: TcpServer) -> Self {
        spawn_thread(c"health_monitor", 5, 4_000, {
            // let current_auto_script = current_auto_script.clone();
            let runtime_mcu_connection = runtime_mcu_connection.clone();
            let edge_connection = edge_connection.clone();
            move || {
                loop {
                    let runner_mcu: Option<McuHealth>;

                    let response = runtime_mcu_connection.send(RequestToHardware::Health);
                    if let Ok(response) = response {
                        match response {
                            the_beginner_car_spi_protocol::ResponseFromHardware::Health {
                                uptime_seconds,
                            } => runner_mcu = Some(McuHealth { uptime_seconds }),
                            _ => {
                                warn!("unexpected response");
                                runner_mcu = None;
                            }
                        };
                    } else {
                        warn!("health not ok");
                        runner_mcu = None;
                    }

                    // edge_connection.send(TheBeginnerCarOutgoingMessages {});

                    let uptime_seconds = unsafe { sys::esp_timer_get_time() / 1_000_000 } as u32;
                    edge_connection.send(TheBeginnerCarOutgoingMessages::VehicleHealth {
                        core_mcu: McuHealth { uptime_seconds },
                        runner_mcu,
                    });

                    thread::sleep(Duration::from_millis(10_000));
                }
            }
        })
        .unwrap();

        // std::thread::Builder::new()
        //     .stack_size(5_000)
        //     .name("handle_incoming_message_from_edge".to_string())
        //     .spawn({
        //         let edge_connection = edge_connection.clone();
        //         // let current_auto_script = current_auto_script.clone();
        //         let runtime_mcu_connection = runtime_mcu_connection.clone();
        //         // let log_manager = log_manager.clone();
        //         move || {
        //             let receiver = edge_connection.receiver();

        //             loop {
        //                 match receiver.recv() {
        //                     Ok(message) => {
        //                         Self::handle_incoming_message_from_edge(
        //                             message,
        //                             &current_auto_script,
        //                             &runtime_mcu_connection,
        //                             &edge_connection,
        //                             &log_manager,
        //                         );
        //                     }
        //                     Err(err) => {
        //                         warn!("failed to receive message from edge: {}", err);
        //                     }
        //                 }
        //             }
        //         }
        //     })
        //     .unwrap();

        Self {}
    }

    // pub fn handle_incoming_message_from_edge(message: TheBeginnerCarIncomingMessages) {
    //     //
    // }
}
