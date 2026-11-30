//! Generates a year's day files, the `days!` registry and the `run` binary. It downloads nothing:
//! use `fetch` for the inputs.
//!
//! ```shell
//! cargo run --bin scaffold -- 2026 5        # day 5
//! cargo run --bin scaffold -- 2026 1 12     # days 1 through 12
//! ```
//!
//! A brand-new year also gets its crate (`crates/aoc-<year>`, picked up by the `crates/*` glob).
//! It refuses to overwrite a day file that already exists.

use std::fmt::Write as _;
use std::fs;
use std::fs::create_dir_all;
use std::path::Path;

use aoc_tools::{Days, final_day};
use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Opts {
    #[command(flatten)]
    days: Days,
}

fn main() {
    let Opts { days } = Opts::parse();
    let year = days.year;
    let days: Vec<u8> = days.range().collect();

    let crate_directory = format!("crates/aoc-{year}");
    let src_directory = format!("{crate_directory}/src");

    // Work out everything that can fail before writing anything, so a refusal leaves the crate
    // untouched.
    for day in &days {
        let file_name = format!("{src_directory}/_{day:02}.rs");
        assert!(
            !Path::new(&file_name).exists(),
            "{file_name} already exists, refusing to overwrite it"
        );
    }
    let lib_file_path = format!("{src_directory}/lib.rs");
    let lib_source = fs::read_to_string(&lib_file_path).unwrap_or_else(|_| NEW_YEAR_LIB.to_owned());
    let lib_source = register_days(&lib_source, &days);

    create_dir_all(&src_directory).expect("Failed to create src directory");

    // A brand-new year becomes a new workspace member (`crates/*` picks it up).
    let manifest = format!("{crate_directory}/Cargo.toml");
    if !Path::new(&manifest).exists() {
        fs::write(&manifest, new_year_manifest(year)).expect("Unable to write Cargo.toml");
    }

    for day in &days {
        let file_name = format!("{src_directory}/_{day:02}.rs");
        fs::write(&file_name, day_source(year, *day)).expect("Unable to write src file");
    }
    fs::write(&lib_file_path, lib_source).expect("Unable to write lib.rs");

    // The binary that runs this year's days, see `aoc_common::runner`.
    let bin_directory = format!("{src_directory}/bin");
    create_dir_all(&bin_directory).expect("Failed to create bin directory");
    let run_file = format!("{bin_directory}/run.rs");
    if !Path::new(&run_file).exists() {
        fs::write(&run_file, RUN_BINARY.replace("__YEAR__", &year.to_string()))
            .expect("Unable to write run.rs");
    }
}

/// Adds `pub mod` lines and `days!` registrations above the scaffold markers in `lib.rs`.
///
/// Panics if the markers are missing, which means the year predates the `Day` trait.
fn register_days(lib: &str, days: &[u8]) -> String {
    assert!(
        lib.contains(MODULES_MARKER) && lib.contains(DAYS_MARKER),
        "lib.rs has no scaffold markers: this year predates the `Day` trait and can't be scaffolded"
    );

    let mut out = String::new();
    for line in lib.lines() {
        if line.trim() == MODULES_MARKER {
            for day in days {
                writeln!(out, "pub mod _{day:02};").expect("writing to a String");
            }
        }
        if line.trim() == DAYS_MARKER {
            for day in days {
                writeln!(out, "    {day} => _{day:02},").expect("writing to a String");
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// A day file in the 2026+ style: it implements `aoc_common::day::Day` on a `Solution` struct.
///
/// Both parts fail until they are solved: part 1 returns an error from the template and part 2
/// falls back to the trait default. The final day of a year has no part 2 at all.
fn day_source(year: u16, day: u8) -> String {
    let has_part_2 = day != final_day(year);
    let part_2_note = if has_part_2 { PART_2_NOTE } else { "" };
    let has_part_2_const = if has_part_2 { "" } else { FINAL_DAY_CONST };
    let part_2_tests = if has_part_2 { PART_2_TESTS } else { "" };

    DAY_TEMPLATE
        .replace("__HAS_PART_2__", has_part_2_const)
        .replace("__PART_2_NOTE__", part_2_note)
        .replace("__PART_2_TESTS__", part_2_tests)
        .replace("__YEAR__", &year.to_string())
        .replace("__DAY__", &day.to_string())
}

const DAY_TEMPLATE: &str = r#"use anyhow::{Result, bail};
use aoc_common::day::Day;

pub struct Solution;

impl Day for Solution {
    type Parsed = Vec<String>;
__HAS_PART_2__
    fn parse(input: &str) -> Result<Self::Parsed> {
        Ok(input.lines().map(str::to_owned).collect())
    }

    fn part1(_parsed: &Self::Parsed) -> Result<String> {
        bail!("part 1 is not solved yet")
    }
__PART_2_NOTE__}

#[cfg(test)]
mod tests {
    use aoc_common::input;

    use super::*;

    const SAMPLE: &str = "\
";

    // Read at run time, so the sample tests still compile and run without the real input.
    fn real_input() -> String {
        input::load(__YEAR__, __DAY__).unwrap()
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
__PART_2_TESTS__}
"#;

const PART_2_NOTE: &str = "
    // Part 2 unlocks once part 1 is accepted. Until you add a `part2` here, the trait's
    // default returns an error, so the `test_2*` tests below fail.
";

const FINAL_DAY_CONST: &str = "
    // The final day of the year only has one part.
    const HAS_PART_2: bool = false;
";

const PART_2_TESTS: &str = r#"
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
"#;

const MODULES_MARKER: &str = "// scaffold: new `pub mod` lines go above this marker";
const DAYS_MARKER: &str = "// scaffold: new registrations go above this marker";

/// A new year's `lib.rs`: `register_days` fills in the modules and the `days!` list.
const NEW_YEAR_LIB: &str = "#[cfg(test)]
#[macro_use]
extern crate pretty_assertions;

// scaffold: new `pub mod` lines go above this marker

aoc_common::days! {
    // scaffold: new registrations go above this marker
}
";

/// A new year's `src/bin/run.rs`: `cargo run --release -p aoc-<year> -- <day>|all`.
const RUN_BINARY: &str = "use std::process::ExitCode;

fn main() -> ExitCode {
    aoc_common::runner::main(__YEAR__, aoc___YEAR__::DAYS, aoc___YEAR__::run_day)
}
";

fn new_year_manifest(year: u16) -> String {
    format!(
        r#"[package]
name = "aoc-{year}"
version.workspace = true
edition.workspace = true

[dependencies]
aoc-common.workspace = true
anyhow.workspace = true

[dev-dependencies]
pretty_assertions.workspace = true

[lints]
workspace = true
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_days_are_registered_above_the_markers_in_order() {
        let lib = register_days(NEW_YEAR_LIB, &[1, 2]);
        let lib = register_days(&lib, &[10]);

        let modules = lib.find("pub mod _01;").unwrap();
        assert!(modules < lib.find("pub mod _02;").unwrap());
        assert!(modules < lib.find("pub mod _10;").unwrap());
        assert!(lib.find("pub mod _10;").unwrap() < lib.find(MODULES_MARKER).unwrap());

        let registrations = lib.find("    1 => _01,").unwrap();
        assert!(registrations < lib.find("    2 => _02,").unwrap());
        assert!(registrations < lib.find("    10 => _10,").unwrap());
        assert!(lib.find("    10 => _10,").unwrap() < lib.find(DAYS_MARKER).unwrap());
        assert!(lib.contains("aoc_common::days! {"));
    }

    #[test]
    #[should_panic(expected = "lib.rs has no scaffold markers")]
    fn years_without_the_markers_are_refused() {
        register_days("pub mod _01;\n", &[2]);
    }

    #[test]
    fn the_run_binary_calls_its_years_crate() {
        let binary = RUN_BINARY.replace("__YEAR__", "2026");

        assert!(binary.contains("main(2026, aoc_2026::DAYS, aoc_2026::run_day)"));
    }

    #[test]
    fn regular_days_have_a_failing_part_2_by_default() {
        let source = day_source(2026, 1);

        assert!(source.contains("input::load(2026, 1)"));
        assert!(!source.contains("include_str!"));
        assert!(source.contains("fn test_2_sample()"));
        assert!(!source.contains("HAS_PART_2"));
        assert!(!source.contains("__"));
    }

    #[test]
    fn the_final_day_has_no_part_2() {
        let source = day_source(2026, 12);

        assert!(source.contains("const HAS_PART_2: bool = false;"));
        assert!(!source.contains("test_2"));
        assert!(!source.contains("__"));
    }
}
