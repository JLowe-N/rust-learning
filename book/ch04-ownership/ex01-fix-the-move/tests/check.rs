// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch04_ex01::greeting_twice;

#[test]
fn says_hello_twice() {
    assert_eq!(greeting_twice(), "hello, hello");
}
