//! Exercise ch06-ex06: A small state machine
//!
//! Write an enum `Light` with variants `Red`, `Yellow` and `Green`, deriving
//! `Debug, PartialEq, Clone, Copy`, and two methods:
//!
//! - `next(self) -> Light`: Green → Yellow → Red → Green
//! - `seconds(&self) -> u32`: Red 30, Yellow 5, Green 25
//!
//! Then `cycle_time()` returns the seconds for one full cycle, computed by starting at
//! `Green` and calling `next` until you're back at `Green`.
//!
//! Check it with: cargo test -p ch06-ex06

// Define `pub enum Light` and its `impl` block here.

pub fn cycle_time() -> u32 {
    todo!()
}
