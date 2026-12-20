# Learning Rust

My exercises for working through [The Rust Programming Language](https://doc.rust-lang.org/book/)
("the book"), plus Rustlings and some bigger projects. Progress shows up at **http://rust.local** on
the home network: the Pi pulls this repo, runs the tests and marks off whatever passes.

## Set up the laptop (once)

1. **Install Rust** with rustup, from <https://rustup.rs>:
   - macOS / Linux: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
   - Windows: download `rustup-init.exe` from rustup.rs (it will offer to install the Visual Studio C++ build tools; say yes).

   Then check it: `rustc --version` should print 1.85 or newer (this repo uses the 2024 edition).
2. **Editor:** VS Code with the **rust-analyzer** extension. Open this folder (the repo root); the
   included `.vscode/settings.json` makes rust-analyzer see both the book exercises and Rustlings,
   and shows clippy's suggestions as you type.
3. **Rustlings:** `cargo install rustlings` (only needed for the `rustlings/` folder).
4. **Clone:** `git clone git@github.com:<you>/rust-learning.git`

## The daily loop

1. Read a section of the book, then tick it off on http://rust.local.
2. Open the next exercise, e.g. `book/ch04-ownership/ex01-fix-the-move/src/lib.rs` (or `src/main.rs`).
   The comment at the top says what to do.
3. Check it:
   ```sh
   cargo test -p ch04-ex01
   ```
   Programs (chapters 1 and 2) can also be run: `cargo run -p ch01-ex01`.
4. When it passes, commit and push:
   ```sh
   git add -A && git commit -m "ch04-ex01" && git push
   ```
   Within 15 minutes the Pi pulls, re-runs the tests and marks it done.

**Test one exercise at a time** (`-p <id>`). A plain `cargo test` at the root builds every exercise,
and the first one that doesn't compile yet stops the whole run, which, until you've done them all,
is always one of them.

Useful extras:
- `cargo clippy -p ch04-ex01`: lints that point out more idiomatic ways to write things. Once an
  exercise passes, clippy often has a suggestion worth reading.
- `rustc --explain E0382`: the long explanation of any error code.
- `cargo fmt`: formats your code the standard way.

## What's in here

| Folder | What |
|---|---|
| `book/chNN-*/exNN-*/` | One small crate per exercise. **fix** exercises start out broken (read the compiler error); **write** exercises start with `todo!()`. |
| `book/chNN-*/exercises.toml` | The exercise list for that chapter (the tracker reads it). |
| `book/book.toml` | The book's chapters and sections (the tracker's reading checklist). |
| `rustlings/` | The official [Rustlings](https://rustlings.rust-lang.org) drills. `cd rustlings && rustlings` starts them; progress is saved in `rustlings/.rustlings-state.txt`, so commit that file too. |
| `projects/` | Bigger capstone builds, added after the chapters they need. |
| `notes/` | Your own notes, one markdown file per chapter if you like. |

**Generated files:** each exercise's `tests/check.rs`, the `exercises.toml` and `book.toml` files and the
root `Cargo.toml` are written by the tracker. New chapters are added a few at a time; the tracker
never touches your `src/` files once an exercise exists. Put any tests of your own in another file
under `tests/`.

## Order of work

Read each chapter, do its exercises here, then the matching Rustlings topics. Rustlings goes in
its own fixed order, which gets a little ahead of the book in places (vectors come early), so if
an exercise uses something you haven't read yet, read that section first. This table shows which chapter
each topic needs:

| Book | Rustlings |
|---|---|
| 3 | `00_intro`–`04_primitive_types` |
| 4 | `06_move_semantics` |
| 5 | `07_structs` |
| 6 | `08_enums`, `12_options` |
| 7 | `10_modules` |
| 8 | `05_vecs`, `09_strings`, `11_hashmaps` |
| 9 | `13_error_handling` |
| 10 | `14_generics`, `15_traits`, `16_lifetimes` |
| 11 | `17_tests` |
| 13 | `18_iterators` |
| 15 | `19_smart_pointers` |
| 16 | `20_threads` |
| 20 | `21_macros` |
| any time | `22_clippy`, `23_conversions` |
