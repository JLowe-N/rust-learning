// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch04_ex02::shout_len;

#[test]
fn caller_keeps_the_string() {
    let s = String::from("hey");
    assert_eq!(shout_len(&s), 4);
    assert_eq!(s, "hey");
}
