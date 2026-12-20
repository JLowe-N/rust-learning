//! Exercise ch05-ex01: Define a struct
//!
//! Define a public struct `User` with four public fields: `active: bool`,
//! `username: String`, `email: String` and `sign_in_count: u64`.
//!
//! Then write `build_user`, which creates an active user with a sign-in count of 1. Use the
//! *field init shorthand* (`email,` instead of `email: email,`).
//!
//! Check it with: cargo test -p ch05-ex01

// Define `pub struct User { ... }` here.

pub fn build_user(email: String, username: String) -> User {
    todo!()
}
