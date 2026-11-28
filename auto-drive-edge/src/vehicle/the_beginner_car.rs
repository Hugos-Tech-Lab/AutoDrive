use std::sync::Arc;

use auto_drive_edge_protocol::auto_script_lifecycle::{
    ActiveStage, AutoScriptLifecycle, StopReason,
};
use chrono::{DateTime, Utc};
use hardware_config::TheBeginnerCarMetadata;
use log::{info, warn};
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

pub mod the_beginner_car_auto_script_watcher;
pub mod the_beginner_car_connection_handle;

#[derive(Clone, Debug)]
pub struct TheBeginnerCar {
    metadata: TheBeginnerCarMetadata,
    connection: TheBeginnerCarConnectionHandle,
    handle_messages_from_vehicle_task_handle: Arc<JoinHandle<()>>,
    logs: Logs,
    vehicle_lifecycle: watch::Sender<AutoScriptLifecycle>,
    handle_vehicle_connection_handle: Arc<JoinHandle<()>>,
}

impl TheBeginnerCar {
    pub fn new(metadata: TheBeginnerCarMetadata) -> Self {
        let connection = TheBeginnerCarConnectionHandle::new(metadata.clone());

        let vehicle_lifecycle =
            watch::Sender::<AutoScriptLifecycle>::new(AutoScriptLifecycle::NeverStarted);

        let logs = Logs::new();
        let handle_messages_from_vehicle_task_handle =
            tokio::spawn(handle_messages_from_vehicle_task(
                connection.clone(),
                vehicle_lifecycle.clone(),
                metadata.number_plate.to_string(),
                logs.clone(),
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
        }
    }

    pub fn subscribe(&self) -> tokio::sync::broadcast::Receiver<TheBeginnerCarOutgoingMessages> {
        self.connection.clone().incoming_rx
    }

    pub fn connection(&self) -> watch::Receiver<bool> {
        self.connection.connected_rx.clone()
    }

    pub fn number_plate(&self) -> String {
        self.metadata.number_plate.to_string()
    }

    pub fn is_connected(&self) -> bool {
        self.connection.is_connected()
    }

    pub async fn send(&self, message: TheBeginnerCarIncomingMessages) -> bool {
        self.connection.send(message).await
    }

    pub async fn cancel_auto_script(&self, run_uuid: String) {
        let sent = self
            .connection
            .send(TheBeginnerCarIncomingMessages::CancelAutoScript { run_uuid })
            .await;
    }
}

pub async fn handle_vehicle_connection(mut connection: TheBeginnerCarConnectionHandle) {
    while connection.connected_rx.changed().await.is_ok() {
        let is_connected = *connection.connected_rx.borrow();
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
) {
    loop {
        match connection.incoming_rx.recv().await {
            Ok(message) => {
                handle_message_from_vehicle(
                    message,
                    vehicle_lifecycle.clone(),
                    number_plate.clone(),
                    logs.clone(),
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
    number_plate: String,
    vehicle_logs: Logs,
) {
    match message {
        TheBeginnerCarOutgoingMessages::Log { log, run_uuid } => {
            vehicle_logs.push(log.clone()).await;
        }
        TheBeginnerCarOutgoingMessages::AutoScriptReceivedByCoreMcu { run_uuid } => {
            vehicle_lifecycle
                .send_replace(AutoScriptLifecycle::Active(ActiveStage::ReceivedByCoreMcu));
        }
        TheBeginnerCarOutgoingMessages::AutoScriptSendingToRunnerMcu {
            run_uuid,
            script_start_time_utc_ms,
        } => {
            vehicle_lifecycle
                .send_replace(AutoScriptLifecycle::Active(ActiveStage::SendingToRunnerMcu));
        }
        TheBeginnerCarOutgoingMessages::AutoScriptReceivedByRunnerMcu { run_uuid } => {
            vehicle_lifecycle.send_replace(AutoScriptLifecycle::Active(
                ActiveStage::ReceivedByRunnerMcu,
            ));
        }
        TheBeginnerCarOutgoingMessages::AutoScriptStartedCallingMainOnRunnerMcu { run_uuid } => {
            // let script_start_time_utc =
            //     DateTime::<Utc>::from_timestamp_millis(script_start_time_utc_ms as i64);
            // if script_start_time_utc.is_none() {
            //     warn!(
            //         "Script start time is none when creating from u64 ({script_start_time_utc_ms})"
            //     )
            // }
            // scripts.notify_auto_script_started(run_uuid, number_plate, script_start_time_utc);
            vehicle_lifecycle
                .send_replace(AutoScriptLifecycle::Active(ActiveStage::StartedCallingMain));
        }
        TheBeginnerCarOutgoingMessages::AutoScriptStopped {
            run_uuid,
            script_stop_time_utc_ms,
            time_trials_dnf,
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
            vehicle_start_time_utc_ms,
        } => {
            // vehicle_lifecycle.send_replace(AutoScriptLifecycle::);
            //
        }
        TheBeginnerCarOutgoingMessages::AutoScriptTimeTrialsFinished {
            vehicle_finish_time_utc_ms,
        } => {}
        TheBeginnerCarOutgoingMessages::AutoScriptRejected { run_uuid } => {}
        TheBeginnerCarOutgoingMessages::BatteryReading { voltage } => {}
        TheBeginnerCarOutgoingMessages::InfraredLedReadings {
            front_far_left,
            front_left,
            front_center,
            front_right,
            front_far_right,
            back_center,
            back_left,
        } => {}
        TheBeginnerCarOutgoingMessages::Position {
            x,
            y,
            rotation_radians,
            timestamp_unix_epoch_ms,
        } => {}
        TheBeginnerCarOutgoingMessages::AutoScriptWasmState { state } => {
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
