(module
  ;; Everything the car offers is imported from "host".
  (import "host" "print" (func $print (param i32 i32)))
  (import "host" "delay" (func $delay (param i32)))

  ;; One 64 KB page of memory, with the text at address 0.
  (memory (export "memory") 1)
  (data (i32.const 0) "Hello from Wasm!")

  ;; The car calls this once. The run ends when it returns.
  (func (export "main")
    (call $print (i32.const 0) (i32.const 16)) ;; address, length
    (call $delay (i32.const 250))))
