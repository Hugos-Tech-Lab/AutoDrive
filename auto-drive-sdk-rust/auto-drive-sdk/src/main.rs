#![no_main]
#![no_std]

extern crate alloc;

use alloc::format;
use auto_drive_sdk::functions::{
    utils::{delay, print},
    vehicle::{
        get_official_position,
        helpers::{
            move_forward::move_forward,
            move_to_angle::{face_east, face_north, face_south, face_west},
        },
    },
};

fn go_home() {
    let target_x_mm = 5070;
    let target_y_mm = 2070;

    let position = get_official_position();

    let y_mm_offset = target_y_mm - position.y_mm as i16;
    print(&format!("offset ({})", y_mm_offset));

    if y_mm_offset > 10 {
        print("more");

        face_north();
        delay(500);
        face_north();

        move_forward((y_mm_offset as f32) / 10.0);
    }

    if y_mm_offset < -10 {
        print("less");
        face_south();
        delay(500);
        face_south();

        move_forward(((y_mm_offset as f32) / 10.0).abs());
    }

    face_east();
    delay(500);
    face_east();

    let x_mm_offset = target_x_mm - position.x_mm as i16;

    move_forward((x_mm_offset as f32) / 10.0);
    face_west();
    delay(500);
    face_west();
}

#[auto_drive_sdk::main]
fn main() {
    go_home();
    // a hack, call this a second time to make fine adjustments after it's already closer
    go_home();
    print("GOING HOME");
}
