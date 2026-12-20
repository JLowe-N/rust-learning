// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch06_ex05::{count_quarters, state_age, Coin, UsState};

#[test]
fn counts() {
    let coins = [Coin::Penny, Coin::Quarter(UsState::Alaska), Coin::Quarter(UsState::Hawaii), Coin::Penny];
    assert_eq!(count_quarters(&coins), 2);
    assert_eq!(count_quarters(&[]), 0);
}

#[test]
fn ages() {
    assert_eq!(state_age(Coin::Quarter(UsState::Alabama)), Some(207));
    assert_eq!(state_age(Coin::Quarter(UsState::Alaska)), Some(67));
    assert_eq!(state_age(Coin::Penny), None);
}

#[test]
fn uses_if_let_and_let_else() {
    let src: String = include_str!("../src/lib.rs")
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect();
    assert!(src.contains("if let"), "use `if let` in count_quarters");
    assert!(src.contains("else {") && src.contains("let Coin::Quarter"), "use `let ... else` in state_age");
}
