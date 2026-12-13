use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Debug, Default)]
pub struct OfficialPosition {
    pub position: AtomicU32,
}

impl OfficialPosition {
    // x_cm: 0.0..=10.0 cm, accuracy 1 mm
    // y_cm: 0.0..=10.0 cm, accuracy 1 mm
    // heading_radians: wrapped to 0..TAU
    pub fn set(&self, x_cm: f32, y_cm: f32, heading_radians: f32) {
        const XY_MAX: f32 = 10.0;
        const XY_SCALE: f32 = 10.0; // 1 mm = 0.1 cm

        const HEADING_BITS: u32 = 18;
        const HEADING_MAX: u32 = (1 << HEADING_BITS) - 1;

        // Clamp coordinates and quantize to 1 mm.
        let x = (x_cm.clamp(0.0, XY_MAX) * XY_SCALE).round() as u32;
        let y = (y_cm.clamp(0.0, XY_MAX) * XY_SCALE).round() as u32;

        // Wrap heading to [0, TAU).
        let heading = heading_radians.rem_euclid(std::f32::consts::TAU);

        let heading_encoded = (heading / std::f32::consts::TAU * (HEADING_MAX + 1) as f32) as u32;

        // Layout:
        // [ heading: 18 ][ y: 7 ][ x: 7 ]
        let packed = (heading_encoded << 14) | (y << 7) | x;

        self.position.store(packed, Ordering::Relaxed);
    }

    pub fn get(&self) -> (f32, f32, f32) {
        const HEADING_MASK: u32 = (1 << 18) - 1;

        let packed = self.get_raw();

        let x = (packed & 0x7F) as f32 / 10.0;
        let y = ((packed >> 7) & 0x7F) as f32 / 10.0;

        let heading_encoded = (packed >> 14) & HEADING_MASK;
        let heading = heading_encoded as f32 / (1 << 18) as f32 * std::f32::consts::TAU;

        (x, y, heading)
    }

    pub fn get_raw(&self) -> u32 {
        self.position.load(Ordering::Relaxed)
    }
}
