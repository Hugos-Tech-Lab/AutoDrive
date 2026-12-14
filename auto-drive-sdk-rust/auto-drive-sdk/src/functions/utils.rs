use the_beginner_car_wasm_protocol::guest;

pub use guest::now;
pub use guest::uptime;

pub fn delay(milliseconds: u64) {
    let mut milliseconds = milliseconds;
    while milliseconds > u8::MAX as u64 {
        guest::delay(u8::MAX);
        milliseconds -= u8::MAX as u64;
    }

    if milliseconds > 0 {
        guest::delay(milliseconds as u8);
    }
}

pub fn print(text: &str) {
    guest::print(text.as_ptr() as u32, text.len() as u32);
}
