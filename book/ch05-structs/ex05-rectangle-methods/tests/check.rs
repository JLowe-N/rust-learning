// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch05_ex05::Rectangle;

#[test]
fn area() {
    assert_eq!(Rectangle { width: 30, height: 50 }.area(), 1500);
}

#[test]
fn can_hold() {
    let big = Rectangle { width: 30, height: 50 };
    let small = Rectangle { width: 10, height: 40 };
    let wide = Rectangle { width: 60, height: 45 };
    assert!(big.can_hold(&small));
    assert!(!big.can_hold(&wide));
    assert!(!big.can_hold(&Rectangle { width: 30, height: 50 }));
}

#[test]
fn square() {
    assert_eq!(Rectangle::square(3), Rectangle { width: 3, height: 3 });
}
