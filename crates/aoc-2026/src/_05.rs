use std::iter::repeat_n;
use std::str::FromStr;

use anyhow::{Context, Result, ensure};
use aoc_common::day::Day;
use itertools::Itertools;

/// One calculator button. `apply` is the button's effect on the display value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    /// `[7]`: append a digit.
    Push(u64),
    /// `[*9]`: multiply.
    Mul(u64),
    /// `[/2]`: divide, rounding down.
    Div(u64),
    /// `[1->9]`: replace every `from` digit with the `to` digit.
    Replace(u64, u64),
    /// `[oct]`: rewrite the decimal value's octal digits as a decimal number.
    Oct,
    /// `[bksp]`: drop the last digit.
    Backspace,
}

impl Button {
    #[must_use]
    pub fn apply(self, state: u64) -> u64 {
        match self {
            Self::Push(digit) => state * 10 + digit,
            Self::Mul(n) => state * n,
            Self::Div(n) => state / n,
            Self::Backspace => state / 10,
            Self::Replace(from, to) => {
                let (mut rest, mut place, mut out) = (state, 1, 0);
                // A `loop` rather than `while rest > 0`, so that state 0 still has a digit.
                loop {
                    let digit = rest % 10;
                    let digit = if digit == from { to } else { digit };
                    out += digit * place;
                    rest /= 10;
                    if rest == 0 {
                        break out;
                    }
                    place *= 10;
                }
            }
            Self::Oct => {
                let (mut rest, mut place, mut out) = (state, 1, 0);
                loop {
                    out += rest % 8 * place;
                    rest /= 8;
                    if rest == 0 {
                        break out;
                    }
                    place *= 10;
                }
            }
        }
    }
}

impl FromStr for Button {
    type Err = anyhow::Error;

    fn from_str(token: &str) -> Result<Self> {
        let inner = token
            .strip_prefix('[')
            .and_then(|t| t.strip_suffix(']'))
            .with_context(|| format!("button {token:?} is not wrapped in brackets"))?;
        let number = |s: &str| {
            s.parse::<u64>()
                .with_context(|| format!("bad number {s:?} in button {token:?}"))
        };
        let digit = |s: &str| {
            let d = number(s)?;
            ensure!(d < 10, "{s:?} in button {token:?} is not a single digit");
            Ok(d)
        };

        Ok(if inner == "oct" {
            Self::Oct
        } else if inner == "bksp" {
            Self::Backspace
        } else if let Some(n) = inner.strip_prefix('*') {
            Self::Mul(number(n)?)
        } else if let Some(n) = inner.strip_prefix('/') {
            let n = number(n)?;
            ensure!(n != 0, "button {token:?} divides by zero");
            Self::Div(n)
        } else if let Some((from, to)) = inner.split_once("->") {
            Self::Replace(digit(from)?, digit(to)?)
        } else {
            Self::Push(digit(inner)?)
        })
    }
}

pub struct Solution;

impl Day for Solution {
    type Parsed = Vec<Button>;

    fn parse(input: &str) -> Result<Self::Parsed> {
        input.split_whitespace().map(str::parse).collect()
    }

    fn part1(buttons: &Self::Parsed) -> Result<String> {
        Ok((1..=3)
            .flat_map(|k| repeat_n(buttons.iter(), k).multi_cartesian_product())
            .map(|bs| bs.iter().fold(0, |state, b| b.apply(state)))
            .unique()
            .sum::<u64>()
            .to_string())
    }

    fn part2(buttons: &Self::Parsed) -> Result<String> {
        let mut todo = Vec::new();
        let mut seen = vec![false; 10_000];
        seen[0] = true;
        todo.push(0usize);
        while let Some(i) = todo.pop() {
            for button in buttons {
                let result = button.apply(i as u64) as usize;
                if result > 9999 {
                    continue;
                }
                if !seen[result] {
                    seen[result] = true;
                    todo.push(result);
                }
            }
        }

        Ok(seen
            .iter()
            .enumerate()
            .filter_map(|(i, &on)| on.then_some(i))
            .sum::<usize>()
            .to_string())
    }
}

#[cfg(test)]
mod tests {
    use aoc_common::input;

    use super::*;

    const SAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]\n";

    // Read at run time, so the sample tests still compile and run without the real input.
    fn real_input() -> String {
        input::load(2026, 5).unwrap()
    }

    #[test]
    fn parse_sample() {
        use Button::*;

        assert_eq!(
            Solution::parse(SAMPLE).unwrap(),
            [Push(9), Mul(9), Div(2), Replace(1, 9), Oct, Backspace]
        );
    }

    #[test]
    fn parse_rejects_bad_buttons() {
        for bad in ["9", "[x]", "[12]", "[/0]", "[1->23]", "[*]", "[oct"] {
            assert!(Solution::parse(bad).is_err(), "{bad} should not parse");
        }
    }

    #[test]
    fn apply_each_button() {
        use Button::*;

        assert_eq!(Oct.apply(123), 173);
        assert_eq!(Oct.apply(173), 255);
        assert_eq!(Oct.apply(0), 0);
        assert_eq!(Backspace.apply(123), 12);
        assert_eq!(Backspace.apply(0), 0);
        assert_eq!(Push(7).apply(12), 127);
        assert_eq!(Mul(9).apply(9), 81);
        assert_eq!(Div(2).apply(9), 4);
        assert_eq!(Replace(1, 9).apply(81), 89);
        assert_eq!(Replace(1, 9).apply(1011), 9099);
        assert_eq!(Replace(0, 5).apply(0), 5);
    }

    #[test]
    fn test_1_sample() {
        let parsed = Solution::parse(SAMPLE).unwrap();

        assert_eq!(Solution::part1(&parsed).unwrap(), "4268");
    }

    #[test]
    fn test_1() {
        let parsed = Solution::parse(&real_input()).unwrap();

        assert_eq!(Solution::part1(&parsed).unwrap(), "17816");
    }

    #[test]
    fn test_2_sample() {
        let parsed = Solution::parse(SAMPLE).unwrap();

        assert_eq!(Solution::part2(&parsed).unwrap(), "35332647");
    }

    #[test]
    fn test_2() {
        let parsed = Solution::parse(&real_input()).unwrap();

        assert_eq!(Solution::part2(&parsed).unwrap(), "39998223");
    }
}
