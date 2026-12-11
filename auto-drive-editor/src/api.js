export const ENQUEUE_URL =
  "https://cloud-autodrive.hugostechlab.com/autoscript/enqueue";
export const AUTH_TOKEN = "your_secure_token_here";

export const HOST_FUNCTIONS = [
  { signature: "void delay(int milliseconds)", importName: "delay" },
  { signature: "void print(int ptr, int len)", importName: "print" },
  { signature: "void putchar(int value)", importName: "putchar" },
  {
    signature: "float getLeftWheelCircumferenceCm()",
    importName: "get_left_wheel_circumference_cm",
  },
  {
    signature: "int getLeftWheelEncoderPulsesPerRotation()",
    importName: "get_left_wheel_encoder_pulses_per_rotation",
  },
  {
    signature: "int getLeftWheelEncoderTotalPulses()",
    importName: "get_left_wheel_encoder_total_pulses",
  },
  {
    signature: "void setLeftMotorPwm(int duty_cycle)",
    importName: "set_left_motor_pwm",
  },
  {
    signature: "float getRightWheelCircumferenceCm()",
    importName: "get_right_wheel_circumference_cm",
  },
  {
    signature: "int getRightWheelEncoderPulsesPerRotation()",
    importName: "get_right_wheel_encoder_pulses_per_rotation",
  },
  {
    signature: "int getRightWheelEncoderTotalPulses()",
    importName: "get_right_wheel_encoder_total_pulses",
  },
  {
    signature: "void setRightMotorPwm(int duty_cycle)",
    importName: "set_right_motor_pwm",
  },
  {
    signature: "void setOnboardLedColor(int r, int g, int b)",
    importName: "set_onboard_led_color",
  },
  { signature: "void setLedLeftOn()", importName: "set_led_left_on" },
  { signature: "void setLedLeftOff()", importName: "set_led_left_off" },
  { signature: "void setLedRightOn()", importName: "set_led_right_on" },
  { signature: "void setLedRightOff()", importName: "set_led_right_off" },
  {
    signature: "int getIrFrontFarLeftValue()",
    importName: "get_ir_front_far_left_value",
  },
  {
    signature: "int getIrFrontLeftValue()",
    importName: "get_ir_front_left_value",
  },
  {
    signature: "int getIrFrontCenterValue()",
    importName: "get_ir_front_center_value",
  },
  {
    signature: "int getIrFrontRightValue()",
    importName: "get_ir_front_right_value",
  },
  {
    signature: "int getIrFrontFarRightValue()",
    importName: "get_ir_front_far_right_value",
  },
  {
    signature: "int getIrBackCenterValue()",
    importName: "get_ir_back_center_value",
  },
  {
    signature: "int getIrBackLeftValue()",
    importName: "get_ir_back_left_value",
  },
  {
    signature: "float getOfficialPositionXCm()",
    importName: "get_official_position_x_cm",
  },
  {
    signature: "float getOfficialPositionYCm()",
    importName: "get_official_position_y_cm",
  },
  {
    signature: "float getOfficialHeadingRadians()",
    importName: "get_official_heading_radians",
  },
  { signature: "int getI32(int key, int user)", importName: "get_i32" },
  { signature: "void setI32(int key, int value)", importName: "set_i32" },
];

export const BUILTIN_CODE = `
void print(string input)
    for char c in input
        putchar(c)
    putchar('\n')
`.trim();
