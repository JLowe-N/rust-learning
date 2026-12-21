//! Exercise ch01-ex03: Placeholders in println!
//!
//! Print two lines using `{}` placeholders rather than writing the numbers into the text:
//!
//! ```text
//! Rust 1.0 was released in 2015
//! That is 11 years before 2026
//! ```
//!
//! Use the variables already in `main` and compute the gap (`current - released`)
//! in the program.
//!
//! Check it with: cargo test -p ch01-ex03

fn main() {
    let released = 2015;
    let current = 2026;
    // Print the two lines here.
    println!("Rust 1.0 was released in {released}");
    println!("That is {} years before {current}", current-released);
}
