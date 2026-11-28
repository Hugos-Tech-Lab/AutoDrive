use std::sync::atomic::{AtomicU32, Ordering};

use the_beginner_car_spi_protocol::AutoScriptRunnerState;

pub struct AtomicAutoScriptState(AtomicU32);

impl AtomicAutoScriptState {
    pub const fn new(state: AutoScriptRunnerState) -> Self {
        Self(AtomicU32::new(state as u32))
    }

    pub fn store(&self, state: AutoScriptRunnerState) {
        self.0.store(state as u32, Ordering::Release);
    }

    pub fn load(&self) -> AutoScriptRunnerState {
        unsafe { std::mem::transmute::<u32, AutoScriptRunnerState>(self.0.load(Ordering::Acquire)) }
    }
}
