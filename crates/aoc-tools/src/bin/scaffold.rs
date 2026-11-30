use std::fs;
use std::fs::{File, OpenOptions, create_dir_all};
use std::io::prelude::*;
use std::path::Path;

use clap::Parser;
use reqwest::header::HeaderMap;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Opts {
    year: String,
    start: i32,
    session: Option<String>,
    end: Option<i32>,
}

fn main() {
    download_input();
    scaffold_files();
}

fn download_input() {
    let Opts {
        start,
        end,
        year,
        session,
    } = Opts::parse();
    let session = session.expect("session is required");

    let get_input_file = |year: &str, day: i32| -> String { format!("input/{year}/{day:02}.txt") };

    let get_url = |year: &str, day: i32| -> String {
        format!("https://adventofcode.com/{year}/day/{day}/input")
    };
    // Send a GET request
    let mut headers = HeaderMap::new();
    headers.insert(
        "Cookie",
        format!("session={session}")
            .parse()
            .expect("unable to make header from session"),
    );
    let client = reqwest::blocking::Client::builder()
        .default_headers(headers)
        .build()
        .expect("built a client");

    for day in start..=end.unwrap_or(start) {
        let url = get_url(&year, day);
        let path = get_input_file(&year, day);

        let mut resp = client.get(&url).send().expect("made a request");

        // Check for status code 200
        if resp.status().is_success() {
            // Ensure parent directory exists before writing
            let output_path = Path::new(&path);
            if let Some(dir) = output_path.parent() {
                create_dir_all(dir).expect("should have created dir");
            }

            // Write the response bytes to a file
            let mut file = File::create(path).expect("should have created input file");
            resp.copy_to(&mut file).expect("able to write to file");
            println!("Successfully created file");
        } else {
            println!("Received response status: {}", resp.status());
        }
    }
}

fn scaffold_files() {
    let Opts {
        start,
        end,
        year,
        session: _,
    } = Opts::parse();

    let crate_directory = format!("crates/aoc-{year}");
    let src_directory = format!("{crate_directory}/src");

    create_dir_all(&src_directory).expect("Failed to create src directory");

    // A brand-new year becomes a new workspace member (`crates/*` picks it up).
    let manifest = format!("{crate_directory}/Cargo.toml");
    if !Path::new(&manifest).exists() {
        fs::write(&manifest, new_year_manifest(&year)).expect("Unable to write Cargo.toml");
    }

    let lib_file_path = format!("{src_directory}/lib.rs");
    let is_new_lib = !Path::new(&lib_file_path).exists();
    let mut lib_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&lib_file_path)
        .expect("Unable to open lib.rs");
    if is_new_lib {
        writeln!(lib_file, "{NEW_YEAR_LIB_HEADER}").expect("Unable to write lib.rs header");
    }

    for i in start..=end.unwrap_or(start) {
        let day = format!("{i:02}");
        let file_name = format!("{src_directory}/_{day}.rs");
        assert!(
            !Path::new(&file_name).exists(),
            "{file_name} already exists, refusing to overwrite it"
        );

        fs::write(
            &file_name,
            format!(
                r#"use anyhow::{{anyhow, Result}};
use itertools::Itertools;

pub fn parse(input: &str) -> Result<i32> {{
    input
        .lines()
        .map(|l| {{
            l.parse::<i32>()
                .map_err(|e| anyhow!("failed to parse input: {{}}", e))
        }})
        .process_results(|res| res.sum())
}}

#[cfg(test)]
mod tests {{
    use super::*;
    
    const SAMPLE: &str = "\
";
    const INPUT: &str = include_str!("../../../input/{year}/{day}.txt");

    #[test]
    fn test_1_sample() {{
        let input = parse(SAMPLE).unwrap();

        assert_eq!(input, 1 + 1);
    }}

    #[test]
    fn test_1() {{
        let input = parse(INPUT).unwrap();

        assert_eq!(input, 1 + 1);
    }}

    #[test]
    fn test_2_sample() {{
        let input = parse(SAMPLE).unwrap();

        assert_eq!(input, 1 + 1);
    }}

    #[test]
    fn test_2() {{
        let input = parse(INPUT).unwrap();

        assert_eq!(input, 1 + 1);
    }}
}}"#,
            ),
        )
        .expect("Unable to write src file");

        writeln!(lib_file, "pub mod _{day};").expect("Unable to write to lib.rs");
    }
}

const NEW_YEAR_LIB_HEADER: &str = "#[cfg(test)]
#[macro_use]
extern crate pretty_assertions;
";

fn new_year_manifest(year: &str) -> String {
    format!(
        r#"[package]
name = "aoc-{year}"
version.workspace = true
edition.workspace = true

[dependencies]
anyhow.workspace = true
itertools.workspace = true

[dev-dependencies]
pretty_assertions.workspace = true

[lints]
workspace = true
"#
    )
}
