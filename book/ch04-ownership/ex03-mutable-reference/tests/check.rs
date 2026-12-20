// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch04_ex03::exclaim;

#[test]
fn adds_a_bang() {
    let mut s = String::from("wow");
    exclaim(&mut s);
    exclaim(&mut s);
    assert_eq!(s, "wow!!");
}
