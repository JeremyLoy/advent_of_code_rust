use anyhow::{Context, Result};
use aoc_common::day::Day;
use itertools::Itertools;

pub struct Solution;

impl Day for Solution {
    type Parsed = Vec<i64>;

    fn parse(input: &str) -> Result<Self::Parsed> {
        input
            .lines()
            .map(|l| l.parse::<i64>().with_context(|| format!("bad id {l:?}")))
            .collect()
    }

    fn part1(ids: &Self::Parsed) -> Result<String> {
        Ok(ids
            .iter()
            .copied()
            .counts()
            .into_iter()
            .sorted_unstable_by_key(|&(_, count)| count)
            .rev()
            .take(3)
            .map(|(id, _)| id)
            .product::<i64>()
            .to_string())
    }

    fn part2(ids: &Self::Parsed) -> Result<String> {
        Ok(ids
            .iter()
            .copied()
            .counts()
            .into_iter()
            .sorted_unstable_by_key(|&(_, count)| count)
            .take(3)
            .map(|(id, _)| id)
            .product::<i64>()
            .to_string())
    }
}

#[cfg(test)]
mod tests {
    use aoc_common::input;

    use super::*;

    const SAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    // Read at run time, so the sample tests still compile and run without the real input.
    fn real_input() -> String {
        input::load(2026, 1).unwrap()
    }

    #[test]
    fn test_1_sample() {
        let parsed = Solution::parse(SAMPLE).unwrap();

        assert_eq!(Solution::part1(&parsed).unwrap(), "186276");
    }

    #[test]
    fn test_1() {
        let parsed = Solution::parse(&real_input()).unwrap();

        assert_eq!(Solution::part1(&parsed).unwrap(), "689672100");
    }

    #[test]
    fn test_2_sample() {
        let parsed = Solution::parse(SAMPLE).unwrap();

        assert_eq!(Solution::part2(&parsed).unwrap(), "193050");
    }

    #[test]
    fn test_2() {
        let parsed = Solution::parse(&real_input()).unwrap();

        assert_eq!(Solution::part2(&parsed).unwrap(), "157068288");
    }
}
