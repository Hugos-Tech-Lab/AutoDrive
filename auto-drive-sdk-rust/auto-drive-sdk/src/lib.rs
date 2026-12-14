#![no_std]

pub use auto_drive_sdk_macros::main;

pub mod functions;
pub mod objects;

use talc::{source::Claim, *};

#[global_allocator]
static TALC: TalcLock<spinning_top::RawSpinlock, Claim> = TalcLock::new(unsafe {
    static mut INITIAL_HEAP: [u8; min_first_heap_size::<DefaultBinning>() + 10000] =
        [0; min_first_heap_size::<DefaultBinning>() + 10000];

    Claim::array(&raw mut INITIAL_HEAP)
});
