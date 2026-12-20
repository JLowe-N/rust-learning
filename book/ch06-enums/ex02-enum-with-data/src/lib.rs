//! Exercise ch06-ex02: Variants that carry data
//!
//! Each `Message` variant carries different data. Write `describe` to return:
//!
//! - `Quit` → `"quit"`
//! - `Move { x, y }` → `"move to 3,-4"`
//! - `Write(text)` → `"write: hello"`
//! - `ChangeColor(r, g, b)` → `"color #ff8000"` (hex, two lowercase digits each: `{:02x}`)
//!
//! Destructure the data inside each `match` arm.
//!
//! Check it with: cargo test -p ch06-ex02

pub enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(u8, u8, u8),
}

impl Message {
    pub fn describe(&self) -> String {
        todo!()
    }
}
