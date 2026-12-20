//! Exercise ch04-ex08: Longest word
//!
//! Return the longest word in `text` as a slice of it. Words are separated by single
//! spaces. If two words tie, return the first. Empty text gives `""`.
//!
//! You can't use `split` yet (that's iterators, chapter 13): track where the current word
//! started and compare lengths each time you reach a space or the end.
//!
//! Check it with: cargo test -p ch04-ex08

pub fn longest_word(text: &str) -> &str {
    todo!()
}
