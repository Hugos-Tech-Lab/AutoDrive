use the_beginner_car_wasm_protocol::guest;

pub fn set_left_motor_pwm(pwm: i8) {
    unsafe { guest::set_left_motor_pwm(pwm) }
}
