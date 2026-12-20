// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch02_ex03::play;

#[test]
fn plays_to_a_win() {
    assert_eq!(play(50, &["25", "75", "50"]), ["Too small!", "Too big!", "You win!"]);
}

#[test]
fn skips_junk() {
    assert_eq!(play(3, &["x", "", "3\n"]), ["You win!"]);
}

#[test]
fn stops_after_win() {
    assert_eq!(play(1, &["1", "2", "3"]), ["You win!"]);
}

#[test]
fn never_wins() {
    assert_eq!(play(10, &["1", "20"]), ["Too small!", "Too big!"]);
}
