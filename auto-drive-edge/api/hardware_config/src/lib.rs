pub mod config;

#[derive(Debug, Clone)]
pub struct TheBeginnerCarMetadataConfig {
    pub number_plate: &'static str,
    pub aruco_marker_id: u32,
    pub core_mcu_ip: &'static str,
    pub core_mcu_mac_address: &'static str,
    pub runner_mcu_mac_address: &'static str,
}

#[derive(Debug)]
pub struct HardwareConfig {
    pub the_beginner_cars: &'static [TheBeginnerCarMetadataConfig],
}
