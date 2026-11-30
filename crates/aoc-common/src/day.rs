//! The interface every puzzle day implements, from 2026 onwards.
//!
//! Each day file defines a unit struct named `Solution` and implements [`Day`] for it,
//! so a runner can treat every day identically: `parse` once, then ask for each part.

use anyhow::{Result, bail};

pub trait Day {
    /// What `parse` produces and both parts consume, so the input is parsed only once.
    type Parsed;

    /// `false` only for the final puzzle of a year (day 25 up to 2024, day 12 from 2025),
    /// which has a single part. A runner should skip part 2 when this is `false`.
    const HAS_PART_2: bool = true;

    /// # Errors
    /// Returns an error when the input is malformed. Parse errors must not be silent.
    fn parse(input: &str) -> Result<Self::Parsed>;

    /// # Errors
    /// Returns an error if the puzzle can't be solved for this input.
    fn part1(parsed: &Self::Parsed) -> Result<String>;

    /// Part 2 only unlocks once part 1 has been accepted, so it fails until a day overrides it.
    ///
    /// # Errors
    /// Always, unless the day overrides this method.
    fn part2(_parsed: &Self::Parsed) -> Result<String> {
        bail!("part 2 is not solved yet")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Echo;

    impl Day for Echo {
        type Parsed = String;

        fn parse(input: &str) -> Result<Self::Parsed> {
            Ok(input.trim().to_owned())
        }

        fn part1(parsed: &Self::Parsed) -> Result<String> {
            Ok(parsed.clone())
        }
    }

    struct Final;

    impl Day for Final {
        type Parsed = ();

        const HAS_PART_2: bool = false;

        fn parse(_input: &str) -> Result<Self::Parsed> {
            Ok(())
        }

        fn part1(_parsed: &Self::Parsed) -> Result<String> {
            Ok("done".to_owned())
        }
    }

    #[test]
    fn part_2_fails_until_overridden() {
        let parsed = Echo::parse("hello\n").unwrap();

        assert_eq!(Echo::part1(&parsed).unwrap(), "hello");
        assert_eq!(
            Echo::part2(&parsed).unwrap_err().to_string(),
            "part 2 is not solved yet"
        );
    }

    // Going through a generic fn avoids clippy's `assertions_on_constants`.
    fn has_part_2<D: Day>() -> bool {
        D::HAS_PART_2
    }

    #[test]
    fn days_have_two_parts_unless_they_opt_out() {
        assert!(has_part_2::<Echo>());
        assert!(!has_part_2::<Final>());
    }
}
