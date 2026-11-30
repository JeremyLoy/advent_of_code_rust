//! Loading puzzle inputs at run time, from `input/<year>/<DD>.txt` at the repo root.
//!
//! The runner and the 2026+ day tests both load inputs through here, so a day compiles and its
//! sample tests run even when the real input isn't on disk (a fresh clone, say). Only the tests
//! and runs that actually need the real input fail, with an error that names the missing file.
//!
//! The file is returned exactly as the site serves it, trailing newline included, so parsers
//! must tolerate that.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

pub fn path(year: u16, day: u8) -> PathBuf {
    // `CARGO_MANIFEST_DIR` is this crate's directory, `<repo>/crates/aoc-common`, when it was
    // compiled, so the repo root is two levels up.
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("aoc-common lives two directories below the repo root");
    repo_root
        .join("input")
        .join(year.to_string())
        .join(format!("{day:02}.txt"))
}

/// # Errors
/// Returns an error naming the file if it can't be read, for example because it hasn't been
/// downloaded yet.
pub fn load(year: u16, day: u8) -> Result<String> {
    let path = path(year, day);
    std::fs::read_to_string(&path)
        .with_context(|| format!("can't read the puzzle input {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inputs_are_found_relative_to_the_repo_root() {
        let path = path(2026, 5);

        assert!(path.ends_with("input/2026/05.txt"));
        assert!(!path.to_string_lossy().contains(".."));
        assert!(!path.starts_with(env!("CARGO_MANIFEST_DIR")));
    }

    #[test]
    fn a_missing_input_is_an_error_that_names_the_file() {
        // No year this old exists, so the file can't be on disk.
        let error = load(1900, 1).unwrap_err();

        let message = format!("{error:#}");
        assert!(message.contains("can't read the puzzle input"));
        assert!(message.contains("input/1900/01.txt"));
    }
}
