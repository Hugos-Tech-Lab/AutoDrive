use std::sync::Arc;

use auto_drive_edge_protocol::{
    auto_script_lifecycle::{ActiveStage, AutoScriptLifecycle, StopReason},
    the_beginner_car_metadata::TheBeginnerCarMetadata,
    vehicle_health::{VehicleHealth, VehicleHealthInfo},
};
use log::{info, warn};
use the_beginner_car_tcp_protocol::{
    Position, TheBeginnerCarIncomingMessages, TheBeginnerCarOutgoingMessages,
};
use tokio::{
    sync::{broadcast, watch},
    task::JoinHandle,
};

use crate::{
    logs::Logs,
    vehicle::the_beginner_car::the_beginner_car_connection_handle::TheBeginnerCarConnectionHandle,
};

pub mod the_beginner_car_connection_handle;

#[derive(Clone, Debug)]
pub struct TheBeginnerCar {
    metadata: TheBeginnerCarMetadata,
    connection: TheBeginnerCarConnectionHandle,
    handle_messages_from_vehicle_task_handle: Arc<JoinHandle<()>>,
    logs: Logs,
    vehicle_lifecycle: watch::Sender<AutoScriptLifecycle>,
    official_position: watch::Sender<Option<Position>>,
}

impl TheBeginnerCar {
    pub fn new(metadata: TheBeginnerCarMetadata) -> Self {
        let (vehicle_health_tx, vehicle_health_rx) =
            watch::channel(VehicleHealth::new(metadata.number_plate.to_string(), false));

        let connection =
            TheBeginnerCarConnectionHandle::new(vehicle_health_tx.clone(), metadata.clone());

        let vehicle_lifecycle =
            watch::Sender::<AutoScriptLifecycle>::new(AutoScriptLifecycle::NeverStarted);

        let official_position = watch::Sender::<Option<Position>>::new(None);

        let logs = Logs::new();
        let handle_messages_from_vehicle_task_handle =
            tokio::spawn(handle_messages_from_vehicle_task(
                connection.clone(),
                vehicle_lifecycle.clone(),
                metadata.number_plate.to_string(),
                logs.clone(),
                official_position.clone(),
                vehicle_health_tx,
            ));

        Self {
            metadata,
            connection,
            handle_messages_from_vehicle_task_handle: Arc::new(
                handle_messages_from_vehicle_task_handle,
            ),
            logs,
            vehicle_lifecycle,
            official_position,
        }
    }

    pub fn subscribe(&self) -> tokio::sync::broadcast::Receiver<TheBeginnerCarOutgoingMessages> {
        self.connection.clone().incoming_rx
    }

    pub fn vehicle_health(&self) -> watch::Receiver<VehicleHealth> {
        self.connection.vehicle_health_rx.clone()
    }

    pub fn aruco_marker_id(&self) -> u32 {
        self.metadata.aruco_marker_id
    }

    pub fn number_plate(&self) -> String {
        self.metadata.number_plate.to_string()
    }

    pub fn metadata(&self) -> &TheBeginnerCarMetadata {
        &self.metadata
    }

    pub fn is_connected(&self) -> bool {
        self.connection.is_connected()
    }

    pub fn position(&self) -> watch::Receiver<Option<Position>> {
        self.official_position.subscribe()
    }

    pub async fn send(&self, message: TheBeginnerCarIncomingMessages) -> bool {
        self.connection.send(message).await
    }
}

pub async fn handle_messages_from_vehicle_task(
    mut connection: TheBeginnerCarConnectionHandle,
    vehicle_lifecycle: watch::Sender<AutoScriptLifecycle>,
    number_plate: String,
    logs: Logs,
    official_position: watch::Sender<Option<Position>>,
    vehicle_health: watch::Sender<VehicleHealth>,
) {
    loop {
        match connection.incoming_rx.recv().await {
            Ok(message) => {
                handle_message_from_vehicle(
                    message,
                    &vehicle_lifecycle,
                    &number_plate.clone(),
                    &logs,
                    &official_position,
                    &vehicle_health,
                )
                .await;
            }
            Err(broadcast::error::RecvError::Lagged(skipped)) => {
                warn!("Car watcher lagged; skipped {skipped} messages");
            }
            Err(broadcast::error::RecvError::Closed) => {
                info!("Car long lived watcher closed");
                break;
            }
        }
    }
}

pub async fn handle_message_from_vehicle(
    message: TheBeginnerCarOutgoingMessages,
    vehicle_lifecycle: &watch::Sender<AutoScriptLifecycle>,
    _number_plate: &str,
    vehicle_logs: &Logs,
    official_position: &watch::Sender<Option<Position>>,
    vehicle_health: &watch::Sender<VehicleHealth>,
) {
    match message {
        TheBeginnerCarOutgoingMessages::Log { log } => {
            vehicle_logs.push(log.into()).await;
        }
        TheBeginnerCarOutgoingMessages::AutoScriptReceivedByCoreMcu { run_uuid: _ } => {
            vehicle_lifecycle
                .send_replace(AutoScriptLifecycle::Active(ActiveStage::ReceivedByCoreMcu));
        }
        TheBeginnerCarOutgoingMessages::AutoScriptSendingToRunnerMcu {
            run_uuid: _,
            script_start_time_utc_ms: _,
        } => {
            vehicle_lifecycle
                .send_replace(AutoScriptLifecycle::Active(ActiveStage::SendingToRunnerMcu));
        }
        TheBeginnerCarOutgoingMessages::AutoScriptReceivedByRunnerMcu { run_uuid: _ } => {
            vehicle_lifecycle.send_replace(AutoScriptLifecycle::Active(
                ActiveStage::ReceivedByRunnerMcu,
            ));
        }
        TheBeginnerCarOutgoingMessages::AutoScriptStartedCallingMainOnRunnerMcu { run_uuid: _ } => {
            // scripts.notify_auto_script_started(run_uuid, number_plate, script_start_time_utc);
            vehicle_lifecycle
                .send_replace(AutoScriptLifecycle::Active(ActiveStage::StartedCallingMain));
        }
        TheBeginnerCarOutgoingMessages::AutoScriptStopped {
            run_uuid: _,
            script_stop_time_utc_ms: _,
            time_trials_dnf: _,
        } => {
            // let script_stop_time_utc =
            //     DateTime::<Utc>::from_timestamp_millis(script_stop_time_utc_ms as i64);
            // if script_stop_time_utc.is_none() {
            //     warn!("Script stop time is none when creating from u64 ({script_stop_time_utc_ms})")
            // }
            // scripts.notify_auto_script_stopped(
            //     run_uuid,
            //     number_plate,
            //     script_stop_time_utc,
            //     time_trials_dnf,
            // );
            vehicle_lifecycle.send_replace(AutoScriptLifecycle::Stopped(StopReason::ScriptEnd)); // TODO: fix stop reason    
        }
        TheBeginnerCarOutgoingMessages::AutoScriptTimeTrialsStarted {
            vehicle_start_time_utc_ms: _,
        } => {
            // vehicle_lifecycle.send_replace(AutoScriptLifecycle::);
            //
        }
        TheBeginnerCarOutgoingMessages::AutoScriptTimeTrialsFinished {
            vehicle_finish_time_utc_ms: _,
        } => {}
        TheBeginnerCarOutgoingMessages::AutoScriptRejected { run_uuid: _ } => {}
        TheBeginnerCarOutgoingMessages::BatteryReading { voltage: _ } => {}
        TheBeginnerCarOutgoingMessages::InfraredLedReadings {
            front_far_left: _,
            front_left: _,
            front_center: _,
            front_right: _,
            front_far_right: _,
            back_center: _,
            back_left: _,
        } => {}
        TheBeginnerCarOutgoingMessages::OfficialPosition { position } => {
            let _ = official_position.send(position);
        }
        TheBeginnerCarOutgoingMessages::AutoScriptWasmState { state: _ } => {
            // dbg!(state);
            // scripts.scripts.send_modify(|scripts| {
            //     // let auto_script = scripts.iter_mut().find(|auto_script| {
            //     //     // auto_script.metadata.vehicle_number_plate == Some(number_plate.clone())
            //     //     // match state {
            //     //     //     the_beginner_car_tcp_protocol::AutoScriptState::Idle => {
            //     //     //         auto_script.metadata.lifecycle = AutoScriptLifecycle::Idle,
            //     //     //     }
            //     //     //     the_beginner_car_tcp_protocol::AutoScriptState::ReceivedByWasmMcu => {
            //     //     //         todo!()
            //     //     //     }
            //     //     //     the_beginner_car_tcp_protocol::AutoScriptState::CreatingWasmModule => {
            //     //     //         todo!()
            //     //     //     }
            //     //     //     the_beginner_car_tcp_protocol::AutoScriptState::InstantiatingWasmModule => {
            //     //     //         todo!()
            //     //     //     }
            //     //     //     the_beginner_car_tcp_protocol::AutoScriptState::PreparingToRunWasmMain => {
            //     //     //         todo!()
            //     //     //     }
            //     //     //     the_beginner_car_tcp_protocol::AutoScriptState::FindingWasmMain => todo!(),
            //     //     //     the_beginner_car_tcp_protocol::AutoScriptState::RunningWasmMain => todo!(),
            //     //     // }

            //     //     false
            //     // });

            //     let Some(auto_script) = auto_script else {
            //         warn!("auto script not found");
            //         return;
            //     };
            // });
        }
        TheBeginnerCarOutgoingMessages::VehicleHealth {
            core_mcu,
            runner_mcu,
        } => {
            vehicle_health.send_modify(|vehicle_health| match &mut vehicle_health.health_status {
                auto_drive_edge_protocol::vehicle_health::HealthStatus::Disconnected => {
                    warn!("vehicle apparently disconnected but received health info");
                }
                auto_drive_edge_protocol::vehicle_health::HealthStatus::HealthInfo {
                    health_info,
                } => {
                    *health_info = Some(VehicleHealthInfo {
                        core_mcu_uptime_seconds: core_mcu.uptime_seconds,
                        runner_mcu_uptime_seconds: runner_mcu
                            .map(|runner_mcu| runner_mcu.uptime_seconds)
                            .unwrap_or_default(),
                    })
                }
            });
        }
    }
}
