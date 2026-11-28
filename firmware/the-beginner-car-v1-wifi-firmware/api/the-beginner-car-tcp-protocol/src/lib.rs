use auto_drive_common_types::LogMessage;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::error::Error;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AutoScript {
    pub run_uuid: String,
    pub preprocessed_file_hash: String,
    pub run_number: u32,
    pub script: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AutoScriptState {
    Idle,
    ReceivedByWasmMcu,
    CreatingWasmModule,
    InstantiatingWasmModule,
    PreparingToRunWasmMain,
    FindingWasmMain,
    RunningWasmMain,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TheBeginnerCarIncomingMessages {
    NotifyPositionFromCamera {
        x: f32,
        y: f32,
        rotation_radians: f32,
        timestamp_unix_epoch_ms: u64,
    },
    CancelAutoScript {
        run_uuid: String,
    },
    StartAutoScript {
        script: AutoScript,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TheBeginnerCarOutgoingMessages {
    Log {
        run_uuid: String,
        log: LogMessage,
    },
    AutoScriptReceivedByCoreMcu {
        run_uuid: String,
    },
    AutoScriptSendingToRunnerMcu {
        run_uuid: String,
        script_start_time_utc_ms: u64,
    },
    AutoScriptReceivedByRunnerMcu {
        run_uuid: String,
    },
    AutoScriptStartedCallingMainOnRunnerMcu {
        run_uuid: String,
    },
    AutoScriptWasmState {
        state: AutoScriptState,
    },
    AutoScriptStopped {
        run_uuid: String,
        script_stop_time_utc_ms: u64,
        time_trials_dnf: bool,
    },
    AutoScriptTimeTrialsStarted {
        vehicle_start_time_utc_ms: u64,
    },
    AutoScriptTimeTrialsFinished {
        vehicle_finish_time_utc_ms: u64,
    },
    AutoScriptRejected {
        run_uuid: String,
    },
    BatteryReading {
        voltage: f32,
    },
    InfraredLedReadings {
        front_far_left: u16,
        front_left: u16,
        front_center: u16,
        front_right: u16,
        front_far_right: u16,
        back_center: u16,
        back_left: u16,
    },
    Position {
        x: f32,
        y: f32,
        rotation_radians: f32,
        timestamp_unix_epoch_ms: u64,
    },
}

/// Serializes a message with a 4-byte big-endian length prefix.
pub fn to_bytes<T: Serialize>(message: &T) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut result = vec![0u8; 4];

    result = postcard::to_extend(message, result)?;

    let payload_len = u32::try_from(result.len() - 4)?;
    result[..4].copy_from_slice(&payload_len.to_be_bytes());

    Ok(result)
}

/// Convenience trait for message types.
pub trait MessageCodec: Serialize + DeserializeOwned + Sized {
    fn to_bytes(&self) -> Result<Vec<u8>, Box<dyn Error>> {
        to_bytes(self)
    }
}

impl MessageCodec for TheBeginnerCarIncomingMessages {}
impl MessageCodec for TheBeginnerCarOutgoingMessages {}
