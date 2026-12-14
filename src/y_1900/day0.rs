//! Day N: <puzzle title>.
//!
//! TEMPLATE: copy this file to `dayN.rs` and replace the demo puzzle below.
//!
//! Demo puzzle (so the template compiles, runs and tests): the input is a list
//! of numbers, one per line.
//! - Part 1: the sum of all the numbers.
//! - Part 2: the largest number.
//!
//! In a real day, this docstring states what each part asks for, followed by a
//! short description of the approach (the algorithm / data structure used).
//!
//! Shape of every day: `parse` runs ONCE and turns the raw text into typed
//! data; `part1` and `part2` then borrow that data and compute an answer.

/// Turn the raw puzzle text into typed data (called once, by `mod.rs`).
///
/// Parsing lives in the day file on purpose: it is part of the exercise.
pub fn parse(input: &str) -> Vec<u64> {
    input
        .lines()
        // `expect` unwraps the `Result` that `parse` returns. If a line is not
        // a number it PANICS: the program stops at once and prints this
        // message. That is what we want in AoC: the input is trusted, so a bad
        // line means a bug or the wrong file, and failing loudly is the most
        // useful outcome. (Production code would return the error instead.)
        .map(|line| line.parse().expect("every line should be a number"))
        .collect()
}

// Both parts take `&[u64]`: a *borrowed slice*, i.e. a read-only view of the
// numbers. Borrowing (rather than taking the `Vec` itself) means the data is
// not consumed, so the same parsed data can be given to part 1 AND part 2.

/// TODO: describe part 1. Takes the parsed data, returns a typed answer.
pub fn part1(data: &[u64]) -> u64 {
    // `iter()` walks the slice BORROWING each item (as a `&u64`), leaving the
    // data intact. (`into_iter()` on a `Vec` would instead move the items out
    // and consume it.) `sum` knows how to add up borrowed numbers.
    data.iter().sum()
}

/// TODO: describe part 2. Only solve it after part 1 is accepted.
pub fn part2(data: &[u64]) -> u64 {
    // `max` returns an `Option` (an empty list has no maximum): `Some(&n)` or
    // `None`. Because `iter()` borrows, the number is a `&u64`; `copied()`
    // turns it into a plain `u64`. `expect` panics if the list was empty.
    data.iter().max().copied().expect("input is empty")
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text here. Write the part 1 test
    // FIRST, watch it fail, then implement.
    const EXAMPLE: &str = "1\n2\n3";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 6);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 3);
    }
}
