//! Exercise ch05-ex04: Make it printable
//!
//! The tests print a `Point` with `{:?}` and compare two with `==`, and neither compiles
//! yet. The compiler's error says which traits are missing and even suggests the line to add.
//!
//! Add the one `#[derive(...)]` line it needs. Don't write anything by hand.
//!
//! Check it with: cargo test -p ch05-ex04

pub struct Point {
    pub x: i32,
    pub y: i32,
}
