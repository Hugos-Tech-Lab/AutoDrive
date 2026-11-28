use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};

use auto_drive_edge_protocol::{
    auto_script_lifecycle::{ActiveStage, AutoScriptLifecycle, StopReason},
    auto_script_permission_level::AutoScriptPermissionLevel,
};
use chrono::{DateTime, Utc};
use futures_util::Stream;
use log::{error, info, warn};
use the_beginner_car_tcp_protocol::{
    TheBeginnerCarIncomingMessages, TheBeginnerCarOutgoingMessages,
};
use tokio::{
    sync::{broadcast, watch},
    task::JoinSet,
};
use tokio_stream::wrappers::WatchStream;

use crate::{auto_script::AutoScript, vehicle::the_beginner_car::TheBeginnerCar};

static NEXT_RUN_NUMBER: AtomicU32 = AtomicU32::new(0);

#[derive(Clone)]
pub struct AutoScriptDirector {
    pub scripts: watch::Sender<Vec<AutoScript>>,
    vehicle_tasks: Arc<JoinSet<()>>,
    vehicles: Vec<TheBeginnerCar>,
}

impl AutoScriptDirector {
    pub fn new(vehicles: Vec<TheBeginnerCar>) -> Self {
        let (scripts, _) = watch::channel(Vec::<AutoScript>::default());
        let mut vehicle_tasks = JoinSet::new();

        for car in vehicles.clone() {
            let mut rx = car.subscribe();
            let mut connection = car.connection();
            let scripts = scripts.clone();

            vehicle_tasks.spawn(async move {
                loop {
                    match rx.recv().await {
                        Ok(message) => {
                            Self::on_vehicle_message(car.clone(), message, scripts.clone());
                        }
                        Err(broadcast::error::RecvError::Lagged(skipped)) => {
                            eprintln!("Vehicle listener lagged, skipped {} messages", skipped);
                        }
                        Err(broadcast::error::RecvError::Closed) => {
                            break;
                        }
                    }
                }
            });

            vehicle_tasks.spawn(async move {
                while connection.changed().await.is_ok() {
                    let is_connected = *connection.borrow();
                    dbg!(is_connected); // TODO: update scripts based on this 
                    // if !is_connected {
                    // scripts.notify_vehicle_disconnected();
                    // }
                }

                info!("Stopped handling vehicle connection");
            });
        }

        Self {
            scripts,
            vehicle_tasks: Arc::new(vehicle_tasks),
            vehicles,
        }
    }

    pub fn on_vehicle_message(
        vehicle: TheBeginnerCar,
        message: TheBeginnerCarOutgoingMessages,
        scripts: watch::Sender<Vec<AutoScript>>,
    ) {
        match message {
            TheBeginnerCarOutgoingMessages::Log { run_uuid, log } => {
                let scripts = scripts.borrow();
                let script = scripts
                    .iter()
                    .find(|script| script.metadata.run_uuid == run_uuid.clone());
                let Some(script) = script else {
                    warn!("script not found");
                    return;
                };
                script.payload.logs.push(log);
            }
            TheBeginnerCarOutgoingMessages::AutoScriptReceivedByCoreMcu { run_uuid } => todo!(),
            TheBeginnerCarOutgoingMessages::AutoScriptSendingToRunnerMcu {
                run_uuid,
                script_start_time_utc_ms,
            } => todo!(),
            TheBeginnerCarOutgoingMessages::AutoScriptReceivedByRunnerMcu { run_uuid } => todo!(),
            TheBeginnerCarOutgoingMessages::AutoScriptStartedCallingMainOnRunnerMcu {
                run_uuid,
            } => todo!(),
            TheBeginnerCarOutgoingMessages::AutoScriptWasmState { state } => todo!(),
            TheBeginnerCarOutgoingMessages::AutoScriptStopped {
                run_uuid,
                script_stop_time_utc_ms,
                time_trials_dnf,
            } => todo!(),
            TheBeginnerCarOutgoingMessages::AutoScriptTimeTrialsStarted {
                vehicle_start_time_utc_ms,
            } => todo!(),
            TheBeginnerCarOutgoingMessages::AutoScriptTimeTrialsFinished {
                vehicle_finish_time_utc_ms,
            } => todo!(),
            TheBeginnerCarOutgoingMessages::AutoScriptRejected { run_uuid } => todo!(),
            _ => {}
        }
    }

    pub async fn auto_script(&self, run_uuid: String) -> Option<AutoScript> {
        let auto_scripts = self.scripts.borrow();
        let auto_script = auto_scripts
            .iter()
            .find(|auto_script| auto_script.metadata.run_uuid == run_uuid)
            .map(|auto_script| auto_script.clone());

        auto_script
    }

    pub async fn cancel(&self, run_uuid: String) {
        let mut vehicle = None;
        self.scripts.send_if_modified(|auto_scripts| {
            let auto_script = auto_scripts
                .iter_mut()
                .find(|auto_script| auto_script.metadata.run_uuid == run_uuid);

            let Some(auto_script) = auto_script else {
                warn!("auto script not found");
                return false;
            };

            if matches!(
                auto_script.metadata.lifecycle,
                AutoScriptLifecycle::Stopped(_)
            ) {
                warn!("already stopped");
                return false;
            }

            auto_script.metadata.lifecycle = AutoScriptLifecycle::Active(ActiveStage::Cancelling);
            vehicle = auto_script.vehicle.clone();
            true
        });

        let Some(vehicle) = vehicle else {
            warn!("tried to cancel but vehicle missing");
            return;
        };

        vehicle.cancel_auto_script(run_uuid).await;
    }

    pub fn notify_vehicle_disconnected(&self) {
        // TODO: add vehicle ID
        self.scripts.send_modify(|auto_scripts| {
            for auto_script in auto_scripts {
                if matches!(
                    auto_script.metadata.lifecycle,
                    AutoScriptLifecycle::Active(_)
                ) {
                    auto_script.metadata.lifecycle =
                        AutoScriptLifecycle::Stopped(StopReason::Disconnect);
                }
            }
        });
    }

    pub fn notify_auto_script_started(
        &self,
        run_uuid: String,
        number_plate: String,
        script_start_time: Option<DateTime<Utc>>,
    ) {
        self.scripts.send_modify(|auto_scripts| {
            let auto_script = auto_scripts
                .iter_mut()
                .find(|auto_script| auto_script.metadata.run_uuid == run_uuid);

            let Some(auto_script) = auto_script else {
                warn!("auto script not found");
                return;
            };
            auto_script.metadata.lifecycle =
                AutoScriptLifecycle::Active(ActiveStage::StartedCallingMain);
            auto_script.metadata.script_start_time = script_start_time;
            auto_script.metadata.vehicle_number_plate = Some(number_plate);
        });
    }

    pub fn set_auto_script_state(
        &self,
        run_uuid: String,
        lifecycle: AutoScriptLifecycle,
        number_plate: String,
    ) {
        self.scripts.send_modify(|auto_scripts| {
            let auto_script = auto_scripts
                .iter_mut()
                .find(|auto_script| auto_script.metadata.run_uuid == run_uuid);

            let Some(auto_script) = auto_script else {
                warn!("auto script not found");
                return;
            };
            auto_script.metadata.lifecycle = lifecycle;
            auto_script.metadata.vehicle_number_plate = Some(number_plate);
        });
    }

    pub fn notify_auto_script_stopped(
        &self,
        run_uuid: String,
        number_plate: String,
        script_stop_time: Option<DateTime<Utc>>,
        time_trials_dnf: bool,
    ) {
        self.scripts.send_modify(|auto_scripts| {
            let auto_script = auto_scripts
                .iter_mut()
                .find(|auto_script| auto_script.metadata.run_uuid == *run_uuid);

            let Some(auto_script) = auto_script else {
                warn!("AutoScript not found ({run_uuid})");
                return;
            };

            if auto_script.metadata.script_stop_time.is_some() {
                warn!("Hardware stopped a second time ({run_uuid})");
                return;
            }

            auto_script
                .metadata
                .vehicle_number_plate
                .get_or_insert(number_plate);
            auto_script.metadata.script_stop_time = script_stop_time;

            if auto_script.metadata.script_stop_time.is_some() {
                warn!("Stop time is unexpectedly some");
            }

            if auto_script.metadata.time_trials_dnf.is_some() {
                warn!("DNF is unexpectedly some");
            }

            auto_script.metadata.time_trials_dnf = Some(time_trials_dnf);
        });
    }

    pub async fn enqueue_auto_script(
        &self,
        owner_name: String,
        owner_comment: String,
        data: Vec<u8>,
        permission_level: AutoScriptPermissionLevel,
    ) -> String {
        let auto_script = AutoScript::new(
            owner_name,
            owner_comment,
            NEXT_RUN_NUMBER.fetch_add(1, Ordering::Relaxed),
            data.into(),
            permission_level,
        );

        let run_uuid = auto_script.metadata.run_uuid.clone();
        self.scripts.send_modify(|scripts| {
            scripts.push_mut(auto_script);
        });

        run_uuid
    }

    pub fn stream(&self) -> impl Stream<Item = Vec<AutoScript>> + Send + Sync + 'static {
        WatchStream::new(self.scripts.subscribe().clone())
    }

    pub async fn start_auto_script(
        &self,
        number_plate: String,
        run_uuid: String,
    ) -> Result<(), ()> {
        let mut auto_script_to_start: Option<AutoScript> = None;
        let vehicle = self
            .vehicles
            .iter()
            .find(|vehicle| vehicle.number_plate() == number_plate);

        let Some(vehicle) = vehicle else {
            warn!("vehicle with number plate {number_plate} not found"); // TODO return message to client  and remove warning
            return Err(());
        };

        let modified = self.scripts.send_if_modified(|auto_scripts| {
            let active_auto_script = auto_scripts.iter().find(|auto_script| {
                matches!(
                    auto_script.metadata.lifecycle,
                    AutoScriptLifecycle::Active(_)
                )
            });

            if active_auto_script.is_some() {
                warn!("other auto script is active");
                return false;
            }

            let auto_script = auto_scripts
                .iter_mut()
                .find(|auto_script| auto_script.metadata.run_uuid == run_uuid);

            let Some(auto_script) = auto_script else {
                warn!("auto script not found");
                return false;
            };

            auto_script.metadata.lifecycle =
                AutoScriptLifecycle::Active(ActiveStage::SendingToCoreMcu);
            auto_script.vehicle = Some(vehicle.clone());
            auto_script_to_start = Some(auto_script.clone());
            true
        });

        if !modified {
            return Err(());
        }

        let Some(auto_script_to_start) = auto_script_to_start else {
            error!(
                "Auto Script to start was not set, despite modified being true, state is out of sync!"
            );
            return Err(());
        };

        let sent = vehicle
            .send(TheBeginnerCarIncomingMessages::StartAutoScript {
                script: the_beginner_car_tcp_protocol::AutoScript {
                    run_uuid: run_uuid.clone(),
                    preprocessed_file_hash: auto_script_to_start.metadata.uploaded_script_hash,
                    run_number: auto_script_to_start.metadata.run_number,
                    script: auto_script_to_start.payload.uploaded_script.to_vec(),
                },
            })
            .await;

        if !sent {
            // revert lifecycle state
            self.scripts.send_if_modified(|auto_scripts| {
                let auto_script = auto_scripts
                    .iter_mut()
                    .find(|auto_script| auto_script.metadata.run_uuid == run_uuid);

                let Some(auto_script) = auto_script else {
                    warn!("cannot find auto script when trying to revert");
                    return false;
                };

                auto_script.metadata.lifecycle = AutoScriptLifecycle::NeverStarted;
                true
            });
        }

        Ok(())
    }
}

// pub struct AutoScriptManager {
//     vehicles: Vec<TheBeginnerCar>,
//     scripts: watch::Sender<Vec<AutoScript>>,
// }

// impl AutoScriptManager {
//     pub fn new(vehicles: Vec<TheBeginnerCar>) -> Self {
//         let (scripts, _) = watch::channel::<AutoScriptDirector>(AutoScriptDirector::default());

//         let auto_script_on_vehicle_watcher =
//             AutoScriptOnVehicleWatcher::new(vehicles.clone(), scripts.clone());

//         Self { vehicles, scripts }
//     }

//     pub async fn cancel_auto_script(&self, run_uuid: String) {
//         let hardware = self
//             .scripts
//             .borrow()
//             .running
//             .iter()
//             .find(|script| script.run_uuid == run_uuid)
//             .and_then(|script| script.hardware.clone());

//         if let Some(hardware) = hardware {
//             hardware
//                 .send(TheBeginnerCarIncomingMessages::CancelAutoScript {
//                     run_uuid: run_uuid.clone(),
//                 })
//                 .await;
//             return;
//         }

//         self.scripts.send_if_modified(|state| {
//             let Some(pos) = state
//                 .queued
//                 .iter()
//                 .position(|script| script.run_uuid == run_uuid)
//             else {
//                 return false;
//             };

//             if let Some(script) = state.queued.remove(pos) {
//                 state.stopped.push(script);
//             }
//             true
//         });
//     }

//     pub async fn run_auto_script(&self, run_uuid: String, number_plate: String) -> Result<(), ()> {
//         let Some(the_beginner_car) = self
//             .vehicles
//             .iter()
//             .find(|car| car.metadata.number_plate == number_plate)
//         else {
//             return Err(());
//         };

//         let mut script = None;

//         self.scripts.send_if_modified(|state| {
//             let Some(auto_script) = state
//                 .queued
//                 .iter_mut()
//                 .find(|s| s.run_uuid == run_uuid && s.hardware.is_none())
//             else {
//                 return false;
//             };

//             auto_script.hardware = Some(the_beginner_car.clone());
//             script = Some(the_beginner_car_tcp_protocol::AutoScript {
//                 run_uuid: auto_script.run_uuid.clone(),
//                 preprocessed_file_hash: auto_script.uploaded_script_hash.clone(),
//                 run_number: auto_script.run_number,
//                 script: auto_script.uploaded_script.to_vec(),
//             });
//             true
//         });

//         if let Some(script) = script {
//             the_beginner_car
//                 .send(TheBeginnerCarIncomingMessages::StartAutoScript { script })
//                 .await;
//         }

//         Ok(())
//     }

//     pub async fn watch_auto_script_logs(
//         &self,
//         uuid: String,
//     ) -> Option<(Vec<LogMessage>, Receiver<LogMessage>)> {
//         let (logs_history, logs_live_rx) = {
//             let state = self.scripts.borrow();
//             let auto_script = state
//                 .queued
//                 .iter()
//                 .chain(state.running.iter())
//                 .find(|auto_script| auto_script.run_uuid == uuid)?;

//             (
//                 auto_script.logs_history.clone(),
//                 auto_script.logs_live_tx.subscribe(),
//             )
//         };

//         let logs_history = logs_history.read().await.clone();
//         Some((logs_history, logs_live_rx))
//     }

//     pub fn watch_auto_script_overview(&self) -> (AutoScriptDirector, watch::Receiver<AutoScriptDirector>) {
//         let mut receiver = self.scripts.subscribe();
//         let snapshot = receiver.borrow_and_update().clone();
//         (snapshot, receiver)
//     }
// }
