//! Exercise ch02-ex04: The full guessing game
//!
//! Now build the real game, as in the book: pick a secret number from 1 to 100 with the
//! `rand` crate (already in this exercise's `Cargo.toml`), read guesses from stdin, and print
//! `Too small!`, `Too big!` or `You win!` for each, skipping lines that aren't numbers.
//! Stop after a win, or when stdin ends.
//!
//! For the tests, if the environment variable `GUESS_SECRET` is set, use that number as
//! the secret instead of a random one:
//!
//! ```rust
//! let secret: u32 = match std::env::var("GUESS_SECRET") {
//!     Ok(s) => s.parse().expect("GUESS_SECRET must be a number"),
//!     Err(_) => rand::thread_rng().gen_range(1..=100),
//! };
//! ```
//!
//! Print only those three messages on stdout (prompts like "Please input your guess."
//! are fine too, but print them with `eprintln!` so they go to stderr).
//! Play it with `cargo run -p ch02-ex04`.
//!
//! Check it with: cargo test -p ch02-ex04

use rand::Rng;

fn main() {
    // Your game here.
}
