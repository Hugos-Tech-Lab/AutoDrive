use serde::{Deserialize, Serialize};

// #[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
// pub enum LogLevel {
//     Error,
//     Warn,
//     Info,
//     Debug,
//     Trace,
// }

// #[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
// pub enum LogSystemOrigin {
//     EdgeServer,
//     WasmMcu,
//     WifiMcu,
// }

// #[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
// pub struct LogMessage {
//     pub system_origin: LogSystemOrigin,
//     pub level: LogLevel,
//     pub message: String,
//     pub run_uuid: Option<String>,
// }
