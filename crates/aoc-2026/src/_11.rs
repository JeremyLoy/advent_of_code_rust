use anyhow::{Result, bail};
use aoc_common::day::Day;

pub struct Solution;

impl Day for Solution {
    type Parsed = Vec<String>;

    fn parse(input: &str) -> Result<Self::Parsed> {
        Ok(input.lines().map(str::to_owned).collect())
    }

    fn part1(_parsed: &Self::Parsed) -> Result<String> {
        bail!("part 1 is not solved yet")
    }

    // Part 2 unlocks once part 1 is accepted. Until you add a `part2` here, the trait's
    // default returns an error, so the `test_2*` tests below fail.
}

#[cfg(test)]
mod tests {
    use aoc_common::input;

    use super::*;

    const SAMPLE: &str = "\
";

    // Read at run time, so the sample tests still compile and run without the real input.
    fn real_input() -> String {
        input::load(2026, 11).unwrap()
    }

    #[test]
    fn test_1_sample() {
        let parsed = Solution::parse(SAMPLE).unwrap();

        assert_eq!(Solution::part1(&parsed).unwrap(), "TODO");
    }

    #[test]
    fn test_1() {
        let parsed = Solution::parse(&real_input()).unwrap();

        assert_eq!(Solution::part1(&parsed).unwrap(), "TODO");
    }

    #[test]
    fn test_2_sample() {
        let parsed = Solution::parse(SAMPLE).unwrap();

        assert_eq!(Solution::part2(&parsed).unwrap(), "TODO");
    }

    #[test]
    fn test_2() {
        let parsed = Solution::parse(&real_input()).unwrap();

        assert_eq!(Solution::part2(&parsed).unwrap(), "TODO");
    }
}
