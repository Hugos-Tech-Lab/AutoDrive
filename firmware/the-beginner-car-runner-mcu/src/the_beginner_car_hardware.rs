use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};

use the_beginner_car_spi_protocol::Position;

use crate::{
    auto_script::cancellation_token::CancellationToken,
    hardware_config::HardwareConfig,
    the_beginner_car_hardware::{
        ir_sensor_array::{IrSensorArray, IrSensorArrayData},
        official_position::OfficialPosition,
        wheel::Wheel,
    },
    user_storage::UserStorage,
};

pub mod ir_sensor_array;
pub mod kalman_filter;
pub mod led;
pub mod official_position;
pub mod wheel;

// #[derive(Debug, PartialEq)]
// pub enum RequestOrigin {
//     AutoScript(i32),
//     Calibration,
//     Manual,
// }

// Checks the position and stops if out of bounds
pub struct EmergencyStop {
    //
}

pub struct TheBeginnerCarHardware {
    // ir_sensor_array: Arc<IrSensorArray>,
    ir_sensor_array_data: Arc<IrSensorArrayData>,
    wheel_left: Wheel,
    wheel_right: Wheel,
    // kalman_filter: KalmanFilter,
    emergency_stop: EmergencyStop,
    // led_left: Led,
    // led_right: Led,
    battery_voltage: AtomicU32,
    hardware_config: HardwareConfig,
    user_storage: UserStorage,
    official_position: OfficialPosition,
}

impl TheBeginnerCarHardware {
    pub fn new(
        wheel_left: Wheel,
        wheel_right: Wheel,
        // led_left: Led,
        // led_right: Led,
        ir_sensor_array_data: Arc<IrSensorArrayData>,
        // kalman_filter: KalmanFilter,
        hardware_config: HardwareConfig,
    ) -> Self {
        Self {
            wheel_left,
            wheel_right,
            // led_left,
            // led_right,
            battery_voltage: AtomicU32::new(0),
            ir_sensor_array_data,
            // kalman_filter,
            emergency_stop: EmergencyStop {},
            hardware_config,
            user_storage: UserStorage::new().unwrap(),
            official_position: OfficialPosition::default(),
        }
    }

    pub fn user_storage(&self) -> &UserStorage {
        &self.user_storage
    }

    pub fn wheel_left(&self) -> &Wheel {
        &self.wheel_left
    }

    pub fn wheel_right(&self) -> &Wheel {
        &self.wheel_right
    }

    // pub fn led_left(&mut self) -> &mut Led {
    //     &mut self.led_right // TODO fix this
    // }

    // pub fn led_right(&mut self) -> &mut Led {
    //     &mut self.led_right
    // }

    // pub fn move_forward_by_cm(&mut self, cm: i8) {
    // self.wheel_left.
    // }

    pub fn wheel_left_wait_for_rotations(
        &mut self,
        target_rotations: u32,
        timeout: u32,
        ct: CancellationToken,
    ) -> u32 {
        //
        0
        // target_duration
    }

    pub fn wheel_right_wait_for_rotations(&self, target_rotations: u32, timeout: u32) -> u32 {
        0
    }

    // pub fn set_wheel_left_speed(&mut self, speed: i8) {
    //     // if self.allowed_controller != origin {
    //     // panic!(); // TODO: not authorized
    //     // }

    //     // self.wheel_left.set_speed(speed).unwrap();
    // }

    // pub fn set_wheel_right_speed(&mut self, speed: i8) {
    //     // if self.allowed_controller != origin {
    //     //     panic!(); // TODO: not allowed
    //     // }
    //     // self.wheel_right.set_speed(speed).unwrap();
    // }

    pub fn set_allowed_controller(&mut self) {
        // self.allowed_controller = controller;
    }

    pub fn set_official_position(&self, position: Position) {
        self.official_position.set(position);
    }

    pub fn get_official_position(&self) -> Position {
        self.official_position.get()
    }

    pub fn notify_position_from_camera(&self, position: Position) {
        // self.kalman_filter.update(Position {
        //     x: position.x,
        //     y: position.y,
        //     rotation_radians: position.rotation_radians,
        //     timestamp_unix_epoch_ms: 0,
        // });
    }

    pub fn notify_ir_sensor_readings(
        &self,
        ir_sensor_array_data: the_beginner_car_spi_protocol::IrSensorArray,
    ) {
        self.ir_sensor_array_data.front_far_left.store(
            ir_sensor_array_data.front_far_left as u16,
            Ordering::Relaxed,
        );

        self.ir_sensor_array_data
            .front_left
            .store(ir_sensor_array_data.front_left as u16, Ordering::Relaxed);

        self.ir_sensor_array_data
            .front_center
            .store(ir_sensor_array_data.front_center as u16, Ordering::Relaxed);

        self.ir_sensor_array_data
            .front_right
            .store(ir_sensor_array_data.front_right as u16, Ordering::Relaxed);

        self.ir_sensor_array_data.front_far_right.store(
            ir_sensor_array_data.front_far_right as u16,
            Ordering::Relaxed,
        );
    }

    pub fn notify_battery_reading(&self, battery_voltage: f32) {
        let battery_voltage: u32 = (battery_voltage * 100.0).round() as u32;

        self.battery_voltage
            .store(battery_voltage, Ordering::Relaxed);
    }

    pub fn get_ir_front_far_left_value(&self) -> u16 {
        self.ir_sensor_array_data
            .front_far_left
            .load(Ordering::Relaxed)
    }

    pub fn get_ir_front_left_value(&self) -> u16 {
        self.ir_sensor_array_data.front_left.load(Ordering::Relaxed)
    }

    pub fn get_ir_front_center_value(&self) -> u16 {
        self.ir_sensor_array_data
            .front_center
            .load(Ordering::Relaxed)
    }

    pub fn get_ir_front_right_value(&self) -> u16 {
        self.ir_sensor_array_data
            .front_right
            .load(Ordering::Relaxed)
    }

    pub fn get_ir_front_far_right_value(&self) -> u16 {
        self.ir_sensor_array_data
            .front_far_right
            .load(Ordering::Relaxed)
    }

    // pub fn get_official_position(&self) -> Option<Position> {
    //     // self.kalman_filter.position()
    //     self.official_position.get()
    // }

    pub fn stop_all(&self) {
        self.wheel_left.motor().stop().unwrap();
        self.wheel_right.motor().stop().unwrap();
        // self.led_left.stop().unwrap();
        // self.led_right.stop().unwrap();
    }

    pub fn run_calibration(&mut self) {
        // self.
    }
}
