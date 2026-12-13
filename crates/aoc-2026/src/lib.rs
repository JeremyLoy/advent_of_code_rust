#[cfg(test)]
#[macro_use]
extern crate pretty_assertions;

pub mod _01;
pub mod _02;
pub mod _03;
pub mod _04;
pub mod _05;
pub mod _06;
pub mod _07;
pub mod _08;
pub mod _09;
pub mod _10;
pub mod _11;
pub mod _12;
// scaffold: new `pub mod` lines go above this marker

aoc_common::days! {
    1 => _01,
    2 => _02,
    3 => _03,
    4 => _04,
    5 => _05,
    6 => _06,
    7 => _07,
    8 => _08,
   9 => _09,
    10 => _10,
    11 => _11,
    12 => _12,
    // scaffold: new registrations go above this marker
}
