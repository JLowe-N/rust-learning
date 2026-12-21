// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use std::io::Write;
use std::process::{Command, Stdio};
use p1_text_stats::{Stats, stats, top_words};

fn words(list: &[(&str, usize)]) -> Vec<(String, usize)> {
    list.iter().map(|&(w, n)| (w.to_string(), n)).collect()
}

/// Runs the program with these arguments and stdin; returns (stdout, stderr, exit code).
fn run(args: &[&str], input: &str) -> (String, String, i32) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_p1-text-stats"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("program should start");
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

#[test]
fn counts_lines_words_and_chars() {
    assert_eq!(stats("one two\nthree\n"), Stats { lines: 2, words: 3, chars: 14 });
}

#[test]
fn counts_unicode_characters_not_bytes() {
    assert_eq!(stats("crème brûlée"), Stats { lines: 1, words: 2, chars: 12 });
}

#[test]
fn empty_text_is_all_zeros() {
    assert_eq!(stats(""), Stats { lines: 0, words: 0, chars: 0 });
}

#[test]
fn top_words_most_common_first() {
    assert_eq!(top_words("b a b c b a", 2), words(&[("b", 3), ("a", 2)]));
}

#[test]
fn top_words_ties_are_alphabetical() {
    assert_eq!(top_words("pear apple fig", 3), words(&[("apple", 1), ("fig", 1), ("pear", 1)]));
}

#[test]
fn top_words_ignores_case_and_edge_punctuation() {
    assert_eq!(
        top_words("The crab. THE crab! \"the\" -- don't", 5),
        words(&[("the", 3), ("crab", 2), ("don't", 1)])
    );
}

#[test]
fn top_words_returns_fewer_when_there_are_fewer() {
    assert_eq!(top_words("one one", 5), words(&[("one", 2)]));
    assert_eq!(top_words("", 5), words(&[]));
}

#[test]
fn program_reads_stdin() {
    let (out, _, code) = run(&[], "the crab and the shell\n");
    assert_eq!(code, 0);
    assert_eq!(out, "1 lines, 5 words, 23 characters\nTop words:\n2 the\n1 and\n1 crab\n1 shell\n");
}

#[test]
fn program_reads_a_file() {
    let path = std::env::temp_dir().join(format!("p1-text-stats-{}.txt", std::process::id()));
    std::fs::write(&path, "a b\na\n").unwrap();
    let (out, _, code) = run(&["--top", "1", path.to_str().unwrap()], "");
    std::fs::remove_file(&path).ok();
    assert_eq!(code, 0);
    assert_eq!(out, "2 lines, 3 words, 6 characters\nTop words:\n2 a\n");
}

#[test]
fn top_zero_prints_only_the_counts() {
    let (out, _, _) = run(&["--top", "0"], "x y\n");
    assert_eq!(out, "1 lines, 2 words, 4 characters\n");
}

#[test]
fn missing_file_is_an_error_not_a_panic() {
    let (out, err, code) = run(&["/no/such/file.txt"], "");
    assert_eq!(code, 1, "exit code");
    assert_eq!(out, "");
    assert!(err.starts_with("p1-text-stats: can't read /no/such/file.txt: "), "stderr was: {err}");
    assert!(!err.contains("panicked"), "stderr was: {err}");
}

#[test]
fn bad_arguments_print_usage() {
    for args in [&["--top"][..], &["--top", "many"], &["--frobnicate"], &["a.txt", "b.txt"]] {
        let (out, err, code) = run(args, "");
        assert_eq!(code, 2, "exit code for {args:?}");
        assert_eq!(out, "", "stdout for {args:?}");
        assert!(err.contains("usage"), "stderr for {args:?} was: {err}");
    }
}
