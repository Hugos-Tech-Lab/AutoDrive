export { HOST_FUNCTIONS } from "./host_functions.js";

export const ENQUEUE_URL =
  "https://cloud-autodrive.hugostechlab.com/autoscript/enqueue";
export const CANCEL_URL =
  "https://cloud-autodrive.hugostechlab.com/autoscript/cancel";
// TODO: ability to dynamically select URL
// export const ENQUEUE_URL = "http://localhost:3030/autoscript/enqueue";
// NOTES FOR /autoscript/enqueue SSE endpoint
// Atm there are 3 SSE event types emitted:
// - event:log: This is a LogMessage matching the format of LogMessage.ts (or format undefined if the server for some reason cannot serialize properly.. unlikely)
// - event:cloud: This is a string describing what the cloud server just did. Likely will be the very first and very last message i.e. "Received the Script", or "Exiting".
// - event:run_uuid: This is a string containing the run uuid. Useful for cancelling the script or showing to the user what's happening.
// I also see :keep-alive, I suppose can be hidden from the user.

export const AUTH_TOKEN = "your_secure_token_here";

export const BUILTIN_CODE = `
void print(string input)
  int len = input.length + 1
  int ptr = alloc(len)
  int cur = ptr
 
  for char c in input
    writeInt(cur++, c)
 
  writeInt(cur++, '\n')
 
  print(ptr, input.length)
  allocReset()

void print(int input)
  print((string)input)

void print(float input)
  print((string)input)

void print(bool input)
  print((string)input)

void print(char input)
  print((string)input)
`.trim();
