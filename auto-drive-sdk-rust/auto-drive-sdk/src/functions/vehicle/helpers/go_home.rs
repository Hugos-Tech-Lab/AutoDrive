extern crate alloc;

use crate::functions::{
    utils::{delay, print},
    vehicle::{
        get_official_position,
        helpers::{
            move_forward::move_forward,
            move_to_angle::{face_east, face_north, face_south, face_west},
        },
    },
};
use alloc::format;

pub fn go_home() {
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
