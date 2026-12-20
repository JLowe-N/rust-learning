// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use std::process::Command;

#[test]
fn prints_both_lines() {
    let out = Command::new(env!("CARGO_BIN_EXE_ch01-ex03")).output().expect("program should run");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "Rust 1.0 was released in 2015\nThat is 11 years before 2026\n"
    );
}

#[test]
fn uses_placeholders() {
    let src: String = include_str!("../src/main.rs")
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect();
    assert!(!src.contains("in 2015\""), "print the year with a {{}} placeholder, not as text");
    assert!(!src.contains("11 years"), "compute the 11, don't write it into the text");
}
