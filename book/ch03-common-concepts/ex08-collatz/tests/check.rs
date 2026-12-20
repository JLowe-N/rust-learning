// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch03_ex08::collatz_steps;

#[test]
fn known_counts() {
    assert_eq!(collatz_steps(1), 0);
    assert_eq!(collatz_steps(2), 1);
    assert_eq!(collatz_steps(6), 8);
    assert_eq!(collatz_steps(27), 111);
}

#[test]
fn uses_break_with_value() {
    let src: String = include_str!("../src/lib.rs")
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect();
    assert!(src.contains("loop") && src.contains("break "), "use `loop` and `break <value>;`");
}
