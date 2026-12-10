use std::{
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

use log::{info, warn};
use the_beginner_car_spi_protocol::{
    AutoScriptRunnerState, RequestToHardware, ResponseFromHardware,
};
use the_beginner_car_tcp_protocol::{
    AutoScript, TheBeginnerCarIncomingMessages, TheBeginnerCarOutgoingMessages,
};

use crate::{
    edge_connection::tcp_server::TcpServer, log_manager::LogManager,
    runtime_mcu_connection::RuntimeMcuConnection,
};

#[derive(Debug, Clone)]
pub struct AutoScriptState {
    auto_script: AutoScript,
    runner_state: AutoScriptRunnerState,
}

impl AutoScriptState {
    pub fn new(auto_script: AutoScript) -> Self {
        Self {
            auto_script,
            runner_state: AutoScriptRunnerState::NeverReceived,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AutoScriptDriver {
    runtime_mcu_connection: RuntimeMcuConnection,
    edge_connection: TcpServer,
    current_auto_script: Arc<Mutex<Option<AutoScriptState>>>,
    log_manager: LogManager,
}

impl AutoScriptDriver {
    pub fn new(
        runtime_mcu_connection: RuntimeMcuConnection,
        edge_connection: TcpServer,
        log_manager: LogManager,
    ) -> Self {
        let current_auto_script: Arc<Mutex<Option<AutoScriptState>>> = Arc::new(Mutex::new(None));

        std::thread::Builder::new()
            .stack_size(2_000)
            .name("watch_runner_mcu_state".to_string())
            .spawn({
                let current_auto_script = current_auto_script.clone();
                let runtime_mcu_connection = runtime_mcu_connection.clone();
                let edge_connection = edge_connection.clone();
                move || {
                    loop {
                        let Ok(receive) =
                            runtime_mcu_connection.send(RequestToHardware::GetAutoScriptState)
                        else {
                            warn!("could not get runtime mcu connection");
                            thread::sleep(Duration::from_millis(500));
                            continue;
                        };
                        match receive {
                            ResponseFromHardware::AutoScriptRunnerState { run_uuid, state } => {
                                let mut current_auto_script_lock =
                                    current_auto_script.lock().unwrap();
                                let Some(current_auto_script) = current_auto_script_lock.as_mut()
                                else {
                                    continue;
                                };
                                dbg!(&current_auto_script.runner_state);

                                if current_auto_script.auto_script.run_uuid != run_uuid {
                                    continue;
                                }

                                current_auto_script.runner_state = state;
                                if matches!(
                                    current_auto_script.runner_state,
                                    AutoScriptRunnerState::Exited
                                ) {
                                    let run_uuid = current_auto_script.auto_script.run_uuid.clone();
                                    *current_auto_script_lock = None;
                                    edge_connection.send(
                                        TheBeginnerCarOutgoingMessages::AutoScriptStopped {
                                            run_uuid,
                                            script_stop_time_utc_ms: 0,
                                            time_trials_dnf: false,
                                        },
                                    );
                                }
                            }
                            _ => {
                                warn!("unexpected response");
                            }
                        }

                        thread::sleep(Duration::from_millis(500));
                    }
                }
            })
            .unwrap();

        std::thread::Builder::new()
            .stack_size(5_000)
            .name("handle_incoming_message_from_edge".to_string())
            .spawn({
                let edge_connection = edge_connection.clone();
                let current_auto_script = current_auto_script.clone();
                let runtime_mcu_connection = runtime_mcu_connection.clone();
                let log_manager = log_manager.clone();
                move || {
                    let receiver = edge_connection.receiver();

                    loop {
                        match receiver.recv() {
                            Ok(message) => {
                                Self::handle_incoming_message_from_edge(
                                    message,
                                    &current_auto_script,
                                    &runtime_mcu_connection,
                                    &edge_connection,
                                    &log_manager,
                                );
                            }
                            Err(err) => {
                                warn!("failed to receive message from edge: {}", err);
                            }
                        }
                    }
                }
            })
            .unwrap();

        Self {
            runtime_mcu_connection,
            edge_connection,
            current_auto_script,
            log_manager,
        }
    }

    pub fn handle_incoming_message_from_edge(
        message: TheBeginnerCarIncomingMessages,
        current_auto_script: &Arc<Mutex<Option<AutoScriptState>>>,
        runtime_mcu_connection: &RuntimeMcuConnection,
        edge_connection: &TcpServer,
        log_manager: &LogManager,
    ) {
        match message {
            TheBeginnerCarIncomingMessages::StartAutoScript { auto_script } => {
                info!("start auto script");

                let mut current_auto_script_lock = current_auto_script.lock().unwrap();

                if current_auto_script_lock.is_some() {
                    warn!("already has auto script running");
                    return; // TODO: Error already has script
                }

                log_manager.set_auto_script_run_uuid(Some(auto_script.run_uuid.clone()));

                let run_auto_script_response =
                    runtime_mcu_connection.send(RequestToHardware::RunAutoScript {
                        run_uuid: auto_script.run_uuid.clone(),
                        data: auto_script.script.clone().into(),
                    });

                let Ok(run_auto_script_response) = run_auto_script_response else {
                    warn!("failed");
                    return;
                };

                if !matches!(run_auto_script_response, ResponseFromHardware::Ok) {
                    warn!("failed");
                    return;
                }

                let run_uuid = auto_script.run_uuid.clone();
                *current_auto_script_lock = Some(AutoScriptState::new(auto_script));
                edge_connection.send(
                    TheBeginnerCarOutgoingMessages::AutoScriptStartedCallingMainOnRunnerMcu {
                        // TODO: fix this naming
                        run_uuid,
                    },
                );
            }
            TheBeginnerCarIncomingMessages::CancelAutoScript { run_uuid } => {
                let mut current_auto_script_lock = current_auto_script.lock().unwrap();

                let Some(current_auto_script) = current_auto_script_lock.as_ref() else {
                    warn!("no auto script to cancel");
                    return;
                };

                if current_auto_script.auto_script.run_uuid != run_uuid {
                    warn!("run uuid does not match");
                    return;
                }

                let stop_auto_script_response =
                    runtime_mcu_connection.send(RequestToHardware::StopAutoScript {});

                let Ok(stop_auto_script_response) = stop_auto_script_response else {
                    warn!("sending message failed");
                    return;
                };

                if !matches!(stop_auto_script_response, ResponseFromHardware::Ok) {
                    warn!("response unexpected");
                    return;
                }

                log_manager.set_auto_script_run_uuid(None);
            }

            TheBeginnerCarIncomingMessages::NotifyPositionFromCamera {
                x_cm,
                y_cm,
                rotation_radians,
                time_since_month_start_ms,
            } => {
                // dbg!("hhh");
                //
            }
            _ => {}
        }
    }
}
