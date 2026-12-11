use hardware_config::HardwareConfig;

use crate::{
    auto_script_director::AutoScriptDirector, vehicle::the_beginner_car::TheBeginnerCar,
    vehicle_hardware_telemetry::VehicleHardwareTelemetry,
};

pub struct AutoDriveEdgeServer {
    pub auto_script_director: AutoScriptDirector,
    pub vehicles: Vec<TheBeginnerCar>,
    pub telemetry: VehicleHardwareTelemetry,
}

impl AutoDriveEdgeServer {
    pub fn new(config: HardwareConfig) -> Self {
        let vehicles: Vec<TheBeginnerCar> = config
            .the_beginner_cars
            .iter()
            .map(|metadata| TheBeginnerCar::new(metadata.clone().into()))
            .collect();

        let auto_script_director = AutoScriptDirector::new(vehicles.clone());
        let telemetry = VehicleHardwareTelemetry::new(vehicles.clone());

        Self {
            auto_script_director,
            vehicles,
            telemetry,
        }
    }
}
