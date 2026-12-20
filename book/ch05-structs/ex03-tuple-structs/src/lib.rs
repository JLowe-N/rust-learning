//! Exercise ch05-ex03: Tuple structs
//!
//! Tuple structs give a tuple its own type, so a `Meters` can't be passed where `Feet`
//! is expected.
//!
//! Write `to_feet`, converting `Meters` to `Feet` (1 m = 3.28084 ft), and `total`, adding
//! two `Meters`. Get at the number inside with `.0`.
//!
//! Check it with: cargo test -p ch05-ex03

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meters(pub f64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Feet(pub f64);

pub fn to_feet(m: Meters) -> Feet {
    todo!()
}

pub fn total(a: Meters, b: Meters) -> Meters {
    todo!()
}
