//! Exercise ch05-ex07: self, &self or &mut self
//!
//! The test calls `describe()` and then still uses the playlist, and calls `add` on it.
//! Neither compiles yet: one method takes `self` (consuming the playlist) when it only needs to
//! look, and the other takes `&self` when it needs to change things.
//!
//! Fix the two method signatures. Their bodies don't need to change.
//!
//! Check it with: cargo test -p ch05-ex07

pub struct Playlist {
    pub name: String,
    pub songs: Vec<String>,
}

impl Playlist {
    pub fn describe(self) -> String {
        format!("{} ({} songs)", self.name, self.songs.len())
    }

    pub fn add(&self, song: &str) {
        self.songs.push(song.to_string());
    }
}
