//! Shared 2D grid primitives.
//!
//! Coordinates follow the "screen" convention used by every puzzle grid so far:
//! `x` grows to the right and `y` grows *downwards* (it is the row index), so
//! [`Direction::Up`] decreases `y`.
//!
//! [`Point`] is generic over its coordinate type and defaults to `i32`. A day that
//! needs another type can pin it with a local alias:
//!
//! ```ignore
//! pub type Point = aoc_common::geometry::Point<usize>;
//! ```
//!
//! [`Direction`] has one canonical set of names. Days that think in compass points or
//! `R/D/L/U` can import synonyms from [`compass`] or [`rdlu`]; they are the very same
//! variants, so `match` exhaustiveness checking still works.

use std::ops::{Add, Mul, Sub};

/// A number that can be used as one axis of a [`Point`].
pub trait Coordinate: Copy {
    /// The (unsigned) type that holds the distance between two coordinates.
    type Distance: Add<Output = Self::Distance>;

    const ZERO: Self;
    const ONE: Self;

    fn abs_diff(self, other: Self) -> Self::Distance;
}

/// A [`Coordinate`] that may go below zero, so stepping off the top or left edge is
/// representable. Unsigned coordinates deliberately do not implement this.
pub trait SignedCoordinate: Coordinate + Add<Output = Self> + Sub<Output = Self> {}

macro_rules! impl_coordinate {
    ($($coordinate:ty => $distance:ty),* $(,)?) => {$(
        impl Coordinate for $coordinate {
            type Distance = $distance;
            const ZERO: Self = 0;
            const ONE: Self = 1;

            fn abs_diff(self, other: Self) -> $distance {
                <$coordinate>::abs_diff(self, other)
            }
        }
    )*};
}

impl_coordinate!(i32 => u32, i64 => u64, isize => usize, u64 => u64, usize => usize);

impl SignedCoordinate for i32 {}
impl SignedCoordinate for i64 {}
impl SignedCoordinate for isize {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Point<T = i32> {
    pub x: T,
    pub y: T,
}

impl<T> Point<T> {
    pub const fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: Coordinate> Point<T> {
    pub fn manhattan_distance(self, other: Self) -> T::Distance {
        self.x.abs_diff(other.x) + self.y.abs_diff(other.y)
    }
}

impl<T: SignedCoordinate> Point<T> {
    pub fn neighbors(self) -> [Self; 4] {
        Direction::ALL.map(|direction| self + direction)
    }
}

impl<T: Add<Output = T>> Add for Point<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl<T: Sub<Output = T>> Sub for Point<T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

/// The derived `Ord` follows declaration order (clockwise from `Up`), so it can be used to
/// normalise an unordered pair of directions. [`Direction::ALL`] keeps its own order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    /// This direction's position in declaration order (and so in `Ord`): `Up` 0, `Right` 1,
    /// `Down` 2, `Left` 3. Handy for indexing a `[T; 4]` by side.
    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Every direction, in the same clockwise order as the variants and `Ord`.
    pub const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Right,
        Direction::Down,
        Direction::Left,
    ];

    /// The direction pointing the other way: `Up` <-> `Down`, `Left` <-> `Right`.
    #[must_use]
    pub const fn opposite(self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

/// Compass-point synonyms for [`Direction`]
pub mod compass {
    pub use super::Direction::{Down as South, Left as West, Right as East, Up as North};
}

/// Single-letter synonyms for [`Direction`]
pub mod rdlu {
    pub use super::Direction::{Down as D, Left as L, Right as R, Up as U};
}

impl<T: SignedCoordinate> Add<Direction> for Point<T> {
    type Output = Self;

    fn add(self, direction: Direction) -> Self {
        match direction {
            Direction::Up => Self::new(self.x, self.y - T::ONE),
            Direction::Down => Self::new(self.x, self.y + T::ONE),
            Direction::Left => Self::new(self.x - T::ONE, self.y),
            Direction::Right => Self::new(self.x + T::ONE, self.y),
        }
    }
}

impl<T: SignedCoordinate> Mul<T> for Direction {
    type Output = Point<T>;

    fn mul(self, amount: T) -> Point<T> {
        match self {
            Direction::Up => Point::new(T::ZERO, T::ZERO - amount),
            Direction::Down => Point::new(T::ZERO, amount),
            Direction::Left => Point::new(T::ZERO - amount, T::ZERO),
            Direction::Right => Point::new(amount, T::ZERO),
        }
    }
}

impl<T: SignedCoordinate> Sub<Direction> for Point<T> {
    type Output = Self;

    fn sub(self, direction: Direction) -> Self {
        match direction {
            Direction::Up => self + Direction::Down,
            Direction::Down => self + Direction::Up,
            Direction::Left => self + Direction::Right,
            Direction::Right => self + Direction::Left,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn up_decreases_y() {
        assert_eq!(Point::new(3, 3) + Direction::Up, Point::new(3, 2));
        assert_eq!(Point::new(3, 3) + Direction::Down, Point::new(3, 4));
        assert_eq!(Point::new(3, 3) + Direction::Left, Point::new(2, 3));
        assert_eq!(Point::new(3, 3) + Direction::Right, Point::new(4, 3));
    }

    #[test]
    fn sub_undoes_add() {
        let start = Point::new(-2, 7);
        for direction in Direction::ALL {
            assert_eq!((start + direction) - direction, start);
        }
    }

    #[test]
    fn all_is_in_declaration_order() {
        let mut sorted = Direction::ALL;
        sorted.sort();

        assert_eq!(sorted, Direction::ALL);
        assert_eq!(Direction::ALL.map(Direction::index), [0, 1, 2, 3]);
    }

    #[test]
    fn opposite_steps_back_and_is_its_own_inverse() {
        let start = Point::new(-2, 7);
        for direction in Direction::ALL {
            assert_ne!(direction.opposite(), direction);
            assert_eq!(direction.opposite().opposite(), direction);
            assert_eq!(start + direction + direction.opposite(), start);
        }
    }

    #[test]
    fn neighbors_are_the_four_steps_in_order() {
        assert_eq!(
            Point::new(0, 0).neighbors(),
            [
                Point::new(0, -1),
                Point::new(1, 0),
                Point::new(0, 1),
                Point::new(-1, 0),
            ]
        );
    }

    #[test]
    fn manhattan_distance_is_symmetric_and_handles_negatives() {
        let a = Point::new(-3, 4);
        let b = Point::new(2, -1);
        assert_eq!(a.manhattan_distance(b), 10_u32);
        assert_eq!(b.manhattan_distance(a), 10_u32);
        assert_eq!(a.manhattan_distance(a), 0_u32);
    }

    #[test]
    fn points_order_by_x_then_y() {
        assert!(Point::new(1, 9) < Point::new(2, 0));
        assert!(Point::new(1, 1) < Point::new(1, 2));
    }

    #[test]
    fn every_coordinate_type_has_a_distance() {
        assert_eq!(
            Point::<usize>::new(1, 5).manhattan_distance(Point::new(4, 0)),
            8_usize
        );
        assert_eq!(
            Point::<u64>::new(0, 0).manhattan_distance(Point::new(2, 3)),
            5_u64
        );
        assert_eq!(
            Point::<i64>::new(-1, -1).manhattan_distance(Point::new(1, 1)),
            4_u64
        );
        assert_eq!(
            Point::<isize>::new(-1, 0).manhattan_distance(Point::new(1, 0)),
            2_usize
        );
    }

    #[test]
    fn signed_coordinates_can_step_off_the_origin() {
        assert_eq!(Point::<isize>::new(0, 0) + Direction::Up, Point::new(0, -1));
        assert_eq!(Point::<i64>::new(0, 0) + Direction::Left, Point::new(-1, 0));
    }

    #[test]
    fn points_add_and_subtract_as_vectors() {
        assert_eq!(Point::new(1, 2) + Point::new(10, 20), Point::new(11, 22));
        assert_eq!(Point::<u64>::new(5, 7) - Point::new(1, 2), Point::new(4, 5));
    }

    #[test]
    fn direction_times_amount_is_a_displacement() {
        assert_eq!(Direction::Up * 3, Point::new(0, -3));
        assert_eq!(Direction::Down * 3, Point::new(0, 3));
        assert_eq!(Direction::Left * 3, Point::new(-3, 0));
        assert_eq!(Direction::Right * 5_i64, Point::new(5, 0));
        assert_eq!(Direction::Right * 0, Point::new(0, 0));
    }

    #[test]
    fn synonyms_are_the_same_variants() {
        use compass::{East, North, South, West};
        use rdlu::{D, L, R, U};

        assert_eq!(
            [North, South, West, East],
            [
                Direction::Up,
                Direction::Down,
                Direction::Left,
                Direction::Right
            ]
        );
        assert_eq!([U, D, L, R], [North, South, West, East]);
    }
}
