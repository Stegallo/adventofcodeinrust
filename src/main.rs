//! Advent of Code runner.
//!
//! Usage (from anywhere inside the repository):
//!   cargo run --release -- --year 2026 --day 1            # real puzzle input
//!   cargo run --release -- --year 2026 --day 1 --test     # the puzzle's example input
//!
//! This file only does the plumbing -- read the input file, call the day's
//! `part1` / `part2`, print the answers with timing -- so that every `dayN.rs`
//! can focus on the algorithm.

// One module per year; each lives in `src/y_YYYY/` (its entry point is `mod.rs`).
mod y_1900; // template year, see y_1900/day0.rs
mod y_2026;

use std::time::Instant;

/// Read the raw puzzle text for `year`/`day` (the `_test` file when `test` is set).
///
/// The files live in the year's folder (`src/y_2026/input_day1.txt`), found via
/// `CARGO_MANIFEST_DIR` so the program works from any working directory.
///
/// Each day receives the text as a plain `&str` and parses it itself: parsing
/// is a core part of the exercise, so it stays visible in the day's file.
fn read_input(year: u32, day: u32, test: bool) -> String {
    let suffix = if test { "_test" } else { "" };
    let path = format!(
        "{}/src/y_{year}/input_day{day}{suffix}.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|err| panic!("cannot read {path}: {err}"));
    // Drop the trailing newline(s) so `lines()` / `split("\n\n")` behave.
    text.trim_end().to_string()
}

/// Read the value following a `--name` flag, e.g. `--day 3` -> 3.
fn flag_value(args: &[String], name: &str) -> u32 {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("usage: cargo run -- --year YYYY --day N [--test]"))
}

/// Run one part (a closure that captures the parsed data), printing its
/// answer and how long it took. Parsing is therefore not part of the timing.
fn run_part<T: std::fmt::Display>(label: &str, part: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = part();
    println!("{label}: {answer}  (time taken: {:?})", start.elapsed());
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let year = flag_value(&args, "--year");
    let day = flag_value(&args, "--day");
    let test = args.iter().any(|a| a == "--test");

    let input = read_input(year, day, test);
    match year {
        1900 => y_1900::run(day, &input),
        2026 => y_2026::run(day, &input),
        _ => panic!("year {year} is not implemented yet"),
    }
}
