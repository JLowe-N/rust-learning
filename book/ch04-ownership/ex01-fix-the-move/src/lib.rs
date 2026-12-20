//! Exercise ch04-ex01: Fix the move
//!
//! `greeting_twice` doesn't compile: `s2 = s1` *moves* the `String`, so `s1` can't
//! be used afterwards. Read the error (it points at both lines), then fix it so both
//! variables hold their own copy of the text.
//!
//! Keep both `s1` and `s2`; the fix is one method call.
//!
//! Check it with: cargo test -p ch04-ex01

pub fn greeting_twice() -> String {
    let s1 = String::from("hello");
    let s2 = s1;
    format!("{s1}, {s2}")
}
