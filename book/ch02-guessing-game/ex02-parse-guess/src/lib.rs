//! Exercise ch02-ex02: Parse a typed guess
//!
//! Input read from the keyboard ends with a newline and may have spaces around it.
//! Write `parse_guess` so it trims the input and parses it as a `u32`, returning the
//! `Result` from `parse` (don't call `expect` or `unwrap`).
//!
//! `"  42\n"` gives `Ok(42)`; `"forty"`, `""` and `"-3"` give an `Err`.
//!
//! Check it with: cargo test -p ch02-ex02

use std::num::ParseIntError;

pub fn parse_guess(input: &str) -> Result<u32, ParseIntError> {
    input.trim().parse()
}
