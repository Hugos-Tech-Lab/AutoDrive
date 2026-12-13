use the_beginner_car_wasm_protocol::guest;

pub use guest::get_i32;
pub use guest::get_left_wheel_circumference_cm;
pub use guest::get_left_wheel_encoder_pulses_per_rotation;
pub use guest::get_left_wheel_encoder_total_pulses;
pub use guest::get_right_wheel_circumference_cm;
pub use guest::get_right_wheel_encoder_pulses_per_rotation;
pub use guest::get_right_wheel_encoder_total_pulses;
pub use guest::set_i32;
pub use guest::set_left_motor_pwm;
pub use guest::set_right_motor_pwm;

#[derive(Debug)]
pub struct Position {
    pub x_cm: f32,
    pub y_cm: f32,
    pub heading_radians: f32,
}

pub fn get_official_position() -> Position {
    let (x_cm, y_cm, heading_radians) = guest::get_official_position();
    Position {
        x_cm,
        y_cm,
        heading_radians,
    }
}
