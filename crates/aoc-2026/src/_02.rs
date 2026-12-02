use anyhow::{Result, anyhow};
use aoc_common::day::Day;
use itertools::Itertools;

pub struct Solution;

const RAINBOW: &str = "roygbv";
const N: u64 = RAINBOW.len() as u64;
// RVBGYO
const LONGER_RAINBOW: [u8; 6] = [0, 5, 4, 3, 2, 1];

fn solve(program: &[u8]) -> u64 {
    let mut current: u64 = 0;
    let mut distance: u64 = 0;
    for &next in program {
        let next = u64::from(next);
        let d = (next + N - current) % N;
        distance += if d == 0 { N } else { d };
        current = next;
    }
    distance
}

impl Day for Solution {
    type Parsed = Vec<u8>;

    fn parse(input: &str) -> Result<Self::Parsed> {
        input
            .trim()
            .chars()
            .map(|c| {
                RAINBOW
                    .find(c)
                    .map(|i| i as u8)
                    .ok_or_else(|| anyhow!("unknown color {c:?}"))
            })
            .collect()
    }

    fn part1(program: &Self::Parsed) -> Result<String> {
        Ok(solve(program).to_string())
    }

    fn part2(program: &Self::Parsed) -> Result<String> {
        let sorted = program
            .iter()
            .copied()
            .sorted_unstable_by_key(|&c| LONGER_RAINBOW[usize::from(c)])
            .collect_vec();
        Ok(solve(&sorted).to_string())
    }
}

#[cfg(test)]
mod tests {
    use aoc_common::input;

    use super::*;

    // Read at run time, so the sample tests still compile and run without the real input.
    fn real_input() -> String {
        input::load(2026, 2).unwrap()
    }

    #[test]
    fn test_1_sample() {
        let parsed = Solution::parse("roygbv").unwrap();
        assert_eq!(Solution::part1(&parsed).unwrap(), "11");

        let parsed = Solution::parse("vbgyor").unwrap();
        assert_eq!(Solution::part1(&parsed).unwrap(), "30");

        let parsed = Solution::parse("vvvvvv").unwrap();
        assert_eq!(Solution::part1(&parsed).unwrap(), "35");
    }

    #[test]
    fn test_1() {
        let parsed = Solution::parse(&real_input()).unwrap();

        assert_eq!(Solution::part1(&parsed).unwrap(), "3840");
    }

    #[test]
    fn test_2_sample() {
        let parsed = Solution::parse("vrvbvg").unwrap();
        assert_eq!(Solution::part2(&parsed).unwrap(), "33");

        let parsed = Solution::parse("groovyyoyo").unwrap();
        assert_eq!(Solution::part2(&parsed).unwrap(), "55");

        let parsed = Solution::parse("roygbvroygbvroygbv").unwrap();
        assert_eq!(Solution::part2(&parsed).unwrap(), "103");
    }

    #[test]
    fn test_2() {
        let parsed = Solution::parse(&real_input()).unwrap();

        assert_eq!(Solution::part2(&parsed).unwrap(), "6493");
    }
}
