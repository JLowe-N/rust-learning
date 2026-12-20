// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch03_ex07::fib;

#[test]
fn small() {
    let expected = [0, 1, 1, 2, 3, 5, 8, 13, 21, 34];
    for (n, want) in expected.iter().enumerate() {
        assert_eq!(fib(n as u32), *want, "fib({n})");
    }
}

#[test]
fn large() {
    assert_eq!(fib(90), 2_880_067_194_370_816_120);
}
