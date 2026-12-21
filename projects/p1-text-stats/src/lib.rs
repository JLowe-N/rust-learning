//! The counting half of p1-text-stats. See SPEC.md.

/// Counts for a piece of text.
#[derive(Debug, PartialEq, Eq)]
pub struct Stats {
    pub lines: usize,
    pub words: usize,
    pub chars: usize,
}

pub fn stats(text: &str) -> Stats {
    todo!()
}

pub fn top_words(text: &str, n: usize) -> Vec<(String, usize)> {
    todo!()
}
