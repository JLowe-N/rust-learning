// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch04_ex05::make_greeting;

#[test]
fn greets() {
    let g: String = make_greeting("Ferris");
    assert_eq!(g, "Hello, Ferris!");
}
