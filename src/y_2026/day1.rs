//! Day 1: Dusty Shed.
//!
//! The input is a list of container ID numbers, one per line.
//! - Part 1: multiply together the three IDs that appear most often.
//! - Part 2: multiply together the three IDs that appear least often.
//!
//! Approach: count how many times each ID occurs (a `HashMap`), rank the IDs by
//! that count, then take the product of the first / last three.
//!
//! `parse` does the counting and ranking once; both parts reuse its result.

use std::cmp::Reverse;
use std::collections::HashMap;

/// Parse the input and return `(id, count)` pairs, most frequent first.
pub fn parse(input: &str) -> Vec<(u64, usize)> {
    // `HashMap<id, count>`: `entry(id).or_insert(0)` hands back a mutable
    // reference to the id's counter (creating it at 0 the first time), and
    // `*... += 1` increments through that reference.
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines() {
        let id: u64 = line.parse().expect("every line should be a number");
        *counts.entry(id).or_insert(0) += 1;
    }

    // A HashMap has no order, so move the pairs into a Vec to sort them.
    // Sort key: higher count first (`Reverse` flips the order); the id breaks
    // ties so the result never depends on the HashMap's random iteration
    // order. (The puzzle inputs have no ties at the cut-off anyway.)
    let mut ranked: Vec<(u64, usize)> = counts.into_iter().collect();
    ranked.sort_by_key(|&(id, count)| (Reverse(count), id));
    ranked
}

/// Product of the three most frequent IDs.
pub fn part1(ranked: &[(u64, usize)]) -> u64 {
    ranked.iter().take(3).map(|&(id, _count)| id).product()
}

/// Product of the three least frequent IDs.
pub fn part2(ranked: &[(u64, usize)]) -> u64 {
    ranked
        .iter()
        .rev() // the ranking is most-frequent-first, so walk it backwards
        .take(3)
        .map(|&(id, _count)| id)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    // The example from the puzzle text.
    const EXAMPLE: &str =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 186276); // 76 * 57 * 43
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 193050); // 45 * 78 * 55
    }
}
