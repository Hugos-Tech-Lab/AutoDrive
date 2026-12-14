// extern crate alloc;

// use crate::functions::{
//     utils::{delay, print},
//     vehicle,
// };
// use alloc::format;
// use core::f32::consts::{FRAC_PI_2, PI, TAU};

// const WHEEL_DISTANCE_MM: u8 = 151;

// /// Pure-Rust `sin(x)` for `#![no_std]` environments without `libm`.
// fn sin_f32(mut x: f32) -> f32 {
//     while x > PI {
//         x -= TAU;
//     }
//     while x < -PI {
//         x += TAU;
//     }
//     if x > FRAC_PI_2 {
//         x = PI - x;
//     } else if x < -FRAC_PI_2 {
//         x = -PI - x;
//     }
//     let x2 = x * x;
//     x * (1.0 - x2 * (1.0 / 6.0 - x2 * (1.0 / 120.0 - x2 / 5040.0)))
// }

// /// Pure-Rust `cos(x)` for `#![no_std]` environments without `libm`.
// fn cos_f32(x: f32) -> f32 {
//     sin_f32(x + FRAC_PI_2)
// }

// /// Shortest signed angle difference from `current_deg` to `target_deg` in [-180.0, 180.0].
// /// Positive = target is counter-clockwise (heading increases); negative = clockwise (heading decreases).
// fn shortest_angle_diff_deg(current_deg: f32, target_deg: f32) -> f32 {
//     let mut diff = target_deg - current_deg;
//     if diff > 180.0 {
//         diff -= 360.0;
//     } else if diff < -180.0 {
//         diff += 360.0;
//     }
//     diff
// }

// fn spin_radians(radians: f32) {
//     let rate_rpm = 20.0;
//     let distance_along_circle = (WHEEL_DISTANCE_MM as f32 / 2.0) * radians.abs();
//     let how_many_rotations =
//         distance_along_circle / vehicle::get_left_wheel_circumference_mm() as f32;

//     vehicle::helpers::maintain_rpm::rotate_wheels(
//         -radians.signum() * rate_rpm,
//         radians.signum() * rate_rpm,
//         how_many_rotations,
//         how_many_rotations,
//     );
// }

// /// Applies a tiny motor kick just strong enough to break static friction
// /// and step 1-2 degrees, then brakes immediately.
// fn nudge_spin(direction_sign: f32, error_deg_abs: f32) {
//     let (kick_pwm, pulse_ms): (i8, u64) = if error_deg_abs > 8.0 {
//         (50, 22)
//     } else if error_deg_abs > 4.0 {
//         (48, 16)
//     } else {
//         (47, 12)
//     };

//     let dir = direction_sign as i8;
//     vehicle::set_left_motor_pwm(-dir * kick_pwm);
//     vehicle::set_right_motor_pwm(dir * kick_pwm);
//     delay(pulse_ms);

//     vehicle::set_left_motor_pwm(0);
//     vehicle::set_right_motor_pwm(0);
// }

// /// Rotates the vehicle to an absolute heading in degrees [0, 360).
// pub fn move_to_angle(angle_degrees: u16) {
//     let target_deg = angle_degrees.rem_euclid(360) as f32;
//     let tolerance_deg = 1.0;
//     let camera_settle_ms: u64 = 200;
//     let max_correction_attempts = 20;

//     let initial_deg = vehicle::get_official_position()
//         .heading_degrees
//         .rem_euclid(360) as f32;
//     let initial_diff = shortest_angle_diff_deg(initial_deg, target_deg);

//     print(&format!(
//         "Start: {initial_deg} deg -> Target: {target_deg} deg (diff: {initial_diff:.1} deg)"
//     ));

//     // Coarse turn: undershoot by 5 deg so we approach from one side and finish with micro-nudges
//     if initial_diff.abs() > 12.0 {
//         let coarse_deg = initial_diff - (initial_diff.signum() * 5.0);
//         spin_radians(coarse_deg.to_radians());
//         delay(camera_settle_ms);
//     }

//     // Fine closed-loop micro-pulse adjustment
//     for attempt in 1..=max_correction_attempts {
//         let current_deg = vehicle::get_official_position()
//             .heading_degrees
//             .rem_euclid(360) as f32;
//         let diff_deg = shortest_angle_diff_deg(current_deg, target_deg);

//         print(&format!(
//             "[Attempt {attempt}] current: {current_deg} deg | remaining error: {diff_deg:.1} deg"
//         ));

//         if diff_deg.abs() <= tolerance_deg {
//             print(&format!("Locked on target within {tolerance_deg} deg!"));
//             return;
//         }

//         nudge_spin(diff_deg.signum(), diff_deg.abs());
//         delay(camera_settle_ms);
//     }

//     print("Finished angle adjustment (max attempts reached).");
// }

// /// Rotates the vehicle relative to its current heading by `delta_degrees`.
// /// Positive = counter-clockwise (heading increases); negative = clockwise (heading decreases).
// pub fn turn_by_angle(delta_degrees: i16) {
//     let current_deg = vehicle::get_official_position()
//         .heading_degrees
//         .rem_euclid(360) as i32;

//     let target_deg = (current_deg + delta_degrees as i32).rem_euclid(360) as u16;
//     move_to_angle(target_deg);
// }

// /// Drives straight open-loop for `distance_mm` (positive = forward, negative = backward).
// fn drive_mm(distance_mm: f32) {
//     let rate_rpm = 25.0;
//     let wheel_circ = vehicle::get_left_wheel_circumference_mm() as f32;
//     let rotations = distance_mm.abs() / wheel_circ;
//     let dir = distance_mm.signum();

//     vehicle::helpers::maintain_rpm::rotate_wheels(
//         dir * rate_rpm,
//         dir * rate_rpm,
//         rotations,
//         rotations,
//     );
// }

// /// Applies a brief symmetric PWM pulse to creep forward or backward by a few millimeters.
// fn nudge_drive(direction_sign: f32, error_mm_abs: f32) {
//     let (kick_pwm, pulse_ms): (i8, u64) = if error_mm_abs > 15.0 {
//         (50, 24)
//     } else if error_mm_abs > 6.0 {
//         (48, 16)
//     } else {
//         (47, 12)
//     };

//     let dir = direction_sign as i8;
//     vehicle::set_left_motor_pwm(dir * kick_pwm);
//     vehicle::set_right_motor_pwm(dir * kick_pwm);
//     delay(pulse_ms);

//     vehicle::set_left_motor_pwm(0);
//     vehicle::set_right_motor_pwm(0);
// }

// /// Moves the vehicle forward by `distance_cm` centimeters using a coarse drive
// /// followed by closed-loop camera micro-nudges.
// pub fn move_forward(distance_cm: f32) {
//     let target_mm = distance_cm * 10.0;
//     let tolerance_mm = 2.0;
//     let camera_settle_ms: u64 = 200;
//     let max_correction_attempts = 20;

//     let start_pos = vehicle::get_official_position();
//     let start_x = start_pos.x_mm as f32;
//     let start_y = start_pos.y_mm as f32;
//     let heading_rad = (start_pos.heading_degrees.rem_euclid(360) as f32).to_radians();

//     let dir_x = cos_f32(heading_rad);
//     let dir_y = sin_f32(heading_rad);

//     print(&format!(
//         "Move forward {distance_cm:.1} cm ({target_mm:.1} mm) from ({start_x:.1}, {start_y:.1}) at {} deg",
//         start_pos.heading_degrees
//     ));

//     // Coarse move: undershoot by 10 mm (1 cm) so we approach from one side
//     if target_mm.abs() > 20.0 {
//         let coarse_mm = target_mm - (target_mm.signum() * 10.0);
//         drive_mm(coarse_mm);
//         delay(camera_settle_ms);
//     }

//     // Fine closed-loop micro-pulse adjustment along the forward axis
//     for attempt in 1..=max_correction_attempts {
//         let pos = vehicle::get_official_position();
//         let dx = pos.x_mm as f32 - start_x;
//         let dy = pos.y_mm as f32 - start_y;

//         let traveled_mm = dx * dir_x + dy * dir_y;
//         let remaining_mm = target_mm - traveled_mm;

//         print(&format!(
//             "[Attempt {attempt}] traveled: {traveled_mm:.1} mm | remaining: {remaining_mm:.1} mm"
//         ));

//         if remaining_mm.abs() <= tolerance_mm {
//             print(&format!("Reached target within {tolerance_mm} mm!"));
//             return;
//         }

//         nudge_drive(remaining_mm.signum(), remaining_mm.abs());
//         delay(camera_settle_ms);
//     }

//     print("Finished forward movement (max attempts reached).");
// }
