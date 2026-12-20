//! Exercise ch03-ex02: Shadowing
//!
//! `spaces` gets a string of spaces, such as `"   "`, and returns how many there are.
//! Do it the way the book shows shadowing: start with `let spaces = input;`, then
//! shadow `spaces` with its length (`spaces.len()`), changing its type from `&str` to `usize`.
//!
//! The test checks that the body really does reuse the name `spaces` with a second `let`.
//!
//! Check it with: cargo test -p ch03-ex02

pub fn spaces(input: &str) -> usize {
    todo!()
}
