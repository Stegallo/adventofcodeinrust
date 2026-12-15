//! Day 3: Foggy Forest.
//!
//! The map is a grid of trees (`#`) and ground (`.`). Count the squares whose
//! four corners are all trees.
//! - Part 1: only grid-aligned (axis-aligned) squares.
//! - Part 2: squares at any rotation.
//!
//! Approach: keep the tree coordinates in a `HashSet`, so "is there a tree at
//! (x, y)?" is a quick lookup.
//! - Part 1: for each tree taken as the top-left corner, and each side length,
//!   check that the other three corners are trees.
//! - Part 2: treat every ordered pair of trees as one edge of a square and
//!   rotate that edge 90 degrees to find the other two corners. Each square is
//!   found once per directed edge (4 times), so divide the total by 4.

use std::collections::HashSet;

/// A tree position `(x, y)`: `x` counts columns, `y` counts rows (from the top).
///
/// Signed numbers (`i32`) on purpose: part 2 rotates edges, which can produce
/// negative coordinates (off the map). Those are simply "no tree there"; with
/// unsigned numbers the subtraction would panic instead.
type Pos = (i32, i32);

/// The parsed map.
pub struct Forest {
    /// The longer of the map's width and height: no square can be bigger.
    side: i32,
    trees: HashSet<Pos>,
}

/// Read the grid and remember where the trees are.
pub fn parse(input: &str) -> Forest {
    let mut trees = HashSet::new();
    let mut rows = 0;
    let mut columns = 0;
    // `enumerate()` pairs every item with its index: (0, first), (1, second)...
    for (y, line) in input.lines().enumerate() {
        rows = rows.max(y + 1);
        columns = columns.max(line.chars().count());
        for (x, ch) in line.chars().enumerate() {
            if ch == '#' {
                // `as i32` converts the `usize` index into the signed type.
                trees.insert((x as i32, y as i32));
            }
        }
        // println!()
    }
    Forest {
        side: rows.max(columns) as i32,
        trees,
    }
}

/// Count axis-aligned squares with trees at all four corners.
///
/// Each square is counted exactly once, from its top-left corner: for that
/// corner try every side length `k` and check the other three corners.
pub fn part1(forest: &Forest) -> usize {
    let mut count = 0;
    for &(x, y) in &forest.trees {
        for k in 1..forest.side {
            let top_right = (x + k, y);
            let bottom_left = (x, y + k);
            let bottom_right = (x + k, y + k);
            if forest.trees.contains(&top_right)
                && forest.trees.contains(&bottom_left)
                && forest.trees.contains(&bottom_right)
            {
                count += 1;
            }
        }
    }
    count
}

/// Count squares at any rotation with trees at all four corners.
///
/// Treat each ordered pair `(a, b)` as one directed edge of a square. Turning
/// the edge vector `d = b - a` by 90 degrees gives `rot = (-dy, dx)`, so the
/// other two corners are `a + rot` and `b + rot`:
///
/// ```text
///     a ------> b        d   = b - a       (the edge we iterate over)
///     |         |        rot = (-dy, dx)   (d turned 90 degrees)
///     v         v        then test a+rot and b+rot are trees too
///   a+rot ---- b+rot
/// ```
///
/// Every square has four directed edges that each reconstruct it this way, so
/// the running total is divided by 4.
pub fn part2(forest: &Forest) -> usize {
    let mut count = 0;
    for &(ax, ay) in &forest.trees {
        for &(bx, by) in &forest.trees {
            if (ax, ay) == (bx, by) {
                continue; // an edge needs two different trees
            }
            let (dx, dy) = (bx - ax, by - ay);
            let (rot_x, rot_y) = (-dy, dx);
            if forest.trees.contains(&(bx + rot_x, by + rot_y))
                && forest.trees.contains(&(ax + rot_x, ay + rot_y))
            {
                count += 1;
            }
        }
    }
    count / 4
}

#[cfg(test)]
mod tests {
    use super::*;

    // (map, expected squares): the examples from the puzzle text.
    // axis-aligned squares only
    const PART1_EXAMPLES: [(&str, usize); 10] = [
        ("#...#\n.....\n.....\n.....\n#...#", 1),
        (".#..#\n.....\n.....\n.#..#\n.....", 1),
        (".....\n.....\n.##..\n.##..\n.....", 1),
        ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1),
        ("#..#\n.##.\n.##.\n#..#", 2),
        ("#...#\n.....\n..#.#\n.....\n#.#.#", 2),
        (
            "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
            2,
        ),
        (".##..\n.##.#\n.....\n#.##.\n..##.", 2),
        ("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5),
        ("#####\n#####\n#####\n#####\n#####", 30),
    ];
    // squares at any rotation
    const PART2_EXAMPLES: [(&str, usize); 8] = [
        ("#...#\n.....\n.....\n.....\n#...#", 1),
        (".#...\n....#\n.....\n#....\n...#.", 1),
        ("..#..\n.....\n#...#\n.....\n..#..", 1),
        (
            "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
            1,
        ),
        (
            "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
            6,
        ),
        (
            "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
            6,
        ),
        ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5),
        (
            "#######\n#######\n#######\n#######\n#######\n#######\n#######",
            196,
        ),
    ];

    #[test]
    fn part1_examples() {
        for (map, expected) in PART1_EXAMPLES {
            assert_eq!(part1(&parse(map)), expected, "map\n{map}");
        }
    }

    #[test]
    fn part2_examples() {
        for (map, expected) in PART2_EXAMPLES {
            assert_eq!(part2(&parse(map)), expected, "map\n{map}");
        }
    }
}
