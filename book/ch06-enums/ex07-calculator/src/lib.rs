//! Exercise ch06-ex07: A tiny calculator
//!
//! `apply(op, a, b)` does one calculation on `i64`s and returns `None` instead of
//! crashing when the answer can't be computed: dividing by zero, or a result too big
//! for an `i64`.
//!
//! `i64` has `checked_add`, `checked_sub`, `checked_mul` and `checked_div`, each
//! returning `Option<i64>`. One `match` on `op` is all you need.
//!
//! Then `run(start, steps)` applies each `(Op, i64)` step to a running total and returns
//! `None` as soon as any step fails. Use `match` (or `let ... else`) to stop early, since
//! `?` comes in chapter 9.
//!
//! Check it with: cargo test -p ch06-ex07

#[derive(Debug, Clone, Copy)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

pub fn apply(op: Op, a: i64, b: i64) -> Option<i64> {
    todo!()
}

pub fn run(start: i64, steps: &[(Op, i64)]) -> Option<i64> {
    todo!()
}
