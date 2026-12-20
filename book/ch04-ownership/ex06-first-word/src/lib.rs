//! Exercise ch04-ex06: First word
//!
//! The book's slice example. Return the first word of `s`, that is, everything before the
//! first space, as a slice of `s`. If there's no space, the whole string is the word.
//!
//! Loop over `s.as_bytes().iter().enumerate()` looking for `b' '`, then return
//! `&s[..i]`.
//!
//! Check it with: cargo test -p ch04-ex06

pub fn first_word(s: &str) -> &str {
    todo!()
}
