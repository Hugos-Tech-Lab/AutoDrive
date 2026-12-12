use crate::auto_drive_edge_service::v1::{self, auto_script_lifecycle::State};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS, PartialEq)]
#[ts(export)]
pub enum ActiveStage {
    SendingToCoreMcu,
    ReceivedByCoreMcu,
    SendingToRunnerMcu,
    ReceivedByRunnerMcu,
    StartedCallingMain,
    Cancelling,
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS, PartialEq)]
#[ts(export)]
pub enum StopReason {
    ScriptEnd,
    SafetyWatcher,
    HttpCancel,
    Disconnect,
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS, PartialEq)]
#[ts(export)]
pub enum AutoScriptLifecycle {
    NeverStarted,
    Active(ActiveStage),
    Stopped(StopReason),
}

impl AutoScriptLifecycle {
    pub fn stop(&mut self, stop_reason: StopReason) {
        if matches!(self, AutoScriptLifecycle::Stopped(_)) {
            println!("warn: already stopped");
            return;
        }
        *self = Self::Stopped(stop_reason);
    }
}

impl From<AutoScriptLifecycle> for v1::AutoScriptLifecycle {
    fn from(value: AutoScriptLifecycle) -> Self {
        let state: v1::auto_script_lifecycle::State = match value {
            AutoScriptLifecycle::NeverStarted => {
                State::NeverStarted(v1::auto_script_lifecycle::NeverStarted {})
            }
            AutoScriptLifecycle::Active(active_stage) => {
                State::Active(v1::auto_script_lifecycle::Active {
                    stage: match active_stage {
                        ActiveStage::SendingToCoreMcu => {
                            v1::auto_script_lifecycle::active::Stage::SendingToCoreMcu.into()
                        }
                        ActiveStage::ReceivedByCoreMcu => {
                            v1::auto_script_lifecycle::active::Stage::ReceivedByCoreMcu.into()
                        }
                        ActiveStage::SendingToRunnerMcu => {
                            v1::auto_script_lifecycle::active::Stage::SendingToRunnerMcu.into()
                        }
                        ActiveStage::ReceivedByRunnerMcu => {
                            v1::auto_script_lifecycle::active::Stage::ReceivedByRunnerMcu.into()
                        }
                        ActiveStage::StartedCallingMain => {
                            v1::auto_script_lifecycle::active::Stage::StartedCallingMain.into()
                        }
                        ActiveStage::Cancelling => {
                            v1::auto_script_lifecycle::active::Stage::Cancelling.into()
                        }
                    },
                })
            }
            AutoScriptLifecycle::Stopped(stop_reason) => {
                State::Stopped(v1::auto_script_lifecycle::Stopped {
                    reason: match stop_reason {
                        StopReason::ScriptEnd => {
                            v1::auto_script_lifecycle::stopped::Reason::ScriptEnd.into()
                        }
                        StopReason::SafetyWatcher => {
                            v1::auto_script_lifecycle::stopped::Reason::Safety.into()
                        }
                        StopReason::HttpCancel => {
                            v1::auto_script_lifecycle::stopped::Reason::HttpCancel.into()
                        }
                        StopReason::Disconnect => {
                            v1::auto_script_lifecycle::stopped::Reason::Disconnect.into()
                        }
                    },
                })
            }
        };

        Self { state: Some(state) }
    }
}

impl TryFrom<v1::AutoScriptLifecycle> for AutoScriptLifecycle {
    type Error = ();

    fn try_from(value: v1::AutoScriptLifecycle) -> Result<Self, Self::Error> {
        let state = value.state.ok_or(())?;

        match state {
            State::NeverStarted(_) => Ok(AutoScriptLifecycle::NeverStarted),
            State::Active(active) => {
                let stage = v1::auto_script_lifecycle::active::Stage::try_from(active.stage)
                    .map_err(|_| ())?;
                let active_stage = match stage {
                    v1::auto_script_lifecycle::active::Stage::Unspecified => return Err(()),
                    v1::auto_script_lifecycle::active::Stage::SendingToCoreMcu => {
                        ActiveStage::SendingToCoreMcu
                    }
                    v1::auto_script_lifecycle::active::Stage::ReceivedByCoreMcu => {
                        ActiveStage::ReceivedByCoreMcu
                    }
                    v1::auto_script_lifecycle::active::Stage::SendingToRunnerMcu => {
                        ActiveStage::SendingToRunnerMcu
                    }
                    v1::auto_script_lifecycle::active::Stage::ReceivedByRunnerMcu => {
                        ActiveStage::ReceivedByRunnerMcu
                    }
                    v1::auto_script_lifecycle::active::Stage::StartedCallingMain => {
                        ActiveStage::StartedCallingMain
                    }
                    v1::auto_script_lifecycle::active::Stage::Cancelling => ActiveStage::Cancelling,
                };
                Ok(AutoScriptLifecycle::Active(active_stage))
            }
            State::Stopped(stopped) => {
                let reason = v1::auto_script_lifecycle::stopped::Reason::try_from(stopped.reason)
                    .map_err(|_| ())?;
                let stop_reason = match reason {
                    v1::auto_script_lifecycle::stopped::Reason::Unspecified => return Err(()),
                    v1::auto_script_lifecycle::stopped::Reason::ScriptEnd => StopReason::ScriptEnd,
                    v1::auto_script_lifecycle::stopped::Reason::Safety => StopReason::SafetyWatcher,
                    v1::auto_script_lifecycle::stopped::Reason::HttpCancel => {
                        StopReason::HttpCancel
                    }
                    v1::auto_script_lifecycle::stopped::Reason::Disconnect => {
                        StopReason::Disconnect
                    }
                };
                Ok(AutoScriptLifecycle::Stopped(stop_reason))
            }
        }
    }
}
