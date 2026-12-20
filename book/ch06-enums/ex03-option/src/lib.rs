//! Exercise ch06-ex03: Option instead of null
//!
//! - `plus_one`: add one to the number inside a `Some`; `None` stays `None`.
//! - `divide`: return `Some(a / b)`, or `None` when `b` is 0.
//! - `or_zero`: return the number inside, or `0` for `None`. Use `match` (not `unwrap_or`).
//!
//! Check it with: cargo test -p ch06-ex03

pub fn plus_one(x: Option<i32>) -> Option<i32> {
    todo!()
}

pub fn divide(a: i32, b: i32) -> Option<i32> {
    todo!()
}

pub fn or_zero(x: Option<i32>) -> i32 {
    todo!()
}
