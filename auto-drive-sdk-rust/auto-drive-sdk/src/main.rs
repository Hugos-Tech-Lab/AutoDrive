#![no_main]
#![no_std]

extern crate alloc;

use core::{f32::consts::PI, panic::PanicMessage};

use alloc::format;
use auto_drive_sdk::functions::{
    self,
    utils::{self, delay, print},
    vehicle::{self, Position},
};

const WHEEL_DISTANCE_MM: u8 = 151;

// fn go_to(pos: Position) {
//     current
// }

fn spin_radians(radians: f32) {
    let rate_rpm = 20.0;

    let rate_ms = rate_rpm / (60.0 * 1000.0);

    let distance_along_circle = (WHEEL_DISTANCE_MM as f32 / 2.0) * radians.abs();

    print(&format!("distance_along_circle: {distance_along_circle}"));

    let how_many_rotations =
        distance_along_circle / vehicle::get_left_wheel_circumference_mm() as f32;

    print(&format!("how_many_rotations: {how_many_rotations}"));

    let how_long_we_spinning = how_many_rotations / rate_ms;

    print(&format!("how_long_we_spinning: {how_long_we_spinning}"));

    let left_count_before = vehicle::get_left_wheel_encoder_total_pulses();
    let right_count_before = vehicle::get_right_wheel_encoder_total_pulses();
    vehicle::helpers::maintain_rpm::rotate_wheels(
        -radians.signum() * rate_rpm,
        radians.signum() * rate_rpm,
        how_many_rotations,
        how_many_rotations,
    );
    let left_count_after = vehicle::get_left_wheel_encoder_total_pulses();
    let right_count_after = vehicle::get_right_wheel_encoder_total_pulses();

    //
    let real_num_rotations_left = (left_count_after - left_count_before) as f32
        / vehicle::get_left_wheel_encoder_pulses_per_rotation() as f32;
    let real_num_rotations_right = (right_count_after - right_count_before) as f32
        / vehicle::get_right_wheel_encoder_pulses_per_rotation() as f32;

    print(&format!(
        "real_num_rotations_left: {real_num_rotations_left}"
    ));
    print(&format!(
        "real_num_rotations_right: {real_num_rotations_right}"
    ));
}

fn go_to_angle(angle_degrees: u16) {
    let current_deg = vehicle::get_official_position()
        .heading_degrees
        .rem_euclid(360) as f32;
    let target_deg = angle_degrees.rem_euclid(360) as f32;

    // Shortest signed angle difference in [-180.0, 180.0]
    let mut diff_deg = current_deg - target_deg;
    if diff_deg > 180.0 {
        diff_deg -= 360.0;
    } else if diff_deg < -180.0 {
        diff_deg += 360.0;
    }

    let diff_rad = diff_deg.to_radians();

    print(&format!(
        "current: {current_deg} deg | diff: {diff_deg} deg ({diff_rad:.4} rad)"
    ));

    spin_radians(diff_rad);

    // vehicle::get_left_wheel_circumference_mm()
    // vehicle::get_left_wheel_encoder_pulses_per_rotation();
    // vehicle::get_left_wheel_encoder_total_pulses()
}

#[auto_drive_sdk::main]
fn main() {
    print("maintaining rpm");

    go_to_angle(100);

    // Ensure motors are completely off
    // vehicle::set_left_motor_pwm(0);
    // vehicle::set_right_motor_pwm(0);

    // let left_start = vehicle::get_left_wheel_encoder_total_pulses();
    // let right_start = vehicle::get_right_wheel_encoder_total_pulses();

    // print("=== PHASE 1: MANUAL WHEEL SPIN TEST (10 SECONDS) ===");
    // print("Spin LEFT wheel forward 1 full turn, then RIGHT wheel forward 1 full turn.");

    // for _ in 0..150 {
    //     let l_pulses = vehicle::get_left_wheel_encoder_total_pulses().wrapping_sub(left_start);
    //     let r_pulses = vehicle::get_right_wheel_encoder_total_pulses().wrapping_sub(right_start);

    //     print(&format!(
    //         "HAND SPIN -> L: {l_pulses} pulses | R: {r_pulses} pulses"
    //     ));
    //     delay(200);
    // }

    // print("=== PHASE 2: MOTOR DRIVE TEST (FORWARD & REVERSE) ===");

    // // Test Left Motor
    // let l0 = vehicle::get_left_wheel_encoder_total_pulses();
    // vehicle::set_left_motor_pwm(80);
    // delay(1000);
    // let l_fwd = vehicle::get_left_wheel_encoder_total_pulses().wrapping_sub(l0);

    // vehicle::set_left_motor_pwm(-80);
    // delay(1000);
    // let l_rev = vehicle::get_left_wheel_encoder_total_pulses()
    //     .wrapping_sub(l0)
    //     .wrapping_sub(l_fwd);
    // vehicle::set_left_motor_pwm(0);
    // delay(300);

    // // Test Right Motor
    // let r0 = vehicle::get_right_wheel_encoder_total_pulses();
    // vehicle::set_right_motor_pwm(80);
    // delay(1000);
    // let r_fwd = vehicle::get_right_wheel_encoder_total_pulses().wrapping_sub(r0);

    // vehicle::set_right_motor_pwm(-80);
    // delay(1000);
    // let r_rev = vehicle::get_right_wheel_encoder_total_pulses()
    //     .wrapping_sub(r0)
    //     .wrapping_sub(r_fwd);
    // vehicle::set_right_motor_pwm(0);

    // print(&format!(
    //     "MOTOR TEST -> L_fwd: {l_fwd} | L_rev: {l_rev} || R_fwd: {r_fwd} | R_rev: {r_rev}"
    // ));
    // print("=== DONE ===");
}
