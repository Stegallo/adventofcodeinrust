# Advent of Code 2026 in Rust — a starter's guide

This crate solves AoC 2026 in Rust. It is a **learning project**: the goal is
to read idiomatic Rust solutions and understand the algorithm behind each
puzzle. It mirrors the approach of the
[Python repo](https://github.com/Stegallo/adventofcode).

## Where to look first

| Read this | Why |
|---|---|
| `y_2026/day1.rs` | The model day file: docstring, small functions, comments explaining *why*, inline tests. Start here. |
| `y_2026/mod.rs` | The year's table of contents: which days exist and how each is run. |
| `src/main.rs` | The plumbing (input reading, argument parsing, timing, year dispatch). Skim it once, then ignore it. |
| `Cargo.toml` | Intentionally tiny: no dependencies. |

## How to run

All commands are run from the **repository root**, where one runner crate
(`aoc`) handles every year, like the Python repo's `--year` / `--day` options.
Input files are found relative to the crate, so the working directory does not
matter.

```sh
cargo run --release -- --year 2026 --day 1          # your real puzzle input
cargo run --release -- --year 2026 --day 1 --test   # the example from the puzzle text
cargo test                              # check the examples with assertions
cargo test day1                         # only one day's tests
```

Use `--release`: unoptimised debug builds can be 10–100x slower, which matters
for the heavier puzzles.

Quality gates to run before committing:

```sh
cargo fmt                                    # formatting
cargo clippy --all-targets -- -D warnings    # lints, warnings are errors
cargo test
```

## Input files

| File | Tracked in git? | Content |
|---|---|---|
| `y_2026/input_dayN.txt` | **No** (git-ignored) | Your personal puzzle input. AoC asks that inputs are not shared. Download it from the puzzle page and save it here. |
| `y_2026/input_dayN_test.txt` | **No** (git-ignored) | The small example from the puzzle text, used by `--test`. Optional: the same example is asserted by the inline tests in `dayN.rs`, which are tracked. |

## Principles

1. **The framework does plumbing, the day file teaches the algorithm.**
   `main.rs` reads the file, runs the parts, and prints answers with timing.
   A `dayN.rs` should contain only what is specific to that puzzle.
2. **Each day exposes two functions:** `pub fn part1(input: &str) -> T` and
   `pub fn part2(input: &str) -> T`. They are pure (text in, answer out), so
   they are easy to test and to reason about. `T` is a concrete number type
   (`u64`, `i64`, …), not a string.
3. **Parsing stays in the day file.** The runner passes the raw text and each
   day parses it. Parsing (`lines()`, `split`, `parse`, iterators) is a core
   Rust skill, so it should be visible, not hidden.
4. **Examples are inline tests.** The example from the puzzle lives in a
   `#[cfg(test)]` module next to the code and is asserted with `assert_eq!`.
   Write the part 1 example test *first*, then make it pass.
5. **Comment the *why*, not the *what*.** Explain the idea of the algorithm and
   any Rust feature that may be new (e.g. what `entry().or_insert()` does).
   A docstring at the top of each file states the puzzle and the approach.
6. **Std-only until a puzzle needs more.** No dependencies at the start, so you
   learn the standard library first.
7. **No framework until there is a need.** Shared helpers (a `Day` trait, a
   common crate, argument parsing with `clap`, automatic input download) will
   be introduced only when the duplication hurts, so each step has a
   motivation.
8. **Part 1 first.** Solve part 1, submit it, and only then read part 2.

## Adding a new day

1. Create `y_2026/dayN.rs` with `part1` / `part2` (copy `day1.rs` as a template).
2. In `y_2026/mod.rs`, add `mod dayN;` and a `match` arm in `run`:
   ```rust
   N => {
       crate::run_part("sol 1", dayN::part1, input);
       crate::run_part("sol 2", dayN::part2, input);
   }
   ```

(A new year works the same way: a new `y_YYYY/` folder with a `mod.rs`, plus
one `#[path]` module line and one `match` arm in `src/main.rs`.)
3. Save the example as `y_2026/input_dayN_test.txt` and your input as `y_2026/input_dayN.txt` (both git-ignored).
4. Write the example test, implement, run the quality gates.
5. Add the day to the table in the root `README.md`.

## Rust concepts you will meet (by day)

| Day | Concepts |
|---|---|
| 1 | `&str` and `String`, `lines()`, `parse`, `HashMap` and the `entry` API, `Vec`, sorting with a key, iterator chains (`take`, `map`, `rev`, `product`), unit tests |

*(This table grows as new days introduce new ideas.)*
