//! Rules shared by the `fetch` and `scaffold` binaries.
//!
//! This crate deliberately depends on no year crate: tooling that is specific to one year's
//! puzzles lives in that year's crate (see `aoc-2024/src/bin`).

use std::ops::RangeInclusive;

use clap::Args;

/// The days a tool should act on: `<year> <start> [end]`, with `end` defaulting to `start`.
#[derive(Args, Debug)]
pub struct Days {
    pub year: u16,
    pub start: u8,
    pub end: Option<u8>,
}

impl Days {
    /// The requested days, checked against the year's calendar.
    ///
    /// Panics before any tool has downloaded or written anything if the days don't exist.
    pub fn range(&self) -> RangeInclusive<u8> {
        let (year, start) = (self.year, self.start);
        let end = self.end.unwrap_or(start);
        let last = final_day(year);
        assert!(
            1 <= start && start <= end && end <= last,
            "{year} has days 1 to {last}, but days {start} to {end} were requested"
        );
        start..=end
    }
}

/// The last puzzle of a year only has one part: day 25 up to 2024, day 12 from 2025.
pub fn final_day(year: u16) -> u8 {
    if year >= 2025 { 12 } else { 25 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn days(year: u16, start: u8, end: Option<u8>) -> Days {
        Days { year, start, end }
    }

    #[test]
    fn the_final_day_depends_on_the_year() {
        assert_eq!(final_day(2024), 25);
        assert_eq!(final_day(2025), 12);
        assert_eq!(final_day(2026), 12);
    }

    #[test]
    fn the_end_defaults_to_the_start() {
        assert_eq!(days(2026, 5, None).range(), 5..=5);
        assert_eq!(days(2026, 3, Some(7)).range(), 3..=7);
        assert_eq!(days(2024, 25, None).range(), 25..=25);
    }

    #[test]
    #[should_panic(expected = "2026 has days 1 to 12, but days 13 to 13 were requested")]
    fn days_past_the_end_of_the_year_are_rejected() {
        let _ = days(2026, 13, None).range();
    }

    #[test]
    #[should_panic(expected = "days 0 to 3 were requested")]
    fn day_zero_is_rejected() {
        let _ = days(2026, 0, Some(3)).range();
    }

    #[test]
    #[should_panic(expected = "days 5 to 3 were requested")]
    fn a_backwards_range_is_rejected() {
        let _ = days(2026, 5, Some(3)).range();
    }
}
