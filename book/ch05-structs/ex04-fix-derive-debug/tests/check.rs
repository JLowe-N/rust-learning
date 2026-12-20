// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch05_ex04::Point;

#[test]
fn debug_prints() {
    assert_eq!(format!("{:?}", Point { x: 1, y: -2 }), "Point { x: 1, y: -2 }");
}

#[test]
fn compares() {
    assert_eq!(Point { x: 3, y: 4 }, Point { x: 3, y: 4 });
    assert_ne!(Point { x: 3, y: 4 }, Point { x: 4, y: 3 });
}
