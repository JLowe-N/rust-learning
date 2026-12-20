//! Exercise ch04-ex04: One mutable borrow at a time
//!
//! This doesn't compile: `a` and `b` are both mutable borrows of `s`, alive at the same time.
//!
//! Rearrange the code so each borrow ends before the next starts. The result
//! must still be `"start, one, two"`. Don't use `clone`.
//!
//! Check it with: cargo test -p ch04-ex04

pub fn build() -> String {
    let mut s = String::from("start");
    let a = &mut s;
    let b = &mut s;
    a.push_str(", one");
    b.push_str(", two");
    s
}
