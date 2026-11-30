//! Downloads puzzle inputs into `input/<year>/<DD>.txt` (gitignored).
//!
//! Needs your adventofcode.com `session` cookie. It never overwrites an input that's already on
//! disk, so it's safe to re-run over a range.
//!
//! ```shell
//! cargo run --bin fetch -- 2026 5 --session "$AOC_SESSION"        # day 5
//! cargo run --bin fetch -- 2026 1 12 --session "$AOC_SESSION"     # days 1 through 12
//! ```

use std::error::Error;
use std::fs;
use std::path::Path;

use aoc_common::input;
use aoc_tools::Days;
use clap::Parser;
use reqwest::blocking::Client;
use reqwest::header::{COOKIE, HeaderMap, HeaderValue};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Opts {
    #[command(flatten)]
    days: Days,

    /// The value of your adventofcode.com `session` cookie.
    #[arg(long)]
    session: String,
}

fn main() -> Result<(), Box<dyn Error>> {
    let Opts { days, session } = Opts::parse();
    let range = days.range();
    let year = days.year;

    // Keep the cookie out of any `Debug` output.
    let mut cookie = HeaderValue::from_str(&format!("session={session}"))?;
    cookie.set_sensitive(true);
    let mut headers = HeaderMap::new();
    headers.insert(COOKIE, cookie);
    let client = Client::builder().default_headers(headers).build()?;

    for day in range {
        let path = input::path(year, day);
        if already_downloaded(&path) {
            println!("{year} day {day:02}: already downloaded, skipping");
            continue;
        }

        let response = client.get(input_url(year, day)).send()?;
        let status = response.status();
        if !status.is_success() {
            println!("{year} day {day:02}: the server answered {status}, nothing written");
            continue;
        }

        // Read the whole body first so a failed download can't leave an empty file behind.
        let body = response.bytes()?;
        if let Some(directory) = path.parent() {
            fs::create_dir_all(directory)?;
        }
        fs::write(&path, body)?;
        println!("{year} day {day:02}: saved {}", path.display());
    }
    Ok(())
}

fn already_downloaded(path: &Path) -> bool {
    path.exists()
}

fn input_url(year: u16, day: u8) -> String {
    format!("https://adventofcode.com/{year}/day/{day}/input")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_use_the_unpadded_day() {
        assert_eq!(
            input_url(2026, 5),
            "https://adventofcode.com/2026/day/5/input"
        );
    }

    #[test]
    fn an_input_that_exists_is_never_downloaded_again() {
        assert!(already_downloaded(Path::new(env!("CARGO_MANIFEST_DIR"))));
        assert!(!already_downloaded(&input::path(1900, 1)));
    }
}
