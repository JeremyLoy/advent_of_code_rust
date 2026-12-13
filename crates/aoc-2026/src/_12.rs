use anyhow::{Result, bail};
use aoc_common::day::Day;

pub struct Solution;

impl Day for Solution {
    type Parsed = Vec<String>;

    // The final day of the year only has one part.
    const HAS_PART_2: bool = false;

    fn parse(input: &str) -> Result<Self::Parsed> {
        Ok(input.lines().map(str::to_owned).collect())
    }

    fn part1(_parsed: &Self::Parsed) -> Result<String> {
        bail!("part 1 is not solved yet")
    }
}

#[cfg(test)]
mod tests {
    use aoc_common::input;

    use super::*;

    const SAMPLE: &str = "\
";

    // Read at run time, so the sample tests still compile and run without the real input.
    fn real_input() -> String {
        input::load(2026, 12).unwrap()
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
}
