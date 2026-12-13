#![no_std]

pub mod macros;

// Invoke the macro to generate the guest module and host trait
define_wasm_api! {
    // ==================
    // ===== UTILS ======
    // ==================

    /// Delays the program execution by `milliseconds`.
    ///
    /// Takes u8 so we don't wait too long (i.e. 255ms max) between cancellation checks.
    fn delay(milliseconds: u8);

    /// prints from memory
    fn print(ptr: u32, len: u32);

    fn putchar(value: u8);

    // ==================
    // === WHEEL LEFT ===
    // ==================

    /// Gets the theoretical distance in centimetres travelled by the
    /// wheel during one complete wheel rotation.
    fn get_left_wheel_circumference_cm() -> f32;

    /// Gets the number of magnets attached to the wheel (these magnets
    /// are detected by the hall sensor).
    ///
    /// Number is hardcoded for the duration of the firmware.
    ///
    /// Tip: Use this function in combination with `get_left_wheel_encoder_total_pulses`
    /// to know how far the wheel has moved.
    fn get_left_wheel_encoder_pulses_per_rotation() -> u32;

    /// Gets the number of times the magnet(s) on the wheel
    /// passes the hall sensor(s) attached to the chassis.
    ///
    /// Number goes up when moving forward, and down when moving backwards.
    ///
    /// Tip: useful in combination with `get_left_wheel_encoder_pulses_per_rotation`
    /// to know when the wheel has done a full rotation. Then additionally you
    /// can use the value returned by `get_left_wheel_circumference_cm` to know how
    /// far the wheel has moved along the ground.
    fn get_left_wheel_encoder_total_pulses() -> i32;

    /// Sets the percentage of time the motor is powered.
    ///
    /// Motor speed is controlled by rapidly applying power (voltage) on and off,
    /// if 'duty_cycle' is set to 1.0 the motor will be at 100% speed forward,
    /// at 0.0 will be 0% speed, at -1.0 will be -100% speed backwards.
    ///
    /// Warning: the motor's actual speed WILL drift from day to day
    /// with the same duty cycle due to various factors including
    /// temperature, motor wear, etc.
    /// For a consistent motor speed you may use `get_left_wheel_total_pulses`
    /// in a closed-loop.
    fn set_left_motor_pwm(duty_cycle: i8);

    // ===================
    // === WHEEL RIGHT ===
    // ===================
    //

    /// Gets the theoretical distance in centimetres travelled by the
    /// wheel during one complete wheel rotation.
    fn get_right_wheel_circumference_cm() -> f32;

    /// Gets the number of magnets attached to the wheel (these magnets
    /// are detected by the hall sensor).
    ///
    /// Number is hardcoded for the duration of the firmware.
    ///
    /// Tip: Use this function in combination with `get_right_wheel_encoder_total_pulses`
    /// to know how far the wheel has moved.
    fn get_right_wheel_encoder_pulses_per_rotation() -> u32;

    /// Gets the number of times the magnet(s) on the wheel
    /// passes the hall sensor(s) attached to the chassis.
    ///
    /// Number goes up when moving forward, and down when moving backwards.
    ///
    /// Tip: useful in combination with `get_right_wheel_encoder_pulses_per_rotation`
    /// to know when the wheel has done a full rotation. Then additionally you
    /// can use the value returned by `get_right_wheel_circumference_cm` to know how
    /// far the wheel has moved along the ground.
    fn get_right_wheel_encoder_total_pulses() -> i32;

    /// Sets the percentage of time the motor is powered.
    ///
    /// Motor speed is controlled by rapidly applying power (voltage) on and off,
    /// if 'duty_cycle' is set to 1.0 the motor will be at 100% speed forward,
    /// at 0.0 will be 0% speed, at -1.0 will be -100% speed backwards.
    ///
    /// Warning: the motor's actual speed WILL drift from day to day
    /// with the same duty cycle due to various factors including
    /// temperature, motor wear, etc.
    /// For a consistent motor speed you may use `get_right_wheel_total_pulses`
    /// in a closed-loop.
    fn set_right_motor_pwm(duty_cycle: i8);

    ////////////////////////////////////////////

    /// Sets the onboard LED color
    fn set_onboard_led_color(r: u8, g: u8, b: u8);

    fn set_led_left_on();

    fn set_led_left_off();

    fn set_led_right_on();

    fn set_led_right_off();

    // ===================
    // = IR SENSOR ARRAY =
    // ===================

    fn get_ir_front_far_left_value() -> u16;

    fn get_ir_front_left_value() -> u16;

    fn get_ir_front_center_value() -> u16;

    fn get_ir_front_right_value() -> u16;

    fn get_ir_front_far_right_value() -> u16;

    fn get_ir_back_center_value() -> u16;

    fn get_ir_back_left_value() -> u16;

    // ==================
    // ==== POSITION ====
    // ==================

    // fn get_official_position(&mut x_cm: f32, &mut y_cm: f32, &mut heading: f32);

    fn get_official_position() -> u32;

    fn get_official_position_x_cm() -> f32;

    fn get_official_position_y_cm() -> f32;

    fn get_official_heading_radians() -> f32;

    // ==================
    // ===== CONFIG =====
    // ==================

    // key must be of maximum 10 characters
    // user must be of maximum 5 characters
    fn get_i32(key: u32, user: u32) -> i32;

    // key must be of maximum 10 characters
    fn set_i32(key: u32, value: i32);

    // set_config_pwm_to_rpm(0,0);
    // set_config_pwm_to_rpm(127, 500);
    // fn set_config_pwm_to_rpm(pwm: u32, rpm: u32);

}
