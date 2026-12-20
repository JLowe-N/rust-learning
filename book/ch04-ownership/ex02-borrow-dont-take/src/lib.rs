//! Exercise ch04-ex02: Borrow, don't take
//!
//! `shout_len` takes ownership of the `String`, so the caller loses it. The tests
//! call it as `shout_len(&s)` and then keep using `s`, so they don't compile yet.
//!
//! Change the function to *borrow* its argument instead. Its body doesn't need to change.
//!
//! Check it with: cargo test -p ch04-ex02

pub fn shout_len(s: String) -> usize {
    s.len() + 1
}
