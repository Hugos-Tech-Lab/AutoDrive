use serde::{Deserialize, Serialize};

use crate::auto_drive_edge_service::v1::{self, vehicle_health::Health};

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS, PartialEq)]
#[ts(export)]
pub struct VehicleHealthInfo {
    pub core_mcu_uptime_seconds: u32,
    pub runner_mcu_uptime_seconds: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS, PartialEq)]
#[ts(export)]
pub enum HealthStatus {
    Disconnected,
    HealthInfo {
        health_info: Option<VehicleHealthInfo>,
    },
}

impl HealthStatus {
    pub fn is_connected(&self) -> bool {
        matches!(self, HealthStatus::HealthInfo { health_info: _ })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS, PartialEq)]
#[ts(export)]
pub struct VehicleHealth {
    pub number_plate: String,
    pub health_status: HealthStatus,
}

impl VehicleHealth {
    pub fn new(number_plate: String, is_connected: bool) -> Self {
        let health_status = if is_connected {
            HealthStatus::HealthInfo { health_info: None }
        } else {
            HealthStatus::Disconnected
        };

        Self {
            number_plate,
            health_status,
        }
    }

    pub fn is_connected(&self) -> bool {
        self.health_status.is_connected()
    }
}

impl From<VehicleHealthInfo> for v1::VehicleHealthInfo {
    fn from(value: VehicleHealthInfo) -> Self {
        Self {
            core_mcu_uptime_seconds: value.core_mcu_uptime_seconds,
            runner_mcu_uptime_seconds: value.runner_mcu_uptime_seconds,
        }
    }
}

impl From<v1::VehicleHealthInfo> for VehicleHealthInfo {
    fn from(value: v1::VehicleHealthInfo) -> Self {
        Self {
            core_mcu_uptime_seconds: value.core_mcu_uptime_seconds,
            runner_mcu_uptime_seconds: value.runner_mcu_uptime_seconds,
        }
    }
}

impl From<VehicleHealth> for v1::VehicleHealth {
    fn from(value: VehicleHealth) -> Self {
        let health = match value.health_status {
            HealthStatus::Disconnected => {
                Some(Health::Disconnected(v1::VehicleHealthDisconnected {}))
            }
            HealthStatus::HealthInfo { health_info } => {
                health_info.map(|health_info| Health::HealthInfo(health_info.into()))
            }
        };

        Self {
            number_plate: value.number_plate,
            health,
        }
    }
}

impl From<v1::VehicleHealth> for VehicleHealth {
    fn from(value: v1::VehicleHealth) -> Self {
        let health_status = match value.health {
            Some(Health::Disconnected(_)) => HealthStatus::Disconnected,
            Some(Health::HealthInfo(health_info)) => HealthStatus::HealthInfo {
                health_info: Some(health_info.into()),
            },
            None => HealthStatus::HealthInfo { health_info: None },
        };

        Self {
            number_plate: value.number_plate,
            health_status,
        }
    }
}
