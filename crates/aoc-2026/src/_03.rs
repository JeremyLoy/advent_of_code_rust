use anyhow::{Result, ensure};
use aoc_common::day::Day;
use itertools::Itertools;

pub struct Solution;

#[derive(Default)]
pub struct Grid {
    cells: Vec<bool>,
    width: usize,
    height: usize,
}

impl Grid {
    fn is_tree(&self, x: usize, y: usize) -> bool {
        self.cells[y * self.width + x]
    }
}

impl Day for Solution {
    type Parsed = Grid;

    fn parse(input: &str) -> Result<Self::Parsed> {
        let mut grid = Grid::default();
        for line in input.trim().lines() {
            let line = line.trim();
            if grid.width == 0 {
                grid.width = line.len(); // first line fixes the width
            }
            ensure!(line.len() == grid.width, "ragged line: {line:?}");
            grid.cells.extend(line.bytes().map(|b| b == b'#'));
            grid.height += 1;
        }
        Ok(grid)
    }

    fn part1(grid: &Self::Parsed) -> Result<String> {
        let mut count = 0;
        for (x, y) in grid
            .cells
            .chunks_exact(grid.width)
            .enumerate()
            .flat_map(|(y, row)| row.iter().positions(|&b| b).map(move |x| (x, y)))
        {
            let max_distance = (grid.width - x - 1).min(grid.height - y - 1);
            for cur_distance in 1..=max_distance {
                if grid.is_tree(x, y + cur_distance)
                    && grid.is_tree(x + cur_distance, y)
                    && grid.is_tree(x + cur_distance, y + cur_distance)
                {
                    count += 1;
                }
            }
        }
        Ok(count.to_string())
    }

    // Part 2 unlocks once part 1 is accepted. Until you add a `part2` here, the trait's
    // default returns an error, so the `test_2*` tests below fail.
}

#[cfg(test)]
mod tests {
    use aoc_common::input;

    use super::*;

    // Read at run time, so the sample tests still compile and run without the real input.
    fn real_input() -> String {
        input::load(2026, 3).unwrap()
    }

    /// `(grid, expected answer)` pairs for part 1.
    const SAMPLES_1: &[(&str, &str)] = &[
        (
            "\
#...#
.....
.....
.....
#...#
",
            "1",
        ),
        (
            "\
.#..#
.....
.....
.#..#
.....
",
            "1",
        ),
        (
            "\
.....
.....
.##..
.##..
.....
",
            "1",
        ),
        (
            "\
#.###
.##.#
##.##
.#.#.
.##.#
",
            "1",
        ),
        (
            "\
#..#
.##.
.##.
#..#
",
            "2",
        ),
        (
            "\
#...#
.....
..#.#
.....
#.#.#
",
            "2",
        ),
        (
            "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
",
            "2",
        ),
        (
            "\
.##..
.##.#
.....
#.##.
..##.
",
            "2",
        ),
        (
            "\
#.#.#
.....
#.#.#
.....
#.#.#
",
            "5",
        ),
        (
            "\
#####
#####
#####
#####
#####
",
            "30",
        ),
    ];

    /// `(grid, expected answer)` pairs for part 2.
    const SAMPLES_2: &[(&str, &str)] = &[
        (
            "\
#...#
.....
.....
.....
#...#
",
            "1",
        ),
        (
            "\
.#...
....#
.....
#....
...#.
",
            "1",
        ),
        (
            "\
..#..
.....
#...#
.....
..#..
",
            "1",
        ),
        (
            "\
....#..
.......
#......
.......
......#
.......
..#....",
            "1",
        ),
        (
            "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
",
            "6",
        ),
        (
            "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
            "6",
        ),
        (
            "\
#.###
.##.#
##.##
.#.#.
.##.#
",
            "5",
        ),
        (
            "\
#####
#####
#####
#####
#####
",
            "196",
        ),
    ];

    #[test]
    fn test_1_sample() {
        for (input, expected) in SAMPLES_1 {
            let parsed = Solution::parse(input).unwrap();

            assert_eq!(
                Solution::part1(&parsed).unwrap(),
                *expected,
                "input:\n{input}"
            );
        }
    }

    #[test]
    fn test_1() {
        let parsed = Solution::parse(&real_input()).unwrap();

        assert_eq!(Solution::part1(&parsed).unwrap(), "347");
    }

    #[test]
    fn test_2_sample() {
        for (input, expected) in SAMPLES_2 {
            let parsed = Solution::parse(input).unwrap();

            assert_eq!(
                Solution::part2(&parsed).unwrap(),
                *expected,
                "input:\n{input}"
            );
        }
    }

    #[test]
    fn test_2() {
        let parsed = Solution::parse(&real_input()).unwrap();

        assert_eq!(Solution::part2(&parsed).unwrap(), "TODO");
    }
}
