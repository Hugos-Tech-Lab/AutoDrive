#![no_main]
#![no_std]

use auto_drive_sdk::functions::{
    utils::print,
    vehicle::helpers::go_to_angle::{turn_around, turn_left, turn_right},
};

#[auto_drive_sdk::main]
fn main() {
    print("maintaining rpm");
    // turn_around();
    // turn_around();
    turn_left();
    // move_forward(10.0);
    turn_left();
    turn_right();
    turn_right();
    turn_left();
    turn_left();
}
