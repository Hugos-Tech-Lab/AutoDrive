#![no_main]
#![no_std]

extern crate alloc;

use auto_drive_sdk::functions::{
    utils::{delay, print},
    vehicle::helpers::go_home::go_home,
};
use the_beginner_car_wasm_protocol::guest::{set_left_motor_pwm, set_right_motor_pwm};

#[auto_drive_sdk::main]
fn main() {
    // go_home();
    // go_home();
    set_left_motor_pwm(127);
    set_right_motor_pwm(127);

    delay(1000);
    print("hi");
}
