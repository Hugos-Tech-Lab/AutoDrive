extern crate alloc;

use crate::functions::{
    utils::{delay, print},
    vehicle,
};
use alloc::format;

const WHEEL_DISTANCE_MM: u8 = 151;

/// Shortest signed angle difference from `current_deg` to `target_deg` in [-180.0, 180.0].
/// Positive = target is counter-clockwise (heading increases); negative = clockwise (heading decreases).
fn shortest_angle_diff_deg(current_deg: f32, target_deg: f32) -> f32 {
    let mut diff = target_deg - current_deg;
    if diff > 180.0 {
        diff -= 360.0;
    } else if diff < -180.0 {
        diff += 360.0;
    }
    diff
}

fn spin_radians(radians: f32) {
    let rate_rpm = 20.0;
    let distance_along_circle = (WHEEL_DISTANCE_MM as f32 / 2.0) * radians.abs();
    let how_many_rotations =
        distance_along_circle / vehicle::get_left_wheel_circumference_mm() as f32;

    vehicle::helpers::maintain_rpm::rotate_wheels(
        -radians.signum() * rate_rpm,
        radians.signum() * rate_rpm,
        how_many_rotations,
        how_many_rotations,
    );
}

/// Applies a tiny motor kick just strong enough to break static friction
/// and step 1-2 degrees, then brakes immediately.
fn nudge_spin(direction_sign: f32, error_deg_abs: f32) {
    // Keep PWM just above static friction (~43), and use very short pulse widths
    // since 28ms previously moved ~7-9 degrees.
    let (kick_pwm, pulse_ms): (i8, u64) = if error_deg_abs > 8.0 {
        (50, 22)
    } else if error_deg_abs > 4.0 {
        (48, 16)
    } else {
        (47, 12)
    };

    let dir = direction_sign as i8;
    vehicle::set_left_motor_pwm(-dir * kick_pwm);
    vehicle::set_right_motor_pwm(dir * kick_pwm);
    delay(pulse_ms);

    vehicle::set_left_motor_pwm(0);
    vehicle::set_right_motor_pwm(0);
}

pub fn move_to_angle(angle_degrees: u16) {
    let target_deg = angle_degrees.rem_euclid(360) as f32;
    let tolerance_deg = 1.0;
    let camera_settle_ms: u64 = 200;
    let max_correction_attempts = 20;

    let initial_deg = vehicle::get_official_position()
        .heading_degrees
        .rem_euclid(360) as f32;
    let initial_diff = shortest_angle_diff_deg(initial_deg, target_deg);

    print(&format!(
        "Start: {initial_deg} deg -> Target: {target_deg} deg (diff: {initial_diff:.1} deg)"
    ));

    // Coarse turn: undershoot by 5 deg so we approach from one side and finish with micro-nudges
    if initial_diff.abs() > 12.0 {
        let coarse_deg = initial_diff - (initial_diff.signum() * 5.0);
        spin_radians(coarse_deg.to_radians());
        delay(camera_settle_ms);
    }

    // Fine closed-loop micro-pulse adjustment
    for attempt in 1..=max_correction_attempts {
        let current_deg = vehicle::get_official_position()
            .heading_degrees
            .rem_euclid(360) as f32;
        let diff_deg = shortest_angle_diff_deg(current_deg, target_deg);

        print(&format!(
            "[Attempt {attempt}] current: {current_deg} deg | remaining error: {diff_deg:.1} deg"
        ));

        if diff_deg.abs() <= tolerance_deg {
            print(&format!("Locked on target within {tolerance_deg} deg!"));
            return;
        }

        nudge_spin(diff_deg.signum(), diff_deg.abs());
        delay(camera_settle_ms);
    }

    print("Finished angle adjustment (max attempts reached).");
}

/// Rotates the vehicle relative to its current heading by `delta_degrees`.
/// Positive = counter-clockwise (heading increases); negative = clockwise (heading decreases).
pub fn turn_by_angle(delta_degrees: i16) {
    let current_deg = vehicle::get_official_position()
        .heading_degrees
        .rem_euclid(360) as i32;

    let target_deg = (current_deg + delta_degrees as i32).rem_euclid(360) as u16;
    move_to_angle(target_deg);
}

pub fn turn_right() {
    turn_by_angle(-90);
}

pub fn turn_left() {
    turn_by_angle(90);
}

pub fn turn_around() {
    turn_by_angle(180);
}

pub fn face_east() {
    move_to_angle(0);
}

pub fn face_north() {
    move_to_angle(90);
}

pub fn face_west() {
    move_to_angle(180);
}

pub fn face_south() {
    move_to_angle(270);
}
