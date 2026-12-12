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

#[derive(Clone)]
pub struct AutoScriptDirector {
    pub scripts: watch::Sender<Vec<AutoScript>>,
    _vehicle_tasks: Arc<JoinSet<()>>,
    vehicles: Vec<TheBeginnerCar>,
}

trait ModifyAutoScript {
    fn modify_auto_script<F>(&self, run_uuid: String, f: F)
    where
        F: FnOnce(&mut AutoScript);
}

impl ModifyAutoScript for watch::Sender<Vec<AutoScript>> {
    fn modify_auto_script<F>(&self, run_uuid: String, f: F)
    where
        F: FnOnce(&mut AutoScript),
    {
        self.send_if_modified(|auto_scripts| {
            let auto_script = auto_scripts
                .iter_mut()
                .find(|auto_script| auto_script.metadata.run_uuid == run_uuid);

            let Some(auto_script) = auto_script else {
                warn!("auto script not found");
                return false;
            };

            f(auto_script);

            true
        });
    }
}

impl AutoScriptDirector {
    pub fn new(vehicles: Vec<TheBeginnerCar>) -> Self {
        let (scripts, _) = watch::channel(Vec::<AutoScript>::default());
        let mut vehicle_tasks = JoinSet::new();

        for car in vehicles.clone() {
            let mut rx = car.subscribe();
            let mut connection = car.connection();
            let vehicle_number_plate = car.number_plate();

            vehicle_tasks.spawn({
                let scripts = scripts.clone();
                async move {
                    loop {
                        match rx.recv().await {
                            Ok(message) => {
                                Self::on_vehicle_message(car.clone(), message, scripts.clone())
                                    .await;
                            }
                            Err(broadcast::error::RecvError::Lagged(skipped)) => {
                                eprintln!("Vehicle listener lagged, skipped {} messages", skipped);
                            }
                            Err(broadcast::error::RecvError::Closed) => {
                                break;
                            }
                        }
                    }
                }
            });

            vehicle_tasks.spawn({
                let scripts = scripts.clone();
                async move {
                    while connection.changed().await.is_ok() {
                        let is_connected = *connection.borrow();
                        if !is_connected {
                            scripts.send_modify(|auto_scripts| {
                                for auto_script in auto_scripts.iter_mut().filter(|auto_script| {
                                    auto_script.vehicle.as_ref().is_some_and(|vehicle| {
                                        vehicle.number_plate() == vehicle_number_plate
                                    }) && matches!(
                                        auto_script.metadata.lifecycle,
                                        AutoScriptLifecycle::Active(_)
                                    )
                                }) {
                                    auto_script.metadata.lifecycle =
                                        AutoScriptLifecycle::Stopped(StopReason::Disconnect);
                                }
                            });
                        } else {
                            // TODO: stop scripts and get into known state
                        }
                    }

                    info!("Stopped handling vehicle connection");
                }
            });
        }

        Self {
            scripts,
            _vehicle_tasks: Arc::new(vehicle_tasks),
            vehicles,
        }
    }

    pub fn inspect_auto_script_source(&self, run_uuid: &str) -> Result<Arc<[u8]>, String> {
        let auto_script = self.scripts.borrow();

        let auto_script = auto_script
            .iter()
            .find(|auto_script| auto_script.metadata.run_uuid == run_uuid);

        let Some(auto_script) = auto_script else {
            return Err("Auto Script not found".to_string());
        };

        Ok(auto_script.payload.uploaded_script.clone())
    }

    pub async fn on_vehicle_message(
        _vehicle: TheBeginnerCar,
        message: TheBeginnerCarOutgoingMessages,
        scripts: watch::Sender<Vec<AutoScript>>,
    ) {
        match message {
            TheBeginnerCarOutgoingMessages::Log { log } => {
                let Some(run_uuid) = log.run_uuid.clone() else {
                    return;
                };
                let logs;
                {
                    let scripts = scripts.borrow();
                    let script = scripts
                        .iter()
                        .find(|script| script.metadata.run_uuid == run_uuid);
                    let Some(script) = script else {
                        warn!("script not found");
                        return;
                    };

                    logs = script.payload.logs.clone();
                }
                logs.push(log).await;
            }
            TheBeginnerCarOutgoingMessages::AutoScriptReceivedByCoreMcu { run_uuid } => scripts
                .modify_auto_script(run_uuid.clone(), |auto_script| {
                    auto_script.metadata.lifecycle =
                        AutoScriptLifecycle::Active(ActiveStage::ReceivedByCoreMcu);
                }),
            TheBeginnerCarOutgoingMessages::AutoScriptSendingToRunnerMcu {
                run_uuid,
                script_start_time_utc_ms,
            } => scripts.modify_auto_script(run_uuid.clone(), |auto_script| {
                let script_start_time_utc =
                    DateTime::<Utc>::from_timestamp_millis(script_start_time_utc_ms as i64);
                if script_start_time_utc.is_none() {
                    warn!("Script start time is none ({script_start_time_utc_ms})")
                }

                auto_script.metadata.script_start_time = script_start_time_utc;
                auto_script.metadata.lifecycle =
                    AutoScriptLifecycle::Active(ActiveStage::SendingToRunnerMcu);
            }),
            TheBeginnerCarOutgoingMessages::AutoScriptReceivedByRunnerMcu { run_uuid } => scripts
                .modify_auto_script(run_uuid.clone(), |auto_script| {
                    auto_script.metadata.lifecycle =
                        AutoScriptLifecycle::Active(ActiveStage::ReceivedByRunnerMcu);
                }),
            TheBeginnerCarOutgoingMessages::AutoScriptStartedCallingMainOnRunnerMcu {
                run_uuid,
            } => scripts.modify_auto_script(run_uuid.clone(), |auto_script| {
                auto_script.metadata.lifecycle =
                    AutoScriptLifecycle::Active(ActiveStage::StartedCallingMain);
            }),
            TheBeginnerCarOutgoingMessages::AutoScriptWasmState { state: _ } => {}
            TheBeginnerCarOutgoingMessages::AutoScriptStopped {
                run_uuid,
                script_stop_time_utc_ms,
                time_trials_dnf,
            } => scripts.modify_auto_script(run_uuid.clone(), |auto_script| {
                auto_script.metadata.lifecycle =
                    AutoScriptLifecycle::Stopped(StopReason::ScriptEnd);
                let script_stop_time =
                    DateTime::<Utc>::from_timestamp_millis(script_stop_time_utc_ms as i64);
                if script_stop_time.is_none() {
                    warn!("Script start time is none ({script_stop_time_utc_ms})")
                }

                auto_script.metadata.script_stop_time = script_stop_time;
            }),
            TheBeginnerCarOutgoingMessages::AutoScriptTimeTrialsStarted {
                vehicle_start_time_utc_ms,
            } => {}
            TheBeginnerCarOutgoingMessages::AutoScriptTimeTrialsFinished {
                vehicle_finish_time_utc_ms,
            } => {}
            TheBeginnerCarOutgoingMessages::AutoScriptRejected { run_uuid } => scripts
                .modify_auto_script(run_uuid.clone(), |auto_script| {
                    auto_script.metadata.lifecycle =
                        AutoScriptLifecycle::Stopped(StopReason::ScriptEnd);
                }),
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
        self.scripts
            .modify_auto_script(run_uuid.clone(), |auto_script| {
                if matches!(
                    auto_script.metadata.lifecycle,
                    AutoScriptLifecycle::Stopped(_)
                ) {
                    warn!("already stopped");
                    return;
                }

                vehicle = auto_script.vehicle.clone();

                if vehicle.is_some() {
                    auto_script.metadata.lifecycle =
                        AutoScriptLifecycle::Active(ActiveStage::Cancelling);
                } else {
                    auto_script.metadata.lifecycle =
                        AutoScriptLifecycle::Stopped(StopReason::HttpCancel);
                }
            });

        if let Some(vehicle) = vehicle {
            let _sent = vehicle
                .send(TheBeginnerCarIncomingMessages::CancelAutoScript { run_uuid })
                .await;
        };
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

    pub fn clone_auto_script(&self, run_uuid: &str) {
        // TODO: maybe return result if failed
        self.scripts.send_if_modified(|auto_scripts| {
            let auto_script = auto_scripts
                .iter_mut()
                .find(|auto_script| auto_script.metadata.run_uuid == run_uuid);

            let Some(auto_script) = auto_script else {
                warn!("auto script not found");
                return false;
            };

            let auto_script = AutoScript::new(
                auto_script.metadata.owner_name.clone(),
                auto_script.metadata.owner_comment.clone(),
                auto_script.payload.uploaded_script.clone(),
                auto_script.metadata.permission_level.clone(),
            );
            auto_scripts.push(auto_script);

            true
        });
    }

    pub async fn new_auto_script(
        &self,
        owner_name: String,
        owner_comment: String,
        data: Vec<u8>,
        permission_level: AutoScriptPermissionLevel,
    ) -> String {
        let auto_script = AutoScript::new(owner_name, owner_comment, data.into(), permission_level);

        let run_uuid = auto_script.metadata.run_uuid.clone();
        self.scripts.send_modify(|scripts| {
            scripts.push(auto_script);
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

        if !vehicle.is_connected() {
            warn!("vehicle not connected"); // TODO return message to client and remove warning
            return Err(());
        }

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

        info!("sending to vehicle!");
        let sent = vehicle
            .send(TheBeginnerCarIncomingMessages::StartAutoScript {
                auto_script: the_beginner_car_tcp_protocol::AutoScript {
                    run_uuid: run_uuid.clone(),
                    preprocessed_file_hash: auto_script_to_start.metadata.uploaded_script_hash,
                    run_number: auto_script_to_start.metadata.run_number,
                    script: auto_script_to_start.payload.uploaded_script.to_vec(),
                },
            })
            .await;
        info!("sent to vehicle!");
        info!("{:?}, ", vehicle);

        if !sent {
            info!("not sent, reverting");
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
