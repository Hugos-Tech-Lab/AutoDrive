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

    /// Writes a char to a cache. '\n' writes that cache to the logs.
    fn putchar(value: u8);

    /// The number of milliseconds from the start of the month.
    fn now() -> u32;

    /// The number of milliseconds from when the microcontroller (mcu) started.
    fn uptime() -> u32;

    // ==================
    // === WHEEL LEFT ===
    // ==================

    /// Gets the theoretical distance in millimeters travelled by the
    /// wheel during one complete wheel rotation.
    fn get_left_wheel_circumference_mm() -> u8;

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
    /// can use the value returned by `get_left_wheel_circumference_mm` to know how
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

    /// Gets the theoretical distance in millimeters travelled by the
    /// wheel during one complete wheel rotation.
    fn get_right_wheel_circumference_mm() -> u8;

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
    /// can use the value returned by `get_right_wheel_circumference_mm` to know how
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

    // ===================
    // = IR SENSOR ARRAY =
    // ===================

    // ==================
    // ==== POSITION ====
    // ==================

    /// Returns (x_mm, y_mm, direction_degrees)
    fn get_official_position() -> (u16, u16, u16);

    fn get_ir_sensor_readings() -> (u32, u32, u32, u32, u32);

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

    // ==================
    // ==== MAP ====
    // ==================

    /// Returns (x_mm, y_mm, direction_degrees)
    fn get_map() -> (u16, u16, u16);


}
