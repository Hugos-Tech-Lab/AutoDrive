use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Position {
    pub x_mm: u16,
    pub y_mm: u16,
    pub heading_degrees: u16,
    pub time_since_month_start_ms: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct IrSensorArray {
    // front
    pub front_far_left: u32,
    pub front_left: u32,
    pub front_center: u32,
    pub front_right: u32,
    pub front_far_right: u32,
    // back
    pub back_center: u32,
    pub back_left: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[repr(u32)]
pub enum AutoScriptRunnerState {
    NeverReceived,
    ReceivedByWasmMcu,
    CreatingWasmModule,
    InstantiatingWasmModule,
    PreparingToRunWasmMain,
    FindingWasmMain,
    RunningWasmMain,
    Exited,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum RequestToHardware<'a> {
    LightOn,
    LightOff,
    FlushLogs,
    GetAutoScriptState,
    NotifyPositionFromCamera { position: Position },
    NotifyOfficialPosition { position: Position },
    NotifyBatteryReadings { voltage: f32 },
    NotifyIrSensorReadings { readings: IrSensorArray },
    RunAutoScript { run_uuid: &'a str, data: &'a [u8] },
    EmergencyStop { heading_decidegrees: u16 },
    StopAutoScript,
    Uptime,
    GetWheelEncoderCounts,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
    Trace,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LogMessage {
    pub message: String,
    pub level: LogLevel,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ResponseFromHardware {
    Ok,
    Status {
        light_on: bool,
        motor_speed: i32,
    },
    Logs {
        logs: Vec<LogMessage>,
    },
    AutoScriptRunnerState {
        run_uuid: String,
        state: AutoScriptRunnerState,
    },
    Uptime {
        ms: u32,
    },
    WheelEncoderCounts {
        left_wheel: i32,
        right_wheel: i32,
    },
}
