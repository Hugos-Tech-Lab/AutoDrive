extern crate alloc;
use crate::functions::{
    self,
    utils::{delay, print},
    vehicle,
};

use alloc::format;

struct MotorPi {
    kp: f32,
    ki: f32,
    kf: f32,
    min_pwm: f32,
    ppr: f32,
    start_pulses: i32,
    last_pulses: i32,
    integral_error: f32,
}

impl MotorPi {
    fn new(kp: f32, ki: f32, kf: f32, min_pwm: f32, ppr: u32, initial_pulses: i32) -> Self {
        Self {
            kp,
            ki,
            kf,
            min_pwm,
            ppr: ppr as f32,
            start_pulses: initial_pulses,
            last_pulses: initial_pulses,
            integral_error: 0.0,
        }
    }

    fn total_rotations(&self, current_pulses: i32) -> f32 {
        current_pulses.wrapping_sub(self.start_pulses) as f32 / self.ppr
    }

    fn compute_raw_pwm(&mut self, target_rpm: f32, current_pulses: i32, dt_ms: u32) -> (f32, f32) {
        let dt_seconds = (dt_ms as f32) / 1_000.0;
        let dt_minutes = dt_seconds / 60.0;

        let pulse_delta = current_pulses.wrapping_sub(self.last_pulses) as f32;
        self.last_pulses = current_pulses;

        let current_rpm = (pulse_delta / self.ppr) / dt_minutes;

        if target_rpm == 0.0 {
            self.integral_error = 0.0;
            return (0.0, current_rpm);
        }

        let error = target_rpm - current_rpm;

        let max_integral = if self.ki > 0.0 { 60.0 / self.ki } else { 0.0 };
        self.integral_error =
            (self.integral_error + error * dt_seconds).clamp(-max_integral, max_integral);

        let feedforward = (target_rpm.signum() * self.min_pwm) + (self.kf * target_rpm);
        let raw_pwm = feedforward + (self.kp * error) + (self.ki * self.integral_error);

        (raw_pwm, current_rpm)
    }
}

fn clamp_directional(raw_pwm: f32, target_rpm: f32) -> i8 {
    if target_rpm > 0.0 {
        raw_pwm.clamp(0.0, 127.0) as i8
    } else if target_rpm < 0.0 {
        raw_pwm.clamp(-127.0, 0.0) as i8
    } else {
        0
    }
}

pub fn rotate_wheels(
    left_target_rpm: f32,
    right_target_rpm: f32,
    left_target_rotations: f32,
    right_target_rotations: f32,
) {
    // Tuned from Phase 2 hardware test (~265 RPM at PWM 80 on both motors)
    let kp: f32 = 0.12;
    let ki: f32 = 0.5;
    let kf: f32 = 0.22;
    let min_pwm: f32 = 43.0; // Symmetric for both wheels (L: 212/-210, R: 219/-208)
    let k_sync: f32 = 35.0;

    let pi_update_ms: u32 = 50; // 20 Hz PI velocity loop (clean 48-PPR pulse counts)
    let poll_ms: u64 = 5; // 200 Hz encoder stop check so we never overshoot target pulse
    let coast_compensation_pulses: f32 = 0.5;

    let left_target_rot = left_target_rotations.abs();
    let right_target_rot = right_target_rotations.abs();

    let left_ppr = vehicle::get_left_wheel_encoder_pulses_per_rotation();
    let right_ppr = vehicle::get_right_wheel_encoder_pulses_per_rotation();

    let left_stop_rot =
        (left_target_rot - (coast_compensation_pulses / left_ppr.max(1) as f32)).max(0.0);
    let right_stop_rot =
        (right_target_rot - (coast_compensation_pulses / right_ppr.max(1) as f32)).max(0.0);

    let mut left_controller = MotorPi::new(
        kp,
        ki,
        kf,
        min_pwm,
        left_ppr,
        vehicle::get_left_wheel_encoder_total_pulses(),
    );

    let mut right_controller = MotorPi::new(
        kp,
        ki,
        kf,
        min_pwm,
        right_ppr,
        vehicle::get_right_wheel_encoder_total_pulses(),
    );

    let sync_wheels = (left_target_rot - right_target_rot).abs() < 0.001
        && left_target_rpm != 0.0
        && right_target_rpm != 0.0;

    // Apply initial feedforward PWM immediately so both motors start on millisecond 0
    let mut last_left_pwm: i8 = if left_target_rpm != 0.0 {
        clamp_directional(
            left_target_rpm.signum() * min_pwm + kf * left_target_rpm,
            left_target_rpm,
        )
    } else {
        0
    };
    let mut last_right_pwm: i8 = if right_target_rpm != 0.0 {
        clamp_directional(
            right_target_rpm.signum() * min_pwm + kf * right_target_rpm,
            right_target_rpm,
        )
    } else {
        0
    };

    vehicle::set_left_motor_pwm(last_left_pwm);
    vehicle::set_right_motor_pwm(last_right_pwm);

    let mut last_pi_time = functions::utils::uptime();
    let mut log_timer_ms: u32 = 0;

    loop {
        let now = functions::utils::uptime();

        let left_pulses = vehicle::get_left_wheel_encoder_total_pulses();
        let right_pulses = vehicle::get_right_wheel_encoder_total_pulses();

        let left_rot = left_controller.total_rotations(left_pulses).abs();
        let right_rot = right_controller.total_rotations(right_pulses).abs();

        let left_done = left_target_rpm == 0.0 || left_rot >= left_stop_rot;
        let right_done = right_target_rpm == 0.0 || right_rot >= right_stop_rot;

        if left_done && right_done {
            break;
        }

        // Stop an individual wheel immediately if it reaches target before the next PI tick
        if left_done && last_left_pwm != 0 {
            last_left_pwm = 0;
            vehicle::set_left_motor_pwm(0);
        }
        if right_done && last_right_pwm != 0 {
            last_right_pwm = 0;
            vehicle::set_right_motor_pwm(0);
        }

        let dt_ms = now.wrapping_sub(last_pi_time) as u32;
        if dt_ms >= pi_update_ms {
            last_pi_time = now;

            let (mut left_raw, left_rpm) = if left_done {
                (0.0, 0.0)
            } else {
                left_controller.compute_raw_pwm(left_target_rpm, left_pulses, dt_ms)
            };

            let (mut right_raw, right_rpm) = if right_done {
                (0.0, 0.0)
            } else {
                right_controller.compute_raw_pwm(right_target_rpm, right_pulses, dt_ms)
            };

            if sync_wheels {
                let rot_diff = left_rot - right_rot;
                let sync_correction = rot_diff * k_sync;

                left_raw -= sync_correction * left_target_rpm.signum();
                right_raw += sync_correction * right_target_rpm.signum();
            }

            let left_pwm = if left_done {
                0
            } else {
                clamp_directional(left_raw, left_target_rpm)
            };
            let right_pwm = if right_done {
                0
            } else {
                clamp_directional(right_raw, right_target_rpm)
            };

            // Only write PWM when value changes (prevents resetting MCU hardware PWM timer)
            if left_pwm != last_left_pwm {
                last_left_pwm = left_pwm;
                vehicle::set_left_motor_pwm(left_pwm);
            }
            if right_pwm != last_right_pwm {
                last_right_pwm = right_pwm;
                vehicle::set_right_motor_pwm(right_pwm);
            }

            log_timer_ms += dt_ms;
            if log_timer_ms >= 250 {
                log_timer_ms = 0;
                print(&format!(
                    "L: {left_rpm:.1} rpm pwm={left_pwm} ({left_rot:.2}/{left_target_rot:.2}) | R: {right_rpm:.1} rpm pwm={right_pwm} ({right_rot:.2}/{right_target_rot:.2})"
                ));
            }
        }

        delay(poll_ms);
    }

    vehicle::set_left_motor_pwm(0);
    vehicle::set_right_motor_pwm(0);
}
