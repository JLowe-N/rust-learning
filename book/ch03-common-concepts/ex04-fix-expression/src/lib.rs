//! Exercise ch03-ex04: Statements and expressions
//!
//! Neither function compiles. Both have the same small mistake, which the book
//! explains in "Statements and Expressions". Fix them without adding `return`.
//!
//! Check it with: cargo test -p ch03-ex04

pub fn plus_one(x: i32) -> i32 {
    x + 1;
}

pub fn square(x: i32) -> i32 {
    let y = x * x;
    y;
}
