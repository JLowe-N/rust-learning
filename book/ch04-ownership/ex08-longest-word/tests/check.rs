// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch04_ex08::longest_word;

#[test]
fn finds_longest() {
    assert_eq!(longest_word("the quick brown fox"), "quick");
    assert_eq!(longest_word("ownership is fundamental"), "fundamental");
}

#[test]
fn first_on_a_tie() {
    assert_eq!(longest_word("abc xyz"), "abc");
}

#[test]
fn edge_cases() {
    assert_eq!(longest_word(""), "");
    assert_eq!(longest_word("solo"), "solo");
}

#[test]
fn returns_a_slice_of_the_input() {
    let text = String::from("a slice please");
    let w = longest_word(&text);
    assert_eq!(w.as_ptr(), text[8..].as_ptr());
}
