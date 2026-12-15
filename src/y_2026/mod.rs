//! Advent of Code 2026 solutions: one `dayN.rs` per puzzle.
//!
//! To add a day: create `dayN.rs` exposing `part1` / `part2`, then declare it
//! below and add a `match` arm in `run`.

mod day1;
mod day2;
mod day3;

/// Run both parts of `day` on `input`, printing answers and timings.
pub fn run(day: u32, input: &str) {
    match day {
        1 => {
            let data = day1::parse(input); // parse ONCE...
            crate::run_part("sol 1", || day1::part1(&data)); // ...share the data
            crate::run_part("sol 2", || day1::part2(&data));
        }
        2 => {
            let data = day2::parse(input);
            crate::run_part("sol 1", || day2::part1(&data));
            crate::run_part("sol 2", || day2::part2(&data));
        }
        3 => {
            let data = day3::parse(input);
            crate::run_part("sol 1", || day3::part1(&data));
            crate::run_part("sol 2", || day3::part2(&data));
        }
        _ => panic!("2026 day {day} is not implemented yet"),
    }
}
