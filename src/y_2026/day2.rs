//! Day 2: Fulminating Farmland.
//!
//! Waypoints repeat in the six-colour cycle `roygbv` and a robot starts at the
//! red waypoint. Its program (the input) is a string of colours; each colour
//! sends the robot forward to the NEXT waypoint of that colour, a distance of
//! 1 to 6 (landing on the colour it already stands on means a full loop: 6).
//! - Part 1: total distance travelled by the program as given.
//! - Part 2: rearrange the colours to maximise the distance. The rule: always
//!   take the instruction that moves the robot furthest from where it is.
//!
//! Approach: number the colours 0..5 around the wheel. `step` is the distance
//! between two positions and `distance` adds it up along a program. Part 1
//! feeds `distance` the program as given. For part 2 it turns out the greedy
//! rule always produces the colours grouped and ordered furthest-first from
//! red, so part 2 just SORTS the program into that order and measures it.

use std::cmp::Reverse;

/// The wheel of waypoints; a colour's position in this string is its number.
const WHEEL: &str = "roygbv";
/// How many waypoints the wheel has before it repeats.
const SIZE: usize = WHEEL.len();

/// Turn the program text into wheel positions: `r` -> 0, `o` -> 1, ... `v` -> 5.
pub fn parse(input: &str) -> Vec<usize> {
    input
        .chars()
        // `find` gives the position of the character in `WHEEL` as an
        // `Option` (`None` if it is not there); `expect` panics on `None`.
        .map(|colour| WHEEL.find(colour).expect("colours are one of roygbv"))
        .collect()
}

/// Steps forward from wheel position `pos` to the next waypoint `target`.
///
/// The wheel repeats every 6 tiles, so the next tile of any colour is always 1
/// to 6 steps away. `(target - pos - 1) mod 6` counts the OTHER tiles passed
/// before reaching it (0..5) and the `+ 1` counts the landing tile itself.
///
/// The wheel, unrolled (it just keeps repeating to the right):
///
/// ```text
/// tile   r   o   y   g   b   v   r   o   y   g   b   v
/// idx    0   1   2   3   4   5   0   1   2   3   4   5
///        ^start (red, pos = 0)
///        red -> violet : o  y  g  b  v           = 5 steps
///        red -> red    : o  y  g  b  v  r        = 6 steps (full loop)
/// ```
///
/// Rust note: `target - pos - 1` can be negative, but these are `usize`
/// (unsigned) numbers, which cannot be negative: the subtraction would panic.
/// (Python's `%` quietly wraps negatives; Rust's `%` does not.) Adding `SIZE`
/// first keeps the value positive without changing the result modulo `SIZE`.
fn step(pos: usize, target: usize) -> usize {
    (target + SIZE - pos - 1) % SIZE + 1
}

/// Total distance travelled by following `program` from the red waypoint.
///
/// Walk the program colour by colour, adding the `step` distance from the
/// current position to the requested colour and then moving there, so the
/// position carries over from one instruction to the next.
fn distance(program: &[usize]) -> usize {
    let mut pos = 0; // start at red
    let mut total = 0;
    for &target in program {
        total += step(pos, target);
        pos = target;
    }
    total
}

/// Distance travelled by the program exactly as given.
pub fn part1(program: &[usize]) -> usize {
    distance(program)
}

/// Distance after rearranging the program to move as far as possible.
pub fn part2(program: &[usize]) -> usize {
    // From red the distances are 6 (r), 5 (v), 4 (b), 3 (g), 2 (y), 1 (o).
    // The greedy rule means: use up every `r` first, then every `v`, then `b`,
    // ... and each time a colour is used up, the next-best colour from the
    // robot's NEW position is again the next one in this same list. So the
    // best program is just the colours sorted by their distance from red,
    // furthest first (`Reverse` flips the order); each colour is then followed
    // by repeats of itself (6 each) and group changes of 5.
    let mut sorted = program.to_vec(); // sorting mutates, so work on a copy
    sorted.sort_by_key(|&colour| Reverse(step(0, colour)));
    distance(&sorted)
}

#[cfg(test)]
mod tests {
    use super::*;

    // (program, expected distance): the examples from the puzzle text.
    const PART1_EXAMPLES: [(&str, usize); 5] = [
        ("obbvb", 16),
        ("roygbv", 11),
        ("vbgyor", 30),
        ("vvvvvv", 35),
        ("rybryb", 16),
    ];
    const PART2_EXAMPLES: [(&str, usize); 4] = [
        ("rybryb", 32),
        ("vrvbvg", 33),
        ("groovyyoyo", 55),
        ("roygbvroygbvroygbv", 103),
    ];

    #[test]
    fn part1_examples() {
        for (program, expected) in PART1_EXAMPLES {
            assert_eq!(part1(&parse(program)), expected, "program {program}");
        }
    }

    #[test]
    fn part2_examples() {
        for (program, expected) in PART2_EXAMPLES {
            assert_eq!(part2(&parse(program)), expected, "program {program}");
        }
    }
}
