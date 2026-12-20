//! Exercise ch04-ex05: No dangling references
//!
//! `make_greeting` tries to return a reference to a `String` that is dropped when the
//! function ends. The compiler refuses: the reference would dangle.
//!
//! Fix it by returning the `String` itself, moving ownership out to the caller.
//! The test calls `make_greeting("Ferris")` and expects `"Hello, Ferris!"`.
//!
//! Check it with: cargo test -p ch04-ex05

pub fn make_greeting(name: &str) -> &String {
    let s = format!("Hello, {name}!");
    &s
}
