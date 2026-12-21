//! Exercise ch02-ex01: Compare a guess
//!
//! Write `compare(guess, secret)` so it returns `Ordering::Less` when the guess is too
//! small, `Ordering::Greater` when it's too big and `Ordering::Equal` on a match.
//!
//! The book does this with `guess.cmp(&secret_number)`.
//!
//! Check it with: cargo test -p ch02-ex01

use std::cmp::Ordering;

pub fn compare(guess: u32, secret: u32) -> Ordering {
    guess.cmp(&secret)
}
