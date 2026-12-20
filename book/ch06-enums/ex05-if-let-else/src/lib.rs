//! Exercise ch06-ex05: if let and let...else
//!
//! A `Quarter` carries the state it was minted in.
//!
//! - `count_quarters` counts the quarters in a slice. Use `if let` inside a `for` loop.
//! - `state_age` returns `Some(age)` for a quarter: `2026 - year_admitted` of its state.
//!   For any other coin, return `None` early with `let Coin::Quarter(state) = coin else { return None; };`.
//!
//! Check it with: cargo test -p ch06-ex05

#[derive(Debug, Clone, Copy)]
pub enum UsState {
    Alabama,
    Alaska,
    Hawaii,
}

impl UsState {
    pub fn year_admitted(&self) -> u16 {
        match self {
            UsState::Alabama => 1819,
            UsState::Alaska => 1959,
            UsState::Hawaii => 1959,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Coin {
    Penny,
    Quarter(UsState),
}

pub fn count_quarters(coins: &[Coin]) -> usize {
    todo!()
}

pub fn state_age(coin: Coin) -> Option<u16> {
    todo!()
}
