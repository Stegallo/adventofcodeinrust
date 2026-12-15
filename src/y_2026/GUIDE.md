# Advent of Code 2026 in Rust — a starter's guide

This crate solves AoC 2026 in Rust. It is a **learning project**: the goal is
to read idiomatic Rust solutions and understand the algorithm behind each
puzzle. It mirrors the approach of the
[Python repo](https://github.com/Stegallo/adventofcode).

## Where to look first

| Read this | Why |
|---|---|
| `src/y_2026/day1.rs` | The model day file: docstring, small functions, comments explaining *why*, inline tests. Start here. |
| `src/y_1900/day0.rs` | The **template** for a new day (a fake year, compiled and tested so it never goes stale). |
| `src/y_2026/mod.rs` | The year's table of contents: which days exist and how each is run. |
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
| `src/y_2026/input_dayN.txt` | **No** (git-ignored) | Your personal puzzle input. AoC asks that inputs are not shared. Download it from the puzzle page and save it here. |
| `src/y_2026/input_dayN_test.txt` | **No** (git-ignored) | The small example from the puzzle text, used by `--test`. Optional: the same example is asserted by the inline tests in `dayN.rs`, which are tracked. |

## Principles

1. **The framework does plumbing, the day file teaches the algorithm.**
   `main.rs` reads the file, runs the parts, and prints answers with timing.
   A `dayN.rs` should contain only what is specific to that puzzle.
2. **Each day exposes three functions:** `pub fn parse(input: &str) -> D`,
   `pub fn part1(data: &D) -> T` and `pub fn part2(data: &D) -> T`. `parse`
   runs **once** (called from the year's `mod.rs`) and turns the raw text into
   typed data; both parts then *borrow* that data, so nothing is parsed twice.
   The parts are pure (data in, answer out), so they are easy to test. `T` is a
   concrete number type (`u64`, `i64`, ...), not a string.
3. **Parsing stays in the day file.** The runner passes the raw text and each
   day's `parse` handles it. Parsing (`lines()`, `split`, `parse`, iterators)
   is a core Rust skill, so it should be visible, not hidden.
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

1. Copy the template `src/y_1900/day0.rs` to `src/y_2026/dayN.rs` (it has the docstring, `parse`, `part1` / `part2` and a test module to fill in; its comments explain borrowing, `iter`, and `expect`).
2. In `src/y_2026/mod.rs`, add `mod dayN;` and a `match` arm in `run`:
   ```rust
   N => {
       let data = dayN::parse(input);
       crate::run_part("sol 1", || dayN::part1(&data));
       crate::run_part("sol 2", || dayN::part2(&data));
   }
   ```

(A new year works the same way: copy the `src/y_1900/` folder to `src/y_YYYY/`, then add
one `mod y_YYYY;` line and one `match` arm in `src/main.rs`.)
3. Save the example as `src/y_2026/input_dayN_test.txt` and your input as `src/y_2026/input_dayN.txt` (both git-ignored).
4. Write the example test, implement, run the quality gates.
5. Add the day to the table in the root `README.md`.

## Rust concepts you will meet (by day)

| Day | Concepts |
|---|---|
| 0 (template) | `Result`/`Option` and `expect` (panic on failure), borrowing a slice `&[T]`, `iter()` vs `into_iter()`, `copied()` |
| 1 | `&str` and `String`, `lines()`, `parse`, `HashMap` and the `entry` API, `Vec`, sorting with a key, iterator chains (`take`, `map`, `rev`, `product`), unit tests |
| 2 | `const` and `&str` constants, `chars()` and `Option` (`find`), unsigned `usize` arithmetic (no negatives, so Python's wrapping `%` needs care), `for &x in slice`, arrays of tuples as test tables, `sort_by_key` + `Reverse` on a copy (`to_vec`) |
| 3 | `struct` holding parsed data, `HashSet` of tuple coordinates and `contains`, `type` aliases, `enumerate()`, nested `for` loops over `&collection`, signed `i32` (and `as` casts from `usize`) so off-map coordinates can go negative, integer division |

*(This table grows as new days introduce new ideas.)*
