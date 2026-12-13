use std::sync::Arc;

use auto_drive_edge_protocol::{
    auto_script_lifecycle::{ActiveStage, AutoScriptLifecycle, StopReason},
    the_beginner_car_metadata::TheBeginnerCarMetadata,
};
use log::{info, warn};
use serde::{Deserialize, Serialize};
use the_beginner_car_tcp_protocol::{
    TheBeginnerCarIncomingMessages, TheBeginnerCarOutgoingMessages,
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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Position {
    pub x_cm: f32,
    pub y_cm: f32,
    pub rotation_radians: f32,
    pub time_since_month_start_ms: u32,
}

#[derive(Clone, Debug)]
pub struct TheBeginnerCar {
    metadata: TheBeginnerCarMetadata,
    connection: TheBeginnerCarConnectionHandle,
    handle_messages_from_vehicle_task_handle: Arc<JoinHandle<()>>,
    logs: Logs,
    vehicle_lifecycle: watch::Sender<AutoScriptLifecycle>,
    handle_vehicle_connection_handle: Arc<JoinHandle<()>>,
    position: watch::Sender<Option<Position>>,
}

impl TheBeginnerCar {
    pub fn new(metadata: TheBeginnerCarMetadata) -> Self {
        let connection = TheBeginnerCarConnectionHandle::new(metadata.clone());

        let vehicle_lifecycle =
            watch::Sender::<AutoScriptLifecycle>::new(AutoScriptLifecycle::NeverStarted);

        let position = watch::Sender::<Option<Position>>::new(None);

        let logs = Logs::new();
        let handle_messages_from_vehicle_task_handle =
            tokio::spawn(handle_messages_from_vehicle_task(
                connection.clone(),
                vehicle_lifecycle.clone(),
                metadata.number_plate.to_string(),
                logs.clone(),
                position.clone(),
            ));

        let handle_vehicle_connection_handle =
            tokio::spawn(handle_vehicle_connection(connection.clone()));

        Self {
            metadata,
            connection,
            handle_messages_from_vehicle_task_handle: Arc::new(
                handle_messages_from_vehicle_task_handle,
            ),
            logs,
            vehicle_lifecycle,
            handle_vehicle_connection_handle: Arc::new(handle_vehicle_connection_handle),
            position,
        }
    }

    pub fn subscribe(&self) -> tokio::sync::broadcast::Receiver<TheBeginnerCarOutgoingMessages> {
        self.connection.clone().incoming_rx
    }

    pub fn connection(&self) -> watch::Receiver<bool> {
        self.connection.connected_rx.clone()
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
        self.position.subscribe()
    }

    pub async fn send(&self, message: TheBeginnerCarIncomingMessages) -> bool {
        self.connection.send(message).await
    }
}

pub async fn handle_vehicle_connection(mut connection: TheBeginnerCarConnectionHandle) {
    while connection.connected_rx.changed().await.is_ok() {
        let _is_connected = *connection.connected_rx.borrow();
        // if !is_connected {
        //     scripts.notify_vehicle_disconnected();
        // }
    }

    info!("Stopped handling vehicle connection");
}

pub async fn handle_messages_from_vehicle_task(
    mut connection: TheBeginnerCarConnectionHandle,
    vehicle_lifecycle: watch::Sender<AutoScriptLifecycle>,
    number_plate: String,
    logs: Logs,
    position: watch::Sender<Option<Position>>,
) {
    loop {
        match connection.incoming_rx.recv().await {
            Ok(message) => {
                handle_message_from_vehicle(
                    message,
                    vehicle_lifecycle.clone(),
                    number_plate.clone(),
                    logs.clone(),
                    position.clone(),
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
    vehicle_lifecycle: watch::Sender<AutoScriptLifecycle>,
    _number_plate: String,
    vehicle_logs: Logs,
    position: watch::Sender<Option<Position>>,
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
        TheBeginnerCarOutgoingMessages::Position {
            x_cm,
            y_cm,
            rotation_radians,
            time_since_month_start_ms,
        } => {
            // dbg!(x_cm);
            // dbg!(y_cm);
            let _ = position.send(Some(Position {
                x_cm,
                y_cm,
                rotation_radians,
                time_since_month_start_ms,
            }));
            //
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
    }
}
