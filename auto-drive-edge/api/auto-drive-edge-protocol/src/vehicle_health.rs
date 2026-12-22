use serde::{Deserialize, Serialize};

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
