//! Exercise ch01-ex02: Fix the macro call
//!
//! This program doesn't compile. Read the compiler's error message carefully
//! (`cargo build -p ch01-ex02`), fix the code, and make it print `Hello, Cargo!`.
//!
//! Hint: `println` is a macro, not a function.
//!
//! Check it with: cargo test -p ch01-ex02

fn main() {
    println!("Hello, Cargo!")
}
