use serde::{Deserialize, Serialize};

use crate::{
    auto_drive_edge_service::v1, log_component_origin::LogComponentOrigin, log_level::LogLevel,
};

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS, PartialEq)]
#[ts(export)]
pub struct LogMessage {
    pub component_origin: LogComponentOrigin,
    pub level: LogLevel,
    pub message: String,
}

impl From<LogMessage> for v1::LogMessage {
    fn from(value: LogMessage) -> Self {
        Self {
            component_origin: v1::LogComponentOrigin::from(value.component_origin).into(),
            level: v1::LogLevel::from(value.level).into(),
            message: value.message,
        }
    }
}

impl TryFrom<v1::LogMessage> for LogMessage {
    type Error = ();

    fn try_from(value: v1::LogMessage) -> Result<Self, Self::Error> {
        let component_origin =
            v1::LogComponentOrigin::try_from(value.component_origin).map_err(|_| ())?;
        let component_origin = LogComponentOrigin::try_from(component_origin)?;

        let level = v1::LogLevel::try_from(value.level).map_err(|_| ())?;
        let level = LogLevel::try_from(level)?;

        Ok(Self {
            component_origin,
            level,
            message: value.message,
        })
    }
}

impl From<the_beginner_car_tcp_protocol::LogMessage> for LogMessage {
    fn from(value: the_beginner_car_tcp_protocol::LogMessage) -> Self {
        Self {
            component_origin: value.component_origin.into(),
            level: value.level.into(),
            message: value.message.into(),
        }
    }
}
