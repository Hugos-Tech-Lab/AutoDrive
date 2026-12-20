use serde::{Deserialize, Serialize};

use crate::auto_drive_edge_service::v1;

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS, PartialEq)]
#[ts(export)]
pub struct Position {
    pub number_plate: String,
    pub x_mm: u16,
    pub y_mm: u16,
    pub heading_degrees: u16,
    pub time_since_month_start_ms: u32,
}

impl From<Position> for v1::Position {
    fn from(value: Position) -> Self {
        v1::Position {
            number_plate: value.number_plate,
            x_mm: value.x_mm as u32,
            y_mm: value.y_mm as u32,
            heading_degrees: value.heading_degrees as u32,
            time_since_month_start_ms: value.time_since_month_start_ms,
        }
    }
}

impl From<v1::Position> for Position {
    fn from(value: v1::Position) -> Self {
        Position {
            number_plate: value.number_plate,
            x_mm: value.x_mm as u16,
            y_mm: value.y_mm as u16,
            heading_degrees: value.heading_degrees as u16,
            time_since_month_start_ms: value.time_since_month_start_ms,
        }
    }
}
