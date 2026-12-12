use serde::{Deserialize, Serialize};

use crate::auto_drive_edge_service::v1;

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS, PartialEq)]
#[ts(export)]
pub enum LogComponentOrigin {
    EdgeServer,
    CoreMcu,
    RunnerMcu,
}

impl From<LogComponentOrigin> for v1::LogComponentOrigin {
    fn from(value: LogComponentOrigin) -> Self {
        match value {
            LogComponentOrigin::EdgeServer => Self::EdgeServer,
            LogComponentOrigin::CoreMcu => Self::CoreMcu,
            LogComponentOrigin::RunnerMcu => Self::RunnerMcu,
        }
    }
}

impl TryFrom<v1::LogComponentOrigin> for LogComponentOrigin {
    type Error = ();

    fn try_from(value: v1::LogComponentOrigin) -> Result<Self, Self::Error> {
        match value {
            v1::LogComponentOrigin::Unspecified => Err(()),
            v1::LogComponentOrigin::EdgeServer => Ok(Self::EdgeServer),
            v1::LogComponentOrigin::CoreMcu => Ok(Self::CoreMcu),
            v1::LogComponentOrigin::RunnerMcu => Ok(Self::RunnerMcu),
        }
    }
}

impl From<the_beginner_car_tcp_protocol::LogComponentOrigin> for LogComponentOrigin {
    fn from(value: the_beginner_car_tcp_protocol::LogComponentOrigin) -> Self {
        match value {
            the_beginner_car_tcp_protocol::LogComponentOrigin::CoreMcu => Self::CoreMcu,
            the_beginner_car_tcp_protocol::LogComponentOrigin::RunnerMcu => Self::RunnerMcu,
        }
    }
}
