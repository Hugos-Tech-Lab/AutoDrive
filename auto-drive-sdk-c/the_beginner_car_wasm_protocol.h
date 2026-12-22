#ifndef THE_BEGINNER_H
#define THE_BEGINNER_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

// ---------------------------------------------------------
// FFI Imports (Mapped to the "host" module in WebAssembly)
// ---------------------------------------------------------

/** Delays the program execution by `milliseconds`. */
/**  */
/** Takes u8 so we don't wait too long (i.e. 255ms max) between cancellation checks. */
__attribute__((import_module("host"), import_name("delay")))
extern void delay(uint8_t milliseconds);

/** prints from memory */
__attribute__((import_module("host"), import_name("print")))
extern void print(const char * ptr, uint32_t len);

/** Writes a char to a cache. '\n' writes that cache to the logs. */
__attribute__((import_module("host"), import_name("putchar")))
extern void putchar(uint8_t value);

/** The number of milliseconds from the start of the month. */
__attribute__((import_module("host"), import_name("now")))
extern uint32_t now(void);

/** The number of milliseconds from when the microcontroller (mcu) started. */
__attribute__((import_module("host"), import_name("uptime")))
extern uint32_t uptime(void);

/** Gets the theoretical distance in millimeters travelled by the */
/** wheel during one complete wheel rotation. */
__attribute__((import_module("host"), import_name("get_left_wheel_circumference_mm")))
extern uint8_t get_left_wheel_circumference_mm(void);

/** Gets the number of magnets attached to the wheel (these magnets */
/** are detected by the hall sensor). */
/**  */
/** Number is hardcoded for the duration of the firmware. */
/**  */
/** Tip: Use this function in combination with `get_left_wheel_encoder_total_pulses` */
/** to know how far the wheel has moved. */
__attribute__((import_module("host"), import_name("get_left_wheel_encoder_pulses_per_rotation")))
extern uint32_t get_left_wheel_encoder_pulses_per_rotation(void);

/** Gets the number of times the magnet(s) on the wheel */
/** passes the hall sensor(s) attached to the chassis. */
/**  */
/** Number goes up when moving forward, and down when moving backwards. */
/**  */
/** Tip: useful in combination with `get_left_wheel_encoder_pulses_per_rotation` */
/** to know when the wheel has done a full rotation. Then additionally you */
/** can use the value returned by `get_left_wheel_circumference_mm` to know how */
/** far the wheel has moved along the ground. */
__attribute__((import_module("host"), import_name("get_left_wheel_encoder_total_pulses")))
extern int32_t get_left_wheel_encoder_total_pulses(void);

/** Sets the percentage of time the motor is powered. */
/**  */
/** Motor speed is controlled by rapidly applying power (voltage) on and off, */
/** if 'duty_cycle' is set to 1.0 the motor will be at 100% speed forward, */
/** at 0.0 will be 0% speed, at -1.0 will be -100% speed backwards. */
/**  */
/** Warning: the motor's actual speed WILL drift from day to day */
/** with the same duty cycle due to various factors including */
/** temperature, motor wear, etc. */
/** For a consistent motor speed you may use `get_left_wheel_total_pulses` */
/** in a closed-loop. */
__attribute__((import_module("host"), import_name("set_left_motor_pwm")))
extern void set_left_motor_pwm(int8_t duty_cycle);

/** Gets the theoretical distance in millimeters travelled by the */
/** wheel during one complete wheel rotation. */
__attribute__((import_module("host"), import_name("get_right_wheel_circumference_mm")))
extern uint8_t get_right_wheel_circumference_mm(void);

/** Gets the number of magnets attached to the wheel (these magnets */
/** are detected by the hall sensor). */
/**  */
/** Number is hardcoded for the duration of the firmware. */
/**  */
/** Tip: Use this function in combination with `get_right_wheel_encoder_total_pulses` */
/** to know how far the wheel has moved. */
__attribute__((import_module("host"), import_name("get_right_wheel_encoder_pulses_per_rotation")))
extern uint32_t get_right_wheel_encoder_pulses_per_rotation(void);

/** Gets the number of times the magnet(s) on the wheel */
/** passes the hall sensor(s) attached to the chassis. */
/**  */
/** Number goes up when moving forward, and down when moving backwards. */
/**  */
/** Tip: useful in combination with `get_right_wheel_encoder_pulses_per_rotation` */
/** to know when the wheel has done a full rotation. Then additionally you */
/** can use the value returned by `get_right_wheel_circumference_mm` to know how */
/** far the wheel has moved along the ground. */
__attribute__((import_module("host"), import_name("get_right_wheel_encoder_total_pulses")))
extern int32_t get_right_wheel_encoder_total_pulses(void);

/** Sets the percentage of time the motor is powered. */
/**  */
/** Motor speed is controlled by rapidly applying power (voltage) on and off, */
/** if 'duty_cycle' is set to 1.0 the motor will be at 100% speed forward, */
/** at 0.0 will be 0% speed, at -1.0 will be -100% speed backwards. */
/**  */
/** Warning: the motor's actual speed WILL drift from day to day */
/** with the same duty cycle due to various factors including */
/** temperature, motor wear, etc. */
/** For a consistent motor speed you may use `get_right_wheel_total_pulses` */
/** in a closed-loop. */
__attribute__((import_module("host"), import_name("set_right_motor_pwm")))
extern void set_right_motor_pwm(int8_t duty_cycle);

typedef struct {
    uint16_t field_0;
    uint16_t field_1;
    uint16_t field_2;
} get_official_position_ret_t;

/** Returns (x_mm, y_mm, direction_degrees) */
__attribute__((import_module("host"), import_name("get_official_position")))
extern void get_official_position(get_official_position_ret_t *out);

typedef struct {
    uint32_t field_0;
    uint32_t field_1;
    uint32_t field_2;
    uint32_t field_3;
    uint32_t field_4;
} get_ir_sensor_readings_ret_t;

__attribute__((import_module("host"), import_name("get_ir_sensor_readings")))
extern void get_ir_sensor_readings(get_ir_sensor_readings_ret_t *out);

__attribute__((import_module("host"), import_name("get_i32")))
extern int32_t get_i32(uint32_t key, uint32_t user);

__attribute__((import_module("host"), import_name("set_i32")))
extern void set_i32(uint32_t key, int32_t value);

typedef struct {
    uint16_t field_0;
    uint16_t field_1;
    uint16_t field_2;
} get_map_ret_t;

/** Returns (x_mm, y_mm, direction_degrees) */
__attribute__((import_module("host"), import_name("get_map")))
extern void get_map(get_map_ret_t *out);

#ifdef __cplusplus
}
#endif

#endif // THE_BEGINNER_H
