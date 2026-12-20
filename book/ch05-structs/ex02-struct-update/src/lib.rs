//! Exercise ch05-ex02: Struct update syntax
//!
//! `Settings` has four fields. Write `dark_mode(base)`, which returns a copy of `base` with
//! `theme` set to `"dark"` and everything else unchanged, using the
//! `..base` struct update syntax.
//!
//! Check it with: cargo test -p ch05-ex02

#[derive(Debug, PartialEq)]
pub struct Settings {
    pub theme: String,
    pub font_size: u8,
    pub show_line_numbers: bool,
    pub tab_width: u8,
}

pub fn dark_mode(base: Settings) -> Settings {
    todo!()
}
