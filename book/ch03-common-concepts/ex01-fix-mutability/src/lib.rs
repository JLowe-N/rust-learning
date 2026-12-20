//! Exercise ch03-ex01: Fix the mutability
//!
//! `countdown_total` should add up `n + (n-1) + ... + 1`, but it doesn't compile.
//! Read the error, then make the smallest change that fixes it.
//!
//! Check it with: cargo test -p ch03-ex01

pub fn countdown_total(n: u32) -> u32 {
    let total = 0;
    let i = n;
    while i > 0 {
        total += i;
        i -= 1;
    }
    total
}
