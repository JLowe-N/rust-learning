//! Exercise ch03-ex09: Integer overflow
//!
//! A `u8` holds 0 to 255. In a debug build, `250u8 + 10` panics; in release it wraps to 4.
//!
//! Write `add_capped(a, b)`, returning `a + b`, or `255` if the real sum would be bigger,
//! without the built-in `saturating_add` or `checked_add`.
//!
//! Hint: do the sum in a bigger type first: `a as u16 + b as u16`, then compare and convert back
//! with `as u8`.
//!
//! Check it with: cargo test -p ch03-ex09

pub fn add_capped(a: u8, b: u8) -> u8 {
    todo!()
}
