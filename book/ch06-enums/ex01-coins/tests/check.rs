// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch06_ex01::{value_in_cents, Coin};

#[test]
fn values() {
    assert_eq!(value_in_cents(Coin::Penny), 1);
    assert_eq!(value_in_cents(Coin::Nickel), 5);
    assert_eq!(value_in_cents(Coin::Dime), 10);
    assert_eq!(value_in_cents(Coin::Quarter), 25);
}
