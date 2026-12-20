// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch05_ex01::{build_user, User};

#[test]
fn builds() {
    let u: User = build_user(String::from("a@example.com"), String::from("ferris"));
    assert!(u.active);
    assert_eq!(u.username, "ferris");
    assert_eq!(u.email, "a@example.com");
    assert_eq!(u.sign_in_count, 1);
}

#[test]
fn uses_shorthand() {
    let src: String = include_str!("../src/lib.rs")
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect();
    assert!(!src.contains("email: email") && !src.contains("username: username"), "use the field init shorthand");
}
