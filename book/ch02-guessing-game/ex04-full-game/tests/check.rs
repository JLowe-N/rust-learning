// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use std::io::Write;
use std::process::{Command, Stdio};

fn run(secret: &str, input: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ch02-ex04"))
        .env("GUESS_SECRET", secret)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("program should start");
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn plays_a_game() {
    assert_eq!(run("50", "25\n75\nabc\n50\n"), "Too small!\nToo big!\nYou win!\n");
}

#[test]
fn stops_after_win() {
    assert_eq!(run("7", "7\n8\n"), "You win!\n");
}

#[test]
fn ends_when_input_ends() {
    assert_eq!(run("7", "1\n"), "Too small!\n");
}

#[test]
fn uses_rand_for_the_secret() {
    let src: String = include_str!("../src/main.rs")
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect();
    assert!(src.contains("gen_range"), "pick the secret with rand's gen_range when GUESS_SECRET isn't set");
}
