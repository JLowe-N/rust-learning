// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch05_ex07::Playlist;

#[test]
fn describe_then_add() {
    let mut p = Playlist { name: String::from("Focus"), songs: Vec::new() };
    assert_eq!(p.describe(), "Focus (0 songs)");
    p.add("Track one");
    p.add("Track two");
    assert_eq!(p.describe(), "Focus (2 songs)");
    assert_eq!(p.songs.len(), 2);
}
