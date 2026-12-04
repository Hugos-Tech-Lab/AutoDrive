#ifndef THE_BEGINNER_H
#define THE_BEGINNER_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

// ---------------------------------------------------------
// FFI Imports (Mapped to the "host" module in WebAssembly)
// ---------------------------------------------------------

/** takes u8 so we don't wait too long (i.e. 255ms max) between cancellation checks */
__attribute__((import_module("host"), import_name("delay")))
extern void delay(uint8_t milliseconds);

/** prints from memory */
__attribute__((import_module("host"), import_name("print")))
extern void print(const char * ptr, uint32_t len);

__attribute__((import_module("host"), import_name("putchar")))
extern void putchar(uint8_t value);

__attribute__((import_module("host"), import_name("set_motor_left_pwm")))
extern void set_motor_left_pwm(int8_t pwm);

__attribute__((import_module("host"), import_name("get_wheel_left_circumference_cm")))
extern float get_wheel_left_circumference_cm(void);

__attribute__((import_module("host"), import_name("get_wheel_left_pulses_per_rotation")))
extern uint32_t get_wheel_left_pulses_per_rotation(void);

__attribute__((import_module("host"), import_name("get_wheel_left_total_pulses")))
extern int32_t get_wheel_left_total_pulses(void);

__attribute__((import_module("host"), import_name("set_motor_right_pwm")))
extern void set_motor_right_pwm(int8_t pwm);

__attribute__((import_module("host"), import_name("get_wheel_right_circumference_cm")))
extern float get_wheel_right_circumference_cm(void);

__attribute__((import_module("host"), import_name("get_wheel_right_pulses_per_rotation")))
extern uint32_t get_wheel_right_pulses_per_rotation(void);

__attribute__((import_module("host"), import_name("get_wheel_right_total_pulses")))
extern int32_t get_wheel_right_total_pulses(void);

/** Sets the onboard LED color */
__attribute__((import_module("host"), import_name("set_onboard_led_color")))
extern void set_onboard_led_color(uint8_t r, uint8_t g, uint8_t b);

__attribute__((import_module("host"), import_name("set_led_left_on")))
extern void set_led_left_on(void);

__attribute__((import_module("host"), import_name("set_led_left_off")))
extern void set_led_left_off(void);

__attribute__((import_module("host"), import_name("set_led_right_on")))
extern void set_led_right_on(void);

__attribute__((import_module("host"), import_name("set_led_right_off")))
extern void set_led_right_off(void);

__attribute__((import_module("host"), import_name("get_ir_front_far_left_value")))
extern uint16_t get_ir_front_far_left_value(void);

__attribute__((import_module("host"), import_name("get_ir_front_left_value")))
extern uint16_t get_ir_front_left_value(void);

__attribute__((import_module("host"), import_name("get_ir_front_center_value")))
extern uint16_t get_ir_front_center_value(void);

__attribute__((import_module("host"), import_name("get_ir_front_right_value")))
extern uint16_t get_ir_front_right_value(void);

__attribute__((import_module("host"), import_name("get_ir_front_far_right_value")))
extern uint16_t get_ir_front_far_right_value(void);

__attribute__((import_module("host"), import_name("get_ir_back_center_value")))
extern uint16_t get_ir_back_center_value(void);

__attribute__((import_module("host"), import_name("get_ir_back_left_value")))
extern uint16_t get_ir_back_left_value(void);

__attribute__((import_module("host"), import_name("get_pos_x")))
extern float get_pos_x(void);

__attribute__((import_module("host"), import_name("get_pos_y")))
extern float get_pos_y(void);

__attribute__((import_module("host"), import_name("get_rotation_radians")))
extern float get_rotation_radians(void);

__attribute__((import_module("host"), import_name("set_config_recommended_pwm")))
extern void set_config_recommended_pwm(int16_t rpm, int8_t pwm);

__attribute__((import_module("host"), import_name("get_config_recommended_pwm")))
extern int8_t get_config_recommended_pwm(int16_t rpm);

__attribute__((import_module("host"), import_name("get_config_recommended_pos_min_rpm")))
extern int16_t get_config_recommended_pos_min_rpm(void);

__attribute__((import_module("host"), import_name("get_config_recommended_pos_max_rpm")))
extern int16_t get_config_recommended_pos_max_rpm(void);

__attribute__((import_module("host"), import_name("get_config_recommended_neg_min_rpm")))
extern int16_t get_config_recommended_neg_min_rpm(void);

__attribute__((import_module("host"), import_name("get_config_recommended_neg_max_rpm")))
extern int16_t get_config_recommended_neg_max_rpm(void);

#ifdef __cplusplus
}
#endif

#endif // THE_BEGINNER_H
