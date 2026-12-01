//! # advent2026
//!
//! Solutions for [Advent of Code 2026](https://adventofcode.com/2026), written in Rust.
//!
//! This crate is a fresh scaffold. Each day's puzzle will get its own module.
//! For now it holds one greeting type, so the quality gate has something to check.
//!
//! # Quick start
//!
//! ```
//! use advent2026::Advent;
//!
//! assert_eq!(Advent::greeting(), "Hello, Advent of Code 2026!");
//! ```

/// Entry point for the Advent of Code 2026 solutions.
///
/// It is an empty unit struct. Its associated functions hold crate-level helpers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Advent;

impl Advent {
    /// The year of this Advent of Code event.
    pub const YEAR: u16 = 2026;

    /// Returns a hello-world greeting for this year's event.
    ///
    /// # Examples
    ///
    /// ```
    /// use advent2026::Advent;
    ///
    /// assert_eq!(Advent::greeting(), "Hello, Advent of Code 2026!");
    /// ```
    #[must_use]
    pub fn greeting() -> &'static str {
        "Hello, Advent of Code 2026!"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_names_the_year() {
        assert!(Advent::greeting().contains(&Advent::YEAR.to_string()));
    }

    #[test]
    fn advent_debug_prints_name() {
        assert_eq!(format!("{Advent:?}"), "Advent");
    }
}
