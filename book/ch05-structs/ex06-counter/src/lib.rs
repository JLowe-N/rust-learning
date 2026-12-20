//! Exercise ch05-ex06: Methods that change self
//!
//! A `Counter` counts clicks up to a limit.
//!
//! - `Counter::new(limit)` starts at 0.
//! - `click(&mut self) -> bool` adds one and returns `true`, unless the count is already at
//!   the limit; then it changes nothing and returns `false`.
//! - `reset(&mut self)` sets the count back to 0.
//! - `count(&self) -> u32` returns the count.
//!
//! Think about which methods need `&self` and which need `&mut self`.
//!
//! Check it with: cargo test -p ch05-ex06

pub struct Counter {
    count: u32,
    limit: u32,
}

impl Counter {
    // Your methods here.
}
