//! Exercise ch05-ex05: Rectangle methods
//!
//! The book's `Rectangle`, with an `impl` block:
//!
//! - `area(&self) -> u32`
//! - `can_hold(&self, other: &Rectangle) -> bool`: true if `other` fits strictly inside
//!   (both its width and height are smaller)
//! - `square(size: u32) -> Self`: an *associated function*, called as `Rectangle::square(3)`
//!
//! Check it with: cargo test -p ch05-ex05

#[derive(Debug, PartialEq)]
pub struct Rectangle {
    pub width: u32,
    pub height: u32,
}

impl Rectangle {
    // Your methods here.
}
