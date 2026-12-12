export { HOST_FUNCTIONS } from "./host_functions.js";

export const ENQUEUE_URL =
  "https://cloud-autodrive.hugostechlab.com/autoscript/enqueue";
// TODO: ability to dynamically select URL
// export const ENQUEUE_URL = "http://localhost:3030/autoscript/enqueue";

export const AUTH_TOKEN = "your_secure_token_here";

export const BUILTIN_CODE = `
void print(string input)
    for char c in input
        putchar(c)
    putchar('\n')
`.trim();
