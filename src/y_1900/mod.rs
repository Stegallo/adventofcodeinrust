//! TEMPLATE year: not a real puzzle year (AoC started in 2015).
//!
//! Copy this folder as `y_YYYY/` to start a new year, and `day0.rs` as
//! `dayN.rs` to start a new day. It is compiled and tested like any other
//! year, so the template can never go out of date.

mod day0;

/// Run both parts of `day` on `input`, printing answers and timings.
pub fn run(day: u32, input: &str) {
    match day {
        0 => {
            let data = day0::parse(input); // parse ONCE...
            crate::run_part("sol 1", || day0::part1(&data)); // ...share the data
            crate::run_part("sol 2", || day0::part2(&data));
        }
        _ => panic!("1900 day {day} is not implemented yet"),
    }
}
