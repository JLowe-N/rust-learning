//! Exercise ch06-ex04: Matches are exhaustive
//!
//! Someone added `Direction::West` and this no longer compiles. Read the error. It names
//! the case `match` doesn't handle.
//!
//! Fix `turn_right` by adding the missing arm (not a `_` catch-all), so that a new
//! variant added in future also fails to compile.
//!
//! Check it with: cargo test -p ch06-ex04

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

pub fn turn_right(d: Direction) -> Direction {
    match d {
        Direction::North => Direction::East,
        Direction::East => Direction::South,
        Direction::South => Direction::West,
    }
}
