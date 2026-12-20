// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch06_ex02::Message;

#[test]
fn describes_each() {
    assert_eq!(Message::Quit.describe(), "quit");
    assert_eq!(Message::Move { x: 3, y: -4 }.describe(), "move to 3,-4");
    assert_eq!(Message::Write(String::from("hello")).describe(), "write: hello");
    assert_eq!(Message::ChangeColor(255, 128, 0).describe(), "color #ff8000");
    assert_eq!(Message::ChangeColor(0, 10, 1).describe(), "color #000a01");
}
