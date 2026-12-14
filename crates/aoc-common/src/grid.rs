//! A rectangular grid stored row by row in one flat `Vec`.
//!
//! One `Vec<T>` is a single allocation and keeps neighboring cells next to each other in memory,
//! unlike a `Vec<Vec<T>>`. Positions are [`Point<isize>`], so stepping off the top or left edge
//! (a negative coordinate) is representable and simply reads as "outside the grid".

use anyhow::{Result, ensure};

use crate::geometry::{Direction, Point};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<T> {
    width: usize,
    height: usize,
    cells: Vec<T>,
}

impl<T> Grid<T> {
    /// # Errors
    /// Returns an error if `cells` doesn't hold exactly `width * height` items.
    pub fn new(width: usize, height: usize, cells: Vec<T>) -> Result<Self> {
        ensure!(
            cells.len() == width * height,
            "{} cells don't fill a {width}x{height} grid",
            cells.len()
        );
        Ok(Self {
            width,
            height,
            cells,
        })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// Every cell in row-major order.
    pub fn cells(&self) -> &[T] {
        &self.cells
    }

    /// The flat index of `position`, or `None` when it is outside the grid.
    pub fn index(&self, position: Point<isize>) -> Option<usize> {
        let x = usize::try_from(position.x)
            .ok()
            .filter(|&x| x < self.width)?;
        let y = usize::try_from(position.y)
            .ok()
            .filter(|&y| y < self.height)?;
        Some(y * self.width + x)
    }

    pub fn get(&self, position: Point<isize>) -> Option<&T> {
        self.index(position).map(|index| &self.cells[index])
    }

    /// The middle cell of one side. For an even length the later of the two middle cells.
    #[must_use]
    pub fn side_midpoint(&self, side: Direction) -> Point<isize> {
        let (width, height) = (self.width as isize, self.height as isize);
        match side {
            Direction::Up => Point::new(width / 2, 0),
            Direction::Right => Point::new(width - 1, height / 2),
            Direction::Down => Point::new(width / 2, height - 1),
            Direction::Left => Point::new(0, height / 2),
        }
    }

    /// Row `y`, from left to right.
    ///
    /// # Panics
    /// Panics if `y` is outside the grid.
    pub fn row(&self, y: usize) -> &[T] {
        &self.cells[y * self.width..][..self.width]
    }

    /// The rows from top to bottom.
    pub fn rows(&self) -> impl Iterator<Item = &[T]> {
        // `chunks_exact` panics on a chunk size of 0. A zero-width grid has no cells, so any
        // non-zero size yields no rows, which is the right answer.
        self.cells.chunks_exact(self.width.max(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ```text
    /// a b c
    /// d e f
    /// ```
    fn sample() -> Grid<char> {
        Grid::new(3, 2, "abcdef".chars().collect()).unwrap()
    }

    #[test]
    fn new_rejects_a_mismatched_cell_count() {
        assert!(Grid::new(3, 2, vec![0; 5]).is_err());
        assert!(Grid::new(3, 2, vec![0; 7]).is_err());
        assert!(Grid::new(3, 2, vec![0; 6]).is_ok());
    }

    #[test]
    fn size_and_cells() {
        let grid = sample();

        assert_eq!((grid.width(), grid.height()), (3, 2));
        assert_eq!(grid.cells(), ['a', 'b', 'c', 'd', 'e', 'f']);
    }

    #[test]
    fn get_reads_x_across_and_y_down() {
        let grid = sample();

        assert_eq!(grid.get(Point::new(0, 0)), Some(&'a'));
        assert_eq!(grid.get(Point::new(2, 0)), Some(&'c'));
        assert_eq!(grid.get(Point::new(0, 1)), Some(&'d'));
        assert_eq!(grid.get(Point::new(2, 1)), Some(&'f'));
    }

    #[test]
    fn get_is_none_outside_the_grid() {
        let grid = sample();

        assert_eq!(grid.get(Point::new(-1, 0)), None);
        assert_eq!(grid.get(Point::new(0, -1)), None);
        assert_eq!(grid.get(Point::new(3, 0)), None);
        assert_eq!(grid.get(Point::new(0, 2)), None);
    }

    #[test]
    fn index_is_row_major() {
        let grid = sample();

        assert_eq!(grid.index(Point::new(1, 1)), Some(4));
        assert_eq!(grid.index(Point::new(3, 1)), None);
    }

    #[test]
    fn side_midpoints_of_an_odd_grid() {
        let grid = Grid::new(5, 3, vec![0; 15]).unwrap();

        let midpoints = [
            Direction::Up,
            Direction::Right,
            Direction::Down,
            Direction::Left,
        ]
        .map(|side| grid.side_midpoint(side));

        assert_eq!(
            midpoints,
            [
                Point::new(2, 0),
                Point::new(4, 1),
                Point::new(2, 2),
                Point::new(0, 1)
            ]
        );
    }

    #[test]
    fn side_midpoints_stay_inside_the_grid() {
        let single = Grid::new(1, 1, vec![0]).unwrap();
        let even = Grid::new(4, 2, vec![0; 8]).unwrap();

        for side in Direction::ALL {
            assert_eq!(single.side_midpoint(side), Point::new(0, 0));
            assert!(even.get(even.side_midpoint(side)).is_some());
        }
        assert_eq!(even.side_midpoint(Direction::Up), Point::new(2, 0));
    }

    #[test]
    fn row_and_rows_agree() {
        let grid = sample();

        assert_eq!(grid.row(0), ['a', 'b', 'c']);
        assert_eq!(grid.row(1), ['d', 'e', 'f']);
        let rows: Vec<&[char]> = grid.rows().collect();
        assert_eq!(rows, [grid.row(0), grid.row(1)]);
    }

    #[test]
    #[should_panic(expected = "range")]
    fn row_panics_outside_the_grid() {
        let _ = sample().row(2);
    }

    #[test]
    fn an_empty_grid_has_no_rows_or_cells() {
        let grid = Grid::<u8>::new(0, 0, Vec::new()).unwrap();

        assert_eq!(grid.rows().count(), 0);
        assert_eq!(grid.get(Point::new(0, 0)), None);
    }
}
