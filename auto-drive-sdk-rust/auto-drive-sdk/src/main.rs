#![no_main]
#![no_std]

extern crate alloc;

use auto_drive_sdk::functions::{
    self,
    utils::{delay, print},
    vehicle,
};

#[auto_drive_sdk::main]
fn main() {
    print("maintaining rpm");
    // vehicle::helpers::maintain_rpm::maintain_rpm(200.0, 200.0);

    loop {
        let position = functions::vehicle::get_official_position();
        delay(1000);
    }
}
