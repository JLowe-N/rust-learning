// Written by the tracker: edits here are overwritten. Add your own tests in another file.

use ch03_ex06::fizzbuzz;

#[test]
fn numbers() {
    assert_eq!(fizzbuzz(1), "1");
    assert_eq!(fizzbuzz(7), "7");
}

#[test]
fn fizz_and_buzz() {
    assert_eq!(fizzbuzz(9), "Fizz");
    assert_eq!(fizzbuzz(10), "Buzz");
}

#[test]
fn fizzbuzz_wins() {
    assert_eq!(fizzbuzz(15), "FizzBuzz");
    assert_eq!(fizzbuzz(45), "FizzBuzz");
}
