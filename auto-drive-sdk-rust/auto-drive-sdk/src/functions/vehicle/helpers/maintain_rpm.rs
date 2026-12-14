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

        let rotations = pulse_delta / self.ppr;
        let current_rpm = rotations / dt_minutes;

        if target_rpm == 0.0 {
            self.integral_error = 0.0;
            return (0.0, current_rpm);
        }

        let error = target_rpm - current_rpm;

        let max_integral = if self.ki > 0.0 { 127.0 / self.ki } else { 0.0 };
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

pub fn maintain_rpm(left_target_rpm: f32, right_target_rpm: f32) {
    let kp: f32 = 0.15;
    let ki: f32 = 0.4;
    let kf: f32 = 0.25;
    let min_pwm: f32 = 30.0;
    let k_sync: f32 = 40.0; // PWM correction per full rotation difference between wheels
    let sample_time_ms: u32 = 50; // 20 Hz update rate

    let left_ppr = vehicle::get_left_wheel_encoder_pulses_per_rotation();
    let right_ppr = vehicle::get_right_wheel_encoder_pulses_per_rotation();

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

    // Enable straight-line distance sync only when both wheels target the exact same RPM
    let sync_straight = (left_target_rpm - right_target_rpm).abs() < 0.01 && left_target_rpm != 0.0;

    let mut last_time = functions::utils::uptime();
    let mut log_timer_ms: u32 = 0;

    loop {
        let loop_start = functions::utils::uptime();
        let dt_ms = loop_start.wrapping_sub(last_time) as u32;

        if dt_ms > 0 {
            last_time = loop_start;

            let left_pulses = vehicle::get_left_wheel_encoder_total_pulses();
            let right_pulses = vehicle::get_right_wheel_encoder_total_pulses();

            let (mut left_raw, left_rpm) =
                left_controller.compute_raw_pwm(left_target_rpm, left_pulses, dt_ms);
            let (mut right_raw, right_rpm) =
                right_controller.compute_raw_pwm(right_target_rpm, right_pulses, dt_ms);

            // Cross-coupled sync: if left wheel has traveled further than right,
            // slow down left and speed up right until total rotations match.
            if sync_straight {
                let left_rot = left_controller.total_rotations(left_pulses);
                let right_rot = right_controller.total_rotations(right_pulses);
                let sync_correction = (left_rot - right_rot) * k_sync;

                left_raw -= sync_correction;
                right_raw += sync_correction;
            }

            let left_pwm = clamp_directional(left_raw, left_target_rpm);
            let right_pwm = clamp_directional(right_raw, right_target_rpm);

            vehicle::set_left_motor_pwm(left_pwm);
            vehicle::set_right_motor_pwm(right_pwm);

            log_timer_ms += dt_ms;
            if log_timer_ms >= 500 {
                log_timer_ms = 0;
                print(&format!(
                    "L: {left_rpm:.1} rpm (pwm {left_pwm}) | R: {right_rpm:.1} rpm (pwm {right_pwm})"
                ));
            }
        }

        let elapsed_ms = functions::utils::uptime().wrapping_sub(loop_start) as u32;
        if elapsed_ms < sample_time_ms {
            delay((sample_time_ms - elapsed_ms).into());
        }
    }
}
