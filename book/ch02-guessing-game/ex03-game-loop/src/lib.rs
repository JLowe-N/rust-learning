//! Exercise ch02-ex03: The game loop
//!
//! Write the guessing game's loop without the keyboard: `play` gets the secret number
//! and the lines the player typed, and returns the messages the game would print.
//!
//! For each line, in order:
//! - if it isn't a number, skip it (no message), like the book's `continue`;
//! - otherwise push `"Too small!"`, `"Too big!"` or `"You win!"`;
//! - stop at `"You win!"` and ignore any lines after it.
//!
//! Use `loop` or `for`, `match` and `cmp`, as in the book.
//!
//! Check it with: cargo test -p ch02-ex03
use std::cmp::Ordering;

pub fn play(secret: u32, lines: &[&str]) -> Vec<String> {
    let mut messages = Vec::new();
    for line in lines {
        let guess: u32 = match line.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        match guess.cmp(&secret) {
            Ordering::Less => messages.push("Too small!".to_string()),
            Ordering::Greater => messages.push("Too big!".to_string()),
            Ordering::Equal => {
                messages.push("You win!".to_string());
                break
            },
        }
    }
    messages
}
