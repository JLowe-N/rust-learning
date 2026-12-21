# p1: Text-stats CLI

Build `p1-text-stats`, a command that reports on a piece of text:

```
$ cargo run -p p1-text-stats -- notes.txt
3 lines, 12 words, 58 characters
Top words:
4 the
2 crab
1 ferris
```

Best started after chapter 9 (error handling). It uses ownership (ch 4), structs (ch 5),
`String` and `HashMap` (ch 8) and `Result` with `?` (ch 9).

## The library (`src/lib.rs`)

The counting lives in a library, so it can be tested without running the program.

- `stats(text: &str) -> Stats` counts:
  - `lines`: what `text.lines()` gives (so a final newline doesn't add an empty line),
  - `words`: runs of non-whitespace, like `split_whitespace`,
  - `chars`: Unicode characters (`chars()`), not bytes.
- `top_words(text: &str, n: usize) -> Vec<(String, usize)>` returns the `n` most common words
  with their counts:
  - a word is a whitespace-separated piece with punctuation trimmed from both ends
    (keep anything inside, so `don't` stays `don't`); pieces that are all punctuation are skipped,
  - words are compared in lowercase, and returned in lowercase,
  - most common first; ties in alphabetical order,
  - fewer than `n` results if there aren't `n` different words.

`Stats` is given in the starting code; keep its fields as they are.

## The program (`src/main.rs`)

```
p1-text-stats [--top N] [FILE]
```

- Reads `FILE`, or stdin when no file is given.
- Prints `L lines, W words, C characters` (always plural, `1 lines` is fine), then, if `N` is
  more than 0, `Top words:` and one `COUNT WORD` line for each of the top `N` words. `N` is 5
  unless `--top` says otherwise.
- Problems go to **stderr** with a non-zero exit code, never a panic:
  - a file that can't be read: `p1-text-stats: can't read FILE: <the error>`, exit code 1,
  - anything wrong with the arguments (an unknown flag, `--top` without a number, two files):
    a one-line usage message, exit code 2.

Use only the standard library; parsing the arguments by hand is part of the exercise
(`std::env::args`). Clap comes in p2.

## Done when

`cargo test -p p1-text-stats` passes. The tests are in `tests/check.rs`; add your own in another
file under `tests/` or in a `#[cfg(test)]` module.

## If you want more

- `--lines`, `--words` and `--chars` to print only one number.
- Several files, with a total line at the end.
- Read stdin in chunks instead of all at once, and measure the difference on a large file.
