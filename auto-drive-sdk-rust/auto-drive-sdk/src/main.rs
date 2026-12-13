#![no_main]
#![no_std]

use alloc::{format, vec};

extern crate alloc;

use auto_drive_sdk::functions::{
    utils::{self, delay},
    vehicle,
};
use talc::{source::Claim, *};

#[global_allocator]
static TALC: TalcLock<spinning_top::RawSpinlock, Claim> = TalcLock::new(unsafe {
    static mut INITIAL_HEAP: [u8; min_first_heap_size::<DefaultBinning>() + 10000] =
        [0; min_first_heap_size::<DefaultBinning>() + 10000];

    Claim::array(&raw mut INITIAL_HEAP)
});

#[auto_drive_sdk::main]
fn main() {
    let hi = vec![0, 1, 2, 3, 4, 5, 6, 7, 8];

    vehicle::get_left_wheel_encoder_pulses_per_rotation();

    let a = vehicle::get_official_position();

    // utils::print(&format!("{a:?}"));

    vehicle::set_left_motor_pwm(100);
    vehicle::set_right_motor_pwm(100);
    delay(6000);
}
