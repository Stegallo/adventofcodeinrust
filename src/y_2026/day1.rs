//! Day 1: Dusty Shed.
//!
//! The input is a list of container ID numbers, one per line.
//! - Part 1: multiply together the three IDs that appear most often.
//! - Part 2: multiply together the three IDs that appear least often.
//!
//! Approach: count how many times each ID occurs (a `HashMap`), then sort the
//! IDs by that count -- most frequent first for part 1, least frequent first
//! for part 2 -- and take the product of the first three.
//!
//! `parse` does the counting once and returns the counts UNSORTED; each part
//! sorts them the way it needs.

use std::cmp::Reverse;
use std::collections::HashMap;

/// One container ID together with how many times it appears in the input.
/// (A named struct, so `.id` and `.count` say what each field means.)
/// `Clone` lets us copy a list of these: the parts need their own copy to sort.
#[derive(Clone)]
pub struct IdCount {
    id: u64,
    count: usize,
}

/// Count how often each ID occurs in the input (the order of the result is
/// unspecified).
pub fn parse(input: &str) -> Vec<IdCount> {
    // `HashMap<id, count>`: `entry(id).or_insert(0)` hands back a mutable
    // reference to the id's counter (creating it at 0 the first time), and
    // `*... += 1` increments through that reference.
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines() {
        // `expect` panics (stops the program with this message) if a line is
        // not a number: fine here, since the input is trusted.
        let id: u64 = line.parse().expect("every line should be a number");
        *counts.entry(id).or_insert(0) += 1;
    }

    // Move the entries into a Vec of `IdCount`; a HashMap cannot be sorted.
    counts
        .into_iter()
        .map(|(id, count)| IdCount { id, count })
        .collect()
}

/// Product of the three most frequent IDs.
pub fn part1(counts: &[IdCount]) -> u64 {
    // Sorting changes the list, but we only borrowed it, so sort a copy.
    let mut sorted = counts.to_vec();
    // Sort key: higher count first (`Reverse` flips the order). The id breaks
    // ties so the result never depends on the HashMap's random iteration
    // order. (The puzzle inputs have no ties at the cut-off anyway.)
    sorted.sort_by_key(|entry| (Reverse(entry.count), entry.id));
    sorted.iter().take(3).map(|entry| entry.id).product()
}

/// Product of the three least frequent IDs.
pub fn part2(counts: &[IdCount]) -> u64 {
    let mut sorted = counts.to_vec();
    // Same idea, but lower count first (the natural, ascending order).
    sorted.sort_by_key(|entry| (entry.count, entry.id));
    sorted.iter().take(3).map(|entry| entry.id).product()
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
