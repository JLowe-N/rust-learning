//! Exercise ch06-ex01: Coins and match
//!
//! The book's coin example: return how many cents each `Coin` is worth
//! (1, 5, 10, 25) using `match`.
//!
//! Check it with: cargo test -p ch06-ex01

pub enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

pub fn value_in_cents(coin: Coin) -> u8 {
    todo!()
}
