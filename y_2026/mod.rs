//! Advent of Code 2026 solutions: one `dayN.rs` per puzzle.
//!
//! To add a day: create `dayN.rs` exposing `part1` / `part2`, then declare it
//! below and add a `match` arm in `run`.

mod day1;

/// Run both parts of `day` on `input`, printing answers and timings.
pub fn run(day: u32, input: &str) {
    match day {
        1 => {
            crate::run_part("sol 1", day1::part1, input);
            crate::run_part("sol 2", day1::part2, input);
        }
        _ => panic!("2026 day {day} is not implemented yet"),
    }
}
