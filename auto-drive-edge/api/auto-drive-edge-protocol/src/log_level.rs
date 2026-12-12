use crate::auto_drive_edge_service::v1;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS, PartialEq)]
#[ts(export)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl From<LogLevel> for v1::LogLevel {
    fn from(value: LogLevel) -> Self {
        match value {
            LogLevel::Error => Self::Error,
            LogLevel::Warn => Self::Warn,
            LogLevel::Info => Self::Info,
            LogLevel::Debug => Self::Debug,
            LogLevel::Trace => Self::Trace,
        }
    }
}

impl TryFrom<v1::LogLevel> for LogLevel {
    type Error = ();

    fn try_from(value: v1::LogLevel) -> Result<Self, ()> {
        match value {
            v1::LogLevel::Unspecified => Err(()),
            v1::LogLevel::Error => Ok(Self::Error),
            v1::LogLevel::Warn => Ok(Self::Warn),
            v1::LogLevel::Info => Ok(Self::Info),
            v1::LogLevel::Debug => Ok(Self::Debug),
            v1::LogLevel::Trace => Ok(Self::Trace),
        }
    }
}

impl From<the_beginner_car_tcp_protocol::LogLevel> for LogLevel {
    fn from(value: the_beginner_car_tcp_protocol::LogLevel) -> Self {
        match value {
            the_beginner_car_tcp_protocol::LogLevel::Error => LogLevel::Error,
            the_beginner_car_tcp_protocol::LogLevel::Warn => LogLevel::Warn,
            the_beginner_car_tcp_protocol::LogLevel::Info => LogLevel::Info,
            the_beginner_car_tcp_protocol::LogLevel::Debug => LogLevel::Debug,
            the_beginner_car_tcp_protocol::LogLevel::Trace => LogLevel::Trace,
        }
    }
}
