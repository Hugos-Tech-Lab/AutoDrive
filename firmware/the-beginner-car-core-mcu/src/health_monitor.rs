use std::{thread, time::Duration};

use esp_idf_hal::sys;
use log::warn;
use the_beginner_car_tcp_protocol::TheBeginnerCarIncomingMessages;

use crate::{edge_connection::tcp_server::TcpServer, runtime_mcu_connection::RuntimeMcuConnection};

pub struct HealthMonitor {
    // runtime_mcu_connection: RuntimeMcuConnection,
    // edge_connection: TcpServer,
}

impl HealthMonitor {
    pub fn new(runtime_mcu_connection: RuntimeMcuConnection, edge_connection: TcpServer) -> Self {
        std::thread::Builder::new()
            .stack_size(2_000)
            .name("watch_runner_mcu_state".to_string())
            .spawn({
                // let current_auto_script = current_auto_script.clone();
                let runtime_mcu_connection = runtime_mcu_connection.clone();
                let edge_connection = edge_connection.clone();
                move || {
                    loop {
                        let uptime_seconds = unsafe { sys::esp_timer_get_time() / 1_000_000 };
                        // let Ok(receive) =
                        //     runtime_mcu_connection.send(RequestToHardware::GetAutoScriptState)
                        // else {
                        //     warn!("could not get runtime mcu connection");
                        //     thread::sleep(Duration::from_millis(500));
                        //     continue;
                        // };
                        // match receive {
                        //     ResponseFromHardware::AutoScriptRunnerState { run_uuid, state } => {
                        //         let mut current_auto_script_lock =
                        //             current_auto_script.lock().unwrap();
                        //         let Some(current_auto_script) = current_auto_script_lock.as_mut()
                        //         else {
                        //             continue;
                        //         };
                        //         dbg!(&current_auto_script.runner_state);

                        //         if current_auto_script.auto_script.run_uuid != run_uuid {
                        //             continue;
                        //         }

                        //         current_auto_script.runner_state = state;
                        //         if matches!(
                        //             current_auto_script.runner_state,
                        //             AutoScriptRunnerState::Exited
                        //         ) {
                        //             let run_uuid = current_auto_script.auto_script.run_uuid.clone();
                        //             *current_auto_script_lock = None;
                        //             edge_connection.send(
                        //                 TheBeginnerCarOutgoingMessages::AutoScriptStopped {
                        //                     run_uuid,
                        //                     script_stop_time_utc_ms: 0,
                        //                     time_trials_dnf: false,
                        //                 },
                        //             );
                        //         }
                        //     }
                        //     _ => {
                        //         warn!("unexpected response");
                        //     }
                        // }

                        //

                        thread::sleep(Duration::from_millis(500));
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
