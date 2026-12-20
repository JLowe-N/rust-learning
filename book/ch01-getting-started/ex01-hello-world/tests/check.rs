// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use std::process::Command;

#[test]
fn prints_hello_world() {
    let out = Command::new(env!("CARGO_BIN_EXE_ch01-ex01")).output().expect("program should run");
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout), "Hello, world!\n");
}
