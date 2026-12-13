use std::collections::{HashSet, VecDeque};
use std::str::FromStr;

use anyhow::{Context, Result, bail, ensure};
use aoc_common::day::Day;
use aoc_common::geometry::Direction;
use itertools::Itertools;

pub struct Solution;

/// One cell of a region's grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    /// `@`: a BFS starting point.
    Robot,
    /// `S`: the BFS goal.
    Shelter,
    /// `.`: walkable.
    Path,
    /// `#`: a blockage.
    Crystal,
}

/// One region's grid, stored flat in row-major order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Region {
    pub width: usize,
    pub tiles: Vec<Tile>,
}

impl Region {
    fn robots(&self) -> impl Iterator<Item = usize> + '_ {
        self.tiles.iter().positions(|&t| t == Tile::Robot)
    }

    fn harvest(&self) -> Result<usize> {
        self.robots().map(|robot| self.bfs(robot)).sum()
    }

    fn neighbors(&self, point: usize) -> [usize; 4] {
        [point - self.width, point + self.width, point - 1, point + 1]
    }

    fn checked_up(&self, point: usize, direction: Direction) -> usize {
        if point == 0 {
            return 0;
        }
        let next = match direction {
            Direction::Up => point - self.width,
            Direction::Down => point + self.width,
            Direction::Left => point - 1,
            Direction::Right => point + 1,
        };
        if self.tiles[next] == Tile::Crystal {
            point
        } else {
            next
        }
    }

    fn bfs(&self, robot: usize) -> Result<usize> {
        let mut frontier = VecDeque::new();
        let mut seen = vec![false; self.tiles.len()];
        seen[robot] = true;
        frontier.push_back((robot, 0));
        while let Some((i, distance)) = frontier.pop_front() {
            for neighbor in self.neighbors(i) {
                if seen[neighbor] {
                    continue;
                }
                match self.tiles[neighbor] {
                    Tile::Shelter => return Ok(distance + 1),
                    Tile::Path => {
                        seen[neighbor] = true;
                        frontier.push_back((neighbor, distance + 1));
                    }
                    Tile::Robot | Tile::Crystal => (),
                }
            }
        }
        bail!("no path found for robot {robot}")
    }

    fn broadcast_harvest(&self) -> Result<usize> {
        type State = [usize; 12];

        let mut initial_state = State::default();
        for (i, robot) in self.robots().enumerate() {
            initial_state[i] = robot;
        }

        let mut frontier = VecDeque::new();
        let mut seen = HashSet::new();
        frontier.push_back((initial_state, 0));
        seen.insert(initial_state);

        while let Some((state, total_steps)) = frontier.pop_front() {
            if state
                .iter()
                .filter(|&&i| i != 0)
                .all(|&i| self.tiles[i] == Tile::Shelter)
            {
                return Ok(total_steps);
            }

            for direction in Direction::ALL {
                let next_state = state
                    .iter()
                    .map(|&i| self.checked_up(i, direction))
                    .collect_array()
                    .expect("the array sizes matched");
                if seen.contains(&next_state) {
                    continue;
                }
                seen.insert(next_state);
                frontier.push_back((next_state, total_steps + 1));
            }
        }
        bail!("no path found for all robots")
    }
}

impl FromStr for Region {
    type Err = anyhow::Error;

    /// Parses one region's text (its lines, with no blank-line separators).
    fn from_str(s: &str) -> Result<Self> {
        let mut width = None;
        let mut tiles = Vec::new();

        for (y, line) in s.trim().lines().enumerate() {
            width = width.or(Some(line.len()));
            ensure!(width == Some(line.len()), "line {y} was a different width");
            for c in line.chars() {
                let tile = match c {
                    '#' => Tile::Crystal,
                    '.' => Tile::Path,
                    '@' => Tile::Robot,
                    'S' => Tile::Shelter,
                    _ => bail!("unknown tile {c}"),
                };
                tiles.push(tile);
            }
        }

        Ok(Region {
            width: width.with_context(|| "region had no lines")?,
            tiles,
        })
    }
}

impl Day for Solution {
    /// One entry per blank-line-separated region.
    type Parsed = Vec<Region>;

    fn parse(input: &str) -> Result<Self::Parsed> {
        input
            .split("\n\n")
            .map(str::parse::<Region>)
            .collect::<Result<Vec<_>>>()
    }

    fn part1(regions: &Self::Parsed) -> Result<String> {
        Ok(regions
            .iter()
            .map(Region::harvest)
            .product::<Result<usize>>()?
            .to_string())
    }

    fn part2(regions: &Self::Parsed) -> Result<String> {
        Ok(regions
            .iter()
            .map(Region::broadcast_harvest)
            .product::<Result<usize>>()?
            .to_string())
    }
}

#[cfg(test)]
mod tests {
    use aoc_common::input;

    use super::*;

    const SAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    // Read at run time, so the sample tests still compile and run without the real input.
    fn real_input() -> String {
        input::load(2026, 10).unwrap()
    }

    #[test]
    fn test_1_sample() {
        let parsed = Solution::parse(SAMPLE).unwrap();

        assert_eq!(Solution::part1(&parsed).unwrap(), "48384");
    }

    #[test]
    fn test_1() {
        let parsed = Solution::parse(&real_input()).unwrap();

        assert_eq!(Solution::part1(&parsed).unwrap(), "36759011328");
    }

    #[test]
    fn test_2_sample() {
        let parsed = Solution::parse(SAMPLE).unwrap();

        assert_eq!(Solution::part2(&parsed).unwrap(), "11424");
    }

    #[test]
    #[ignore = "runs too long"]
    fn test_2() {
        let parsed = Solution::parse(&real_input()).unwrap();

        assert_eq!(Solution::part2(&parsed).unwrap(), "TODO");
    }
}
