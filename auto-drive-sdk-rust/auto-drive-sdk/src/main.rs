#![no_main]
#![no_std]

extern crate alloc;

use alloc::format;
use auto_drive_sdk::functions::utils::{delay, print};
use the_beginner_car_wasm_protocol::guest::{
    get_ir_sensor_readings, set_left_motor_pwm, set_right_motor_pwm,
};

#[auto_drive_sdk::main]
fn main() {
    // go_home();
    // go_home();

    let (far_left, left, center, right, far_right) = get_ir_sensor_readings();

    // set_left_motor_pwm(50);
    // set_right_motor_pwm(50);

    print(&format!(
        "far_left ({far_left}), left ({left}), center ({center}), right ({right}), far_right ({far_right})"
    ));

    // delay(4000);
    print("hi");
}
