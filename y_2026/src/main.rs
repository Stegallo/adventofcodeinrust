//! Advent of Code 2026 runner.
//!
//! Usage (from the repository root; any directory inside the repo works):
//!   cargo run --release -- --day 1            # real puzzle input
//!   cargo run --release -- --day 1 --test     # the puzzle's example input
//!
//! This file only does the plumbing -- read the input file, call the day's
//! `part1` / `part2`, print the answers with timing -- so that every `dayN.rs`
//! can focus on the algorithm.

mod day1;

use std::time::Instant;

/// Read the raw puzzle text for `day` (the `_test` file when `test` is set).
///
/// The files live in this crate's folder (`y_2026/`), found via
/// `CARGO_MANIFEST_DIR` so the program works from any working directory.
///
/// Each day receives the text as a plain `&str` and parses it itself: parsing
/// is a core part of the exercise, so it stays visible in the day's file.
fn read_input(day: u32, test: bool) -> String {
    let suffix = if test { "_test" } else { "" };
    let path = format!("{}/input_day{day}{suffix}.txt", env!("CARGO_MANIFEST_DIR"));
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|err| panic!("cannot read {path}: {err}"));
    // Drop the trailing newline(s) so `lines()` / `split("\n\n")` behave.
    text.trim_end().to_string()
}

/// Parse `--day N` and the optional `--test` flag from the command line.
fn parse_args() -> (u32, bool) {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let test = args.iter().any(|a| a == "--test");
    let day = args
        .iter()
        .position(|a| a == "--day")
        .and_then(|i| args.get(i + 1))
        .and_then(|n| n.parse().ok())
        .expect("usage: cargo run -- --day N [--test]");
    (day, test)
}

/// Run one part, printing its answer and how long it took.
fn run<T: std::fmt::Display>(label: &str, part: impl Fn(&str) -> T, input: &str) {
    let start = Instant::now();
    let answer = part(input);
    println!("{label}: {answer}  (time taken: {:?})", start.elapsed());
}

fn main() {
    let (day, test) = parse_args();
    let input = read_input(day, test);
    match day {
        1 => {
            run("sol 1", day1::part1, &input);
            run("sol 2", day1::part2, &input);
        }
        _ => panic!("day {day} is not implemented yet"),
    }
}
