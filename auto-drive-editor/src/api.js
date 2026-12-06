export const ENQUEUE_URL = "https://cloud-autodrive.hugostechlab.com/autoscript/enqueue";
export const AUTH_TOKEN = "your_secure_token_here";

export const HOST_FUNCTIONS = [
  { signature: "void setLeftMotorPWM(int pwm)", importName: "set_motor_left_pwm" },
  { signature: "void delay(int ms)", importName: "delay" },
  { signature: "void putchar(char letter)", importName: "putchar" },
];

export const BUILTIN_CODE = `
void print(string input)
    for char c in input
        putchar(c)
    putchar('\n')
`.trim();
