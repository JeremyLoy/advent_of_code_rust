#[cfg(test)]
#[macro_use]
extern crate pretty_assertions;

pub mod _01;
pub mod _02;
// scaffold: new `pub mod` lines go above this marker

aoc_common::days! {
    1 => _01,
    2 => _02,
    // scaffold: new registrations go above this marker
}
