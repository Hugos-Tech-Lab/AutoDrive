use hardware_config::TheBeginnerCarMetadataConfig;
use serde::{Deserialize, Serialize};

use crate::auto_drive_edge_service::v1;

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS, PartialEq)]
#[ts(export)]
pub struct TheBeginnerCarMetadata {
    pub number_plate: &'static str,
    pub aruco_marker_id: u32,
    pub core_mcu_ip: &'static str,
    pub core_mcu_mac_address: &'static str,
    pub runner_mcu_mac_address: &'static str,
}

impl From<TheBeginnerCarMetadata> for v1::TheBeginnerCarMetadata {
    fn from(value: TheBeginnerCarMetadata) -> Self {
        Self {
            number_plate: value.number_plate.to_string(),
            aruco_marker_id: value.aruco_marker_id,
            core_mcu_ip: value.core_mcu_ip.to_string(),
            core_mcu_mac_address: value.core_mcu_mac_address.to_string(),
            runner_mcu_mac_address: value.runner_mcu_mac_address.to_string(),
        }
    }
}

impl From<TheBeginnerCarMetadataConfig> for TheBeginnerCarMetadata {
    fn from(value: TheBeginnerCarMetadataConfig) -> Self {
        Self {
            number_plate: value.number_plate,
            aruco_marker_id: value.aruco_marker_id,
            core_mcu_ip: value.core_mcu_ip,
            core_mcu_mac_address: value.core_mcu_mac_address,
            runner_mcu_mac_address: value.runner_mcu_mac_address,
        }
    }
}
