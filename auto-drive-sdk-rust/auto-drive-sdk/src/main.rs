#![no_main]
#![no_std]

extern crate alloc;

use alloc::format;
use auto_drive_sdk::functions::{
    self,
    utils::{delay, print},
};

#[auto_drive_sdk::main]
fn main() {
    print("maintaining rpm");
    // vehicle::helpers::maintain_rpm::maintain_rpm(200.0, 200.0);

    loop {
        let position = functions::vehicle::get_official_position();
        print(&format!("{position:?}"));
        delay(1000);
    }
}
