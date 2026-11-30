//! Runs [`Day`] implementations against the real inputs, with timings.
//!
//! A year crate registers its days with [`days!`](crate::days) and ships a tiny `run` binary
//! that calls [`main`]. From the repo root: `cargo run --release -p aoc-2026 -- 5` runs day 5,
//! and `-- all` (or no argument) runs every registered day.

use std::fmt::Write as _;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};

use crate::day::Day;
use crate::input;

pub struct PartReport {
    pub answer: Result<String>,
    pub elapsed: Duration,
}

pub struct Report {
    pub parse: Duration,
    pub part1: PartReport,
    /// `None` when the day has no part 2 (see [`Day::HAS_PART_2`]).
    pub part2: Option<PartReport>,
}

impl Report {
    pub fn succeeded(&self) -> bool {
        self.part1.answer.is_ok() && self.part2.as_ref().is_none_or(|p| p.answer.is_ok())
    }
}

/// What a registered day returns: an error means the input didn't parse.
pub type DayResult = Result<Report>;

/// The function [`days!`](crate::days) generates: runs a day by number, or `None` if unregistered.
pub type RunDay = fn(u8, &str) -> Option<DayResult>;

/// # Errors
/// Returns an error if the input doesn't parse. Failing parts are reported inside the [`Report`].
pub fn run<D: Day>(input: &str) -> DayResult {
    let started = Instant::now();
    let parsed = D::parse(input).context("failed to parse the input")?;
    let parse = started.elapsed();

    let part1 = timed(|| D::part1(&parsed));
    let part2 = D::HAS_PART_2.then(|| timed(|| D::part2(&parsed)));

    Ok(Report {
        parse,
        part1,
        part2,
    })
}

fn timed(part: impl FnOnce() -> Result<String>) -> PartReport {
    let started = Instant::now();
    let answer = part();
    PartReport {
        answer,
        elapsed: started.elapsed(),
    }
}

/// Registers a year's days, generating `DAYS` and `run_day` for its `run` binary:
///
/// ```ignore
/// aoc_common::days! {
///     1 => _01,
///     2 => _02,
/// }
/// ```
///
/// Each module must contain a `Solution` that implements [`Day`].
#[macro_export]
macro_rules! days {
    ($($day:literal => $module:ident),* $(,)?) => {
        pub const DAYS: &[u8] = &[$($day),*];

        pub fn run_day(day: u8, input: &str) -> ::core::option::Option<$crate::runner::DayResult> {
            match day {
                $($day => ::core::option::Option::Some(
                    $crate::runner::run::<$module::Solution>(input)
                ),)*
                _ => {
                    let _ = input;
                    ::core::option::Option::None
                }
            }
        }
    };
}

#[derive(Debug, PartialEq, Eq)]
enum Selection {
    All,
    Day(u8),
}

fn parse_selection(args: &[String]) -> Result<Selection> {
    match args {
        [] => Ok(Selection::All),
        [arg] if arg == "all" => Ok(Selection::All),
        [arg] => arg
            .parse()
            .map(Selection::Day)
            .with_context(|| format!("expected a day number or `all`, got `{arg}`")),
        _ => bail!("usage: run [<day>|all]"),
    }
}

fn select_days(selection: &Selection, registered: &[u8]) -> Result<Vec<u8>> {
    match *selection {
        Selection::All => {
            let mut days = registered.to_vec();
            days.sort_unstable();
            Ok(days)
        }
        Selection::Day(day) if registered.contains(&day) => Ok(vec![day]),
        Selection::Day(day) => bail!("day {day} isn't registered, registered days: {registered:?}"),
    }
}

fn render(year: u16, day: u8, result: &DayResult) -> String {
    let mut out = String::new();
    match result {
        Err(e) => {
            writeln!(out, "{year} day {day:02}\n  FAILED: {e:#}").expect("writing to a String");
        }
        Ok(report) => {
            writeln!(out, "{year} day {day:02} (parsed in {:?})", report.parse)
                .expect("writing to a String");
            render_part(&mut out, 1, &report.part1);
            match &report.part2 {
                Some(part2) => render_part(&mut out, 2, part2),
                None => out.push_str("  part 2: none, the final day has one part\n"),
            }
        }
    }
    out
}

fn render_part(out: &mut String, number: u8, part: &PartReport) {
    let elapsed = part.elapsed;
    match &part.answer {
        Ok(answer) => writeln!(out, "  part {number}: {answer} ({elapsed:?})"),
        Err(e) => writeln!(out, "  part {number}: FAILED: {e:#} ({elapsed:?})"),
    }
    .expect("writing to a String");
}

/// Runs one day against its input file, prints the report, and returns whether it all succeeded.
fn run_one(year: u16, day: u8, run_day: RunDay) -> bool {
    let input = match input::load(year, day) {
        Ok(input) => input,
        Err(e) => {
            println!("{year} day {day:02}\n  FAILED: {e:#}");
            return false;
        }
    };

    let Some(result) = run_day(day, &input) else {
        println!("{year} day {day:02}\n  FAILED: not registered");
        return false;
    };

    print!("{}", render(year, day, &result));
    result.is_ok_and(|report| report.succeeded())
}

/// Entry point for a year's `run` binary. Exits with failure if anything it ran failed,
/// including a part 2 that isn't solved yet.
pub fn main(year: u16, registered: &[u8], run_day: RunDay) -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let days = parse_selection(&args).and_then(|selection| select_days(&selection, registered));
    let days = match days {
        Ok(days) => days,
        Err(e) => {
            eprintln!("{e:#}");
            return ExitCode::FAILURE;
        }
    };

    let mut all_succeeded = true;
    for day in days {
        all_succeeded &= run_one(year, day, run_day);
    }

    if all_succeeded {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Echo;

    impl Day for Echo {
        type Parsed = String;

        fn parse(input: &str) -> Result<Self::Parsed> {
            if input.is_empty() {
                bail!("nothing to echo");
            }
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

    fn args(args: &[&str]) -> Vec<String> {
        args.iter().map(|&a| a.to_owned()).collect()
    }

    #[test]
    fn an_unsolved_part_2_is_reported_as_a_failure() {
        let report = run::<Echo>("hello\n").unwrap();

        assert_eq!(report.part1.answer.as_ref().unwrap(), "hello");
        let part2 = report.part2.as_ref().expect("Echo has a part 2");
        assert_eq!(
            part2.answer.as_ref().unwrap_err().to_string(),
            "part 2 is not solved yet"
        );
        assert!(!report.succeeded());
    }

    #[test]
    fn the_final_day_runs_part_1_only() {
        let report = run::<Final>("").unwrap();

        assert!(report.part2.is_none());
        assert!(report.succeeded());
    }

    #[test]
    fn parse_errors_are_not_silent() {
        let error = run::<Echo>("")
            .err()
            .expect("an empty input fails to parse");

        assert_eq!(
            format!("{error:#}"),
            "failed to parse the input: nothing to echo"
        );
    }

    #[test]
    fn reports_show_answers_failures_and_the_final_day() {
        let report = run::<Echo>("hello").unwrap();
        let rendered = render(2026, 5, &Ok(report));
        assert!(rendered.starts_with("2026 day 05 (parsed in "));
        assert!(rendered.contains("  part 1: hello ("));
        assert!(rendered.contains("  part 2: FAILED: part 2 is not solved yet ("));

        let rendered = render(2026, 12, &run::<Final>(""));
        assert!(rendered.contains("  part 1: done ("));
        assert!(rendered.contains("  part 2: none, the final day has one part"));

        let rendered = render(2026, 5, &run::<Echo>(""));
        assert_eq!(
            rendered,
            "2026 day 05\n  FAILED: failed to parse the input: nothing to echo\n"
        );
    }

    #[test]
    fn the_command_line_picks_a_day_or_all_of_them() {
        assert_eq!(parse_selection(&args(&[])).unwrap(), Selection::All);
        assert_eq!(parse_selection(&args(&["all"])).unwrap(), Selection::All);
        assert_eq!(parse_selection(&args(&["7"])).unwrap(), Selection::Day(7));
        assert!(parse_selection(&args(&["seven"])).is_err());
        assert!(parse_selection(&args(&["1", "2"])).is_err());
    }

    #[test]
    fn only_registered_days_can_be_selected() {
        let registered = [3, 1, 2];

        assert_eq!(
            select_days(&Selection::All, &registered).unwrap(),
            [1, 2, 3]
        );
        assert_eq!(select_days(&Selection::Day(2), &registered).unwrap(), [2]);
        assert!(select_days(&Selection::Day(9), &registered).is_err());
    }
}
