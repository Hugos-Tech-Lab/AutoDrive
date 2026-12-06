# AutoDrive
AutoDrive - Be the quickest. Think you can code? Prove it.

CURRENT CHALLENGE: Get the car from START to FINISH as quick as possible.

## What is AutoDrive?

A platform to run code on devices in our lab. After compiling your code (compiled down to WASM), you upload the code to our servers and we run it physically in the lab. An oppurtunity to test your coding skills and see it live without ANY shortcuts (well you can always try...)

## How to get started?

Pick your language, here are some starter projects you can clone and adapt.

- Rust: [AutoDrive Rust Example](https://github.com/Hugos-Tech-Lab/AutoDrive-Rust-Example)

More to come soon, let me know what I should prioritize (only supporting languages that don't need a runtime and can be compiled to WASM).

<!-- - C++ with Conan: [AutoDrive Rust Example](https://github.com/Hugos-Tech-Lab/AutoDrive-C++-With-Conan-Example) -->


## Architecture overview.
```mermaid
flowchart LR
    p0["auto-drive-cloud 0.1.0"]
    p1["auto-drive-edge 0.1.0"]
    p2["auto-drive-edge-protocol 0.1.0"]
    p4["the-beginner-car-spi-protocol 0.1.0"]
    p5["tbc-core-firmware 0.1.0"]
    p6["the-beginner-car-tcp-protocol 0.1.0"]
    p3["tbc-runner-firmware 0.1.0"]
    p0 --> p2
    p1 --> p2
    p1 --> p6
    p3 --> p4
    p5 --> p4
    p5 --> p6
```

## Device Dashboards (Grafana)

- Auto Drive Cloud: [Dashboard](https://hugostechlab.grafana.net/public-dashboards/b4c0f91dc8ec4d2099b0f5fb6ae3dfbf)
- Auto Drive Edge (Alfa Passage): [Dashboard](https://hugostechlab.grafana.net/public-dashboards/b7b87c8a911646a5a6e3b43131fd4948)
- Raspberry Pi Model 4 B (Alfa Passage): [Dashboard](https://hugostechlab.grafana.net/public-dashboards/a73314b0452c47aba81d361d63200018)
- The Beginner Car (Alfa Passage): [Dashboard](https://hugostechlab.grafana.net/public-dashboards/d65b25969dcf46c1b631ac4f41bea44a)  
