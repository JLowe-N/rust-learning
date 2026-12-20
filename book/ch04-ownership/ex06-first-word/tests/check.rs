// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch04_ex06::first_word;

#[test]
fn finds_the_first_word() {
    assert_eq!(first_word("hello world"), "hello");
    assert_eq!(first_word("one"), "one");
    assert_eq!(first_word(""), "");
    assert_eq!(first_word(" leading"), "");
}

#[test]
fn works_on_a_string_too() {
    let s = String::from("borrow checker");
    assert_eq!(first_word(&s), "borrow");
}
