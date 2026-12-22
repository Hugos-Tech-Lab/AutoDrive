pub mod auto_drive_edge_service {
    pub mod v1 {
        tonic::include_proto!("auto_drive_edge_service.v1");
    }
}

pub mod auto_script_lifecycle;
pub mod auto_script_metadata;
pub mod auto_script_permission_level;
pub mod log_component_origin;
pub mod log_level;
pub mod log_message;
pub mod position;
pub mod the_beginner_car_metadata;
pub mod vehicle_health;
