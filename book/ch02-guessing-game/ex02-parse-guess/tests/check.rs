// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch02_ex02::parse_guess;

#[test]
fn trims_and_parses() {
    assert_eq!(parse_guess("  42\n"), Ok(42));
    assert_eq!(parse_guess("7"), Ok(7));
}

#[test]
fn rejects_words() {
    assert!(parse_guess("forty").is_err());
}

#[test]
fn rejects_empty_and_negative() {
    assert!(parse_guess("\n").is_err());
    assert!(parse_guess("-3").is_err());
}
