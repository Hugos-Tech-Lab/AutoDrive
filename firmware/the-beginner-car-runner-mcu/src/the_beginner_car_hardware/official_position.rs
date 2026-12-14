use std::sync::{Arc, Mutex, atomic::AtomicU16};

use the_beginner_car_spi_protocol::Position;

#[derive(Debug, Default)]
pub struct OfficialPosition {
    // pub x_mm: AtomicU16,
    // pub y_mm: AtomicU16,
    // pub heading_degrees: AtomicU16,
    all: Arc<Mutex<Option<Position>>>,
}

impl OfficialPosition {
    pub fn set(&self, position: Position) {
        let mut position_guard = self.all.lock().unwrap();
        *position_guard = Some(position);
    }

    pub fn get(&self) -> Position {
        let position_guard = self.all.lock().unwrap();
        position_guard.clone().unwrap_or_default()
    }
}
