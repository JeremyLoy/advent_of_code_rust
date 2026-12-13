use anyhow::{Context, Result, bail, ensure};
use aoc_common::day::Day;
use aoc_common::geometry::Direction;
use std::collections::VecDeque;

/// Signed, so that stepping off the top or left edge is representable (and then rejected
/// by the bounds check) instead of underflowing.
pub type Point = aoc_common::geometry::Point<isize>;

/// The pieces of trace: `-`, `|`, `F`, `J`, `L` and `7`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trace {
    /// `-`
    Horizontal,
    /// `|`
    Vertical,
    /// `F`
    F,
    /// `J`
    J,
    /// `L`
    L,
    /// `7`
    Seven,
}

impl Trace {
    /// Every kind of trace, handy for trying each candidate in turn.
    pub const ALL: [Trace; 6] = [
        Trace::Horizontal,
        Trace::Vertical,
        Trace::F,
        Trace::J,
        Trace::L,
        Trace::Seven,
    ];

    /// The trace with exactly these four sides, or `None` if the sides aren't all known or
    /// match no trace. The inverse of [`CellLinks::of`].
    pub fn from_links(links: CellLinks) -> Option<Self> {
        use Link::{Connected, Cut};

        // Sides in the order (up, left, right, down), as in `CellLinks::of`.
        match (links.up, links.left, links.right, links.down) {
            (Connected, Cut, Cut, Connected) => Some(Trace::Vertical),
            (Cut, Connected, Connected, Cut) => Some(Trace::Horizontal),
            (Cut, Cut, Connected, Connected) => Some(Trace::F),
            (Cut, Connected, Cut, Connected) => Some(Trace::Seven),
            (Connected, Cut, Connected, Cut) => Some(Trace::L),
            (Connected, Connected, Cut, Cut) => Some(Trace::J),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    /// `#`
    Obstruction,
    Trace(Trace),
    /// `.`
    Unknown,
}

impl Tile {
    fn base_print_time(self) -> usize {
        match self {
            Tile::Obstruction | Tile::Unknown => 0,
            Tile::Trace(Trace::Vertical) => 2,
            Tile::Trace(Trace::Horizontal) => 3,
            Tile::Trace(Trace::F) => 5,
            Tile::Trace(Trace::Seven) => 7,
            Tile::Trace(Trace::L) => 11,
            Tile::Trace(Trace::J) => 13,
        }
    }
}

impl TryFrom<char> for Tile {
    type Error = anyhow::Error;

    fn try_from(glyph: char) -> Result<Self> {
        Ok(match glyph {
            '#' => Tile::Obstruction,
            '.' => Tile::Unknown,
            '-' => Tile::Trace(Trace::Horizontal),
            '|' => Tile::Trace(Trace::Vertical),
            'F' => Tile::Trace(Trace::F),
            'J' => Tile::Trace(Trace::J),
            'L' => Tile::Trace(Trace::L),
            '7' => Tile::Trace(Trace::Seven),
            other => bail!("unrecognized tile {other:?}"),
        })
    }
}

/// A rectangular grid of tiles, stored row by row in one flat `Vec`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid {
    width: usize,
    height: usize,
    tiles: Vec<Tile>,
}

impl Grid {
    /// # Errors
    /// Returns an error for an unrecognized glyph or rows of differing lengths.
    pub fn parse(input: &str) -> Result<Self> {
        let mut tiles = Vec::new();
        let mut width = 0;
        let mut height = 0;

        for (y, line) in input.lines().enumerate() {
            let row_start = tiles.len();
            for (x, glyph) in line.chars().enumerate() {
                let tile =
                    Tile::try_from(glyph).with_context(|| format!("at row {y}, column {x}"))?;
                tiles.push(tile);
            }

            let row_width = tiles.len() - row_start;
            if y == 0 {
                width = row_width;
            } else {
                ensure!(
                    row_width == width,
                    "row {y} has {row_width} tiles, expected {width}"
                );
            }
            height += 1;
        }

        Ok(Self {
            width,
            height,
            tiles,
        })
    }

    /// The flat index of `position`, or `None` when it is outside the grid.
    fn index(&self, position: Point) -> Option<usize> {
        let x = usize::try_from(position.x)
            .ok()
            .filter(|&x| x < self.width)?;
        let y = usize::try_from(position.y)
            .ok()
            .filter(|&y| y < self.height)?;
        Some(y * self.width + x)
    }

    /// The rows from top to bottom, each a slice of tiles from left to right.
    ///
    /// `grid.rows().enumerate()` gives `(y, row)`, and `row.iter().enumerate()` gives
    /// `(x, tile)`. Use [`Self::cells`] to get both at once.
    pub fn rows(&self) -> impl Iterator<Item = &[Tile]> {
        // `chunks_exact` panics on a chunk size of 0. A zero-width grid has no tiles, so
        // any non-zero size yields no rows, which is the right answer.
        self.tiles.chunks_exact(self.width.max(1))
    }

    /// Every tile with its position, in row-major order (left to right, top to bottom).
    pub fn cells(&self) -> impl Iterator<Item = (Point, Tile)> {
        self.rows().enumerate().flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .map(move |(x, &tile)| (Point::new(x as isize, y as isize), tile))
        })
    }

    /// Like [`Self::cells`], but each tile can be modified in place.
    pub fn cells_mut(&mut self) -> impl Iterator<Item = (Point, &mut Tile)> {
        self.tiles
            .chunks_exact_mut(self.width.max(1))
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter_mut()
                    .enumerate()
                    .map(move |(x, tile)| (Point::new(x as isize, y as isize), tile))
            })
    }

    pub fn tile(&self, position: Point) -> Option<Tile> {
        self.index(position).map(|index| self.tiles[index])
    }

    pub fn tile_mut(&mut self, position: Point) -> Option<&mut Tile> {
        self.index(position).map(|index| &mut self.tiles[index])
    }

    fn get_unknown_work_queue(&self) -> VecDeque<Point> {
        let queue: VecDeque<Point> = self
            .cells()
            .filter(|&(_, tile)| tile == Tile::Unknown)
            .map(|(position, _)| position)
            .collect();
        queue
    }

    /// The total time to print every tile.
    pub fn print_time(&self) -> usize {
        self.cells()
            .map(|(Point { x, y }, tile)| {
                tile.base_print_time() * (1 + y.cast_unsigned() + (1_000 * x.cast_unsigned()))
            })
            .sum()
    }
}

/// The state of one side shared by two cells (or by a cell and the outside of the grid).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link {
    Connected,
    Cut,
    Unknown,
}

/// The four links around one cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellLinks {
    pub up: Link,
    pub left: Link,
    pub right: Link,
    pub down: Link,
}

impl CellLinks {
    pub fn side(self, direction: Direction) -> Link {
        match direction {
            Direction::Up => self.up,
            Direction::Down => self.down,
            Direction::Left => self.left,
            Direction::Right => self.right,
        }
    }

    /// How many of the four sides are `link`.
    pub fn count(self, link: Link) -> usize {
        Direction::ALL
            .into_iter()
            .filter(|&direction| self.side(direction) == link)
            .count()
    }

    pub fn is_complete(self) -> bool {
        Direction::ALL
            .into_iter()
            .all(|direction| self.side(direction) != Link::Unknown)
    }

    #[must_use]
    pub fn with_unknowns_as(mut self, link: Link) -> Self {
        if self.up == Link::Unknown {
            self.up = link;
        }
        if self.down == Link::Unknown {
            self.down = link;
        }
        if self.right == Link::Unknown {
            self.right = link;
        }
        if self.left == Link::Unknown {
            self.left = link;
        }
        self
    }

    /// The links a known tile implies, or `None` for [`Tile::Unknown`].
    pub fn of(tile: Tile) -> Option<Self> {
        use Link::{Connected, Cut};

        let (up, left, right, down) = match tile {
            Tile::Unknown => return None,
            Tile::Obstruction => (Cut, Cut, Cut, Cut),
            Tile::Trace(Trace::Vertical) => (Connected, Cut, Cut, Connected),
            Tile::Trace(Trace::Horizontal) => (Cut, Connected, Connected, Cut),
            Tile::Trace(Trace::F) => (Cut, Cut, Connected, Connected),
            Tile::Trace(Trace::Seven) => (Cut, Connected, Cut, Connected),
            Tile::Trace(Trace::L) => (Connected, Cut, Connected, Cut),
            Tile::Trace(Trace::J) => (Connected, Connected, Cut, Cut),
        };
        Some(Self {
            up,
            left,
            right,
            down,
        })
    }
}

#[derive(Debug, Clone, Copy)]
enum Axis {
    Horizontal,
    Vertical,
}

/// Every side in a grid, each stored once, including the outer border.
///
/// `horizontal` holds the sides between a cell and the one to its right: `height` rows of
/// `width + 1`. `vertical` holds the sides between a cell and the one below it:
/// `height + 1` rows of `width`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Links {
    width: usize,
    height: usize,
    horizontal: Vec<Link>,
    vertical: Vec<Link>,
}

impl Links {
    /// Border links start [`Link::Cut`], everything else [`Link::Unknown`]; then every
    /// known tile sets its own four links.
    ///
    /// # Errors
    /// Returns an error if two adjacent tiles disagree about the side between them.
    pub fn from_grid(grid: &Grid) -> Result<Self> {
        let (width, height) = (grid.width, grid.height);
        let mut links = Self {
            width,
            height,
            horizontal: vec![Link::Unknown; (width + 1) * height],
            vertical: vec![Link::Unknown; width * (height + 1)],
        };

        for y in 0..height {
            links.horizontal[y * (width + 1)] = Link::Cut;
            links.horizontal[y * (width + 1) + width] = Link::Cut;
        }
        for x in 0..width {
            links.vertical[x] = Link::Cut;
            links.vertical[height * width + x] = Link::Cut;
        }

        for (cell, tile) in grid.cells() {
            if let Some(implied) = CellLinks::of(tile) {
                for direction in Direction::ALL {
                    links
                        .set(cell, direction, implied.side(direction))
                        .with_context(|| format!("seeding {tile:?} at {cell:?}"))?;
                }
            }
        }

        Ok(links)
    }

    /// Whether `cell` is inside the grid.
    pub fn contains(&self, cell: Point) -> bool {
        usize::try_from(cell.x).is_ok_and(|x| x < self.width)
            && usize::try_from(cell.y).is_ok_and(|y| y < self.height)
    }

    /// Applies [`deduce_cell`] until nothing changes, starting from `seeds`. Whenever a link
    /// changes, the cell on its other side is queued too, since its count just changed.
    ///
    /// Works on `self` alone, so it can run on a clone without touching the grid.
    ///
    /// # Errors
    /// Returns an error on a contradiction.
    pub fn propagate(&mut self, seeds: impl IntoIterator<Item = Point>) -> Result<()> {
        let mut queue: VecDeque<Point> = seeds.into_iter().collect();

        while let Some(cell) = queue.pop_front() {
            let current = self.cell(cell);
            if current.is_complete() {
                continue;
            }
            let Some(forced) = deduce_cell(current) else {
                continue;
            };

            for direction in Direction::ALL {
                if self.set(cell, direction, forced.side(direction))? {
                    let other = cell + direction;
                    if self.contains(other) {
                        queue.push_back(other);
                    }
                }
            }
        }

        Ok(())
    }

    /// Which `Vec`, and where in it, holds `cell`'s side in `direction`. `cell` must be in
    /// the grid.
    fn index(&self, cell: Point, direction: Direction) -> (Axis, usize) {
        let (x, y) = (cell.x as usize, cell.y as usize);
        match direction {
            Direction::Up => (Axis::Vertical, y * self.width + x),
            Direction::Down => (Axis::Vertical, (y + 1) * self.width + x),
            Direction::Left => (Axis::Horizontal, y * (self.width + 1) + x),
            Direction::Right => (Axis::Horizontal, y * (self.width + 1) + x + 1),
        }
    }

    /// The storage for one side, with no checks. [`Self::set`] is the checked way in;
    /// this is for probes that write a side and then put it back.
    fn slot_mut(&mut self, cell: Point, direction: Direction) -> &mut Link {
        match self.index(cell, direction) {
            (Axis::Horizontal, index) => &mut self.horizontal[index],
            (Axis::Vertical, index) => &mut self.vertical[index],
        }
    }

    pub fn get(&self, cell: Point, direction: Direction) -> Link {
        match self.index(cell, direction) {
            (Axis::Horizontal, index) => self.horizontal[index],
            (Axis::Vertical, index) => self.vertical[index],
        }
    }

    pub fn cell(&self, cell: Point) -> CellLinks {
        CellLinks {
            up: self.get(cell, Direction::Up),
            left: self.get(cell, Direction::Left),
            right: self.get(cell, Direction::Right),
            down: self.get(cell, Direction::Down),
        }
    }

    /// Sets one side. Returns whether it changed (`false` if it already had that value).
    ///
    /// # Errors
    /// Returns an error on a contradiction (`Connected` over `Cut` or the reverse), or on
    /// an attempt to set a known side back to `Unknown`.
    pub fn set(&mut self, cell: Point, direction: Direction, value: Link) -> Result<bool> {
        let slot = self.slot_mut(cell, direction);
        match (*slot, value) {
            (old, new) if old == new => Ok(false),
            (Link::Unknown, new) => {
                *slot = new;
                Ok(true)
            }
            (old, Link::Unknown) => bail!("{cell:?} {direction:?} is {old:?}, can't unset it"),
            (old, new) => bail!("contradiction at {cell:?} {direction:?}: {old:?} vs {new:?}"),
        }
    }

    /// The trace whose links exactly match `cell`'s, or `None` while any are unknown.
    ///
    /// # Errors
    /// Returns an error if all four are known but no trace has that shape.
    pub fn trace_at(&self, cell: Point) -> Result<Option<Trace>> {
        let links = self.cell(cell);
        if !links.is_complete() {
            return Ok(None);
        }
        Trace::from_links(links)
            .map(Some)
            .with_context(|| format!("{cell:?} has links {links:?}, which is no trace"))
    }

    /// Turns every unknown tile whose links are all known into its trace.
    ///
    /// # Errors
    /// Returns an error if a cell's known links match no trace.
    pub fn write_tiles(&self, grid: &mut Grid) -> Result<()> {
        for (cell, tile) in grid.cells_mut() {
            if *tile == Tile::Unknown
                && let Some(trace) = self.trace_at(cell)?
            {
                *tile = Tile::Trace(trace);
            }
        }
        Ok(())
    }
}

/// The links a trace cell must have, given the ones it has so far, or `None` if nothing
/// new can be told yet.
fn deduce_cell(links: CellLinks) -> Option<CellLinks> {
    let connected_count = Direction::ALL
        .into_iter()
        .filter(|&direction| links.side(direction) == Link::Connected)
        .count();
    let unknown_count = Direction::ALL
        .into_iter()
        .filter(|&direction| links.side(direction) == Link::Unknown)
        .count();

    if connected_count == 2 {
        Some(links.with_unknowns_as(Link::Cut))
    } else if unknown_count + connected_count == 2 {
        Some(links.with_unknowns_as(Link::Connected))
    } else {
        None
    }
}

impl Grid {
    /// Deduces unknown tiles: seed links from the tiles, propagate with a worklist, then
    /// write decided tiles back. Tiles that can't be determined stay unknown.
    ///
    /// # Errors
    /// Returns an error on a contradiction, which means a rule fired when it shouldn't.
    pub fn deduce_all(&mut self) -> Result<()> {
        let mut links = Links::from_grid(self)?;
        links.propagate(self.get_unknown_work_queue())?;
        links.write_tiles(self)
    }

    /// Fills in the remaining tiles so the grid forms a full circuit, by probing: try every
    /// trace on every unknown tile, and commit a tile when exactly one trace survives the
    /// checks in [`Links::survives`]. No propagation; passes repeat until one changes
    /// nothing.
    ///
    /// Expects a grid that [`Self::deduce_all`] has already run on.
    ///
    /// # Errors
    /// Returns an error if no trace fits a tile, or if a pass makes no progress while
    /// tiles are still undecided (the probe was too weak).
    pub fn build_circuit(&mut self) -> Result<()> {
        let mut links = Links::from_grid(self)?;
        let mut pieces = links.pieces();
        let trace_cells = self
            .cells()
            .filter(|&(_, tile)| tile != Tile::Obstruction)
            .count();
        let mut undecided: Vec<Point> = self
            .cells()
            .map(|(cell, _)| cell)
            .filter(|&cell| !links.cell(cell).is_complete())
            .collect();

        let mut passes = 0;
        while !undecided.is_empty() {
            passes += 1;
            let before = undecided.len();

            for &cell in &undecided {
                let (first, second) = {
                    let mut survivors = Trace::ALL
                        .into_iter()
                        .filter_map(|trace| CellLinks::of(Tile::Trace(trace)))
                        .filter(|&candidate| {
                            links.survives(cell, candidate, &mut pieces, trace_cells)
                        });
                    (survivors.next(), survivors.next())
                };

                match (first, second) {
                    (None, _) => bail!("no trace fits at {cell:?} (pass {passes})"),
                    (Some(only), None) => links.commit(cell, only, &mut pieces)?,
                    (Some(_), Some(_)) => {}
                }
            }

            undecided.retain(|&cell| !links.cell(cell).is_complete());
            ensure!(
                undecided.len() < before,
                "probing stalled after {passes} passes with {} tiles undecided",
                undecided.len()
            );
        }

        links.write_tiles(self)
    }
}

/// Union-find (a disjoint-set forest) over `0..n`: which items are in the same group.
/// `find` uses path halving and `union` joins by size, so both are near-constant time.
#[derive(Debug, Clone)]
struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    /// The representative of `item`'s group.
    fn find(&mut self, mut item: usize) -> usize {
        while self.parent[item] != item {
            self.parent[item] = self.parent[self.parent[item]];
            item = self.parent[item];
        }
        item
    }

    /// How many items are in the group whose representative is `root`.
    fn size_of_root(&self, root: usize) -> usize {
        self.size[root]
    }

    /// Joins the groups of `a` and `b`. Returns `false` if they were already one group.
    fn union(&mut self, a: usize, b: usize) -> bool {
        let (mut a, mut b) = (self.find(a), self.find(b));
        if a == b {
            return false;
        }
        if self.size[a] < self.size[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.parent[b] = a;
        self.size[a] += self.size[b];
        true
    }
}

impl Links {
    /// Position of `cell` in a row-by-row numbering of the grid's cells.
    fn cell_index(&self, cell: Point) -> usize {
        cell.y as usize * self.width + cell.x as usize
    }

    /// Groups cells into path pieces: two cells share a group when connected links join
    /// them.
    fn pieces(&self) -> UnionFind {
        let mut pieces = UnionFind::new(self.width * self.height);
        for y in 0..self.height {
            for x in 0..self.width {
                let cell = Point::new(x as isize, y as isize);
                for direction in [Direction::Right, Direction::Down] {
                    let other = cell + direction;
                    if self.get(cell, direction) == Link::Connected && self.contains(other) {
                        pieces.union(self.cell_index(cell), self.cell_index(other));
                    }
                }
            }
        }
        pieces
    }

    /// Sets all four of `cell`'s sides to `chosen`, and joins `cell`'s piece to every
    /// neighbor it now connects to.
    ///
    /// # Errors
    /// Returns an error if `chosen` disagrees with a side that's already known.
    fn commit(&mut self, cell: Point, chosen: CellLinks, pieces: &mut UnionFind) -> Result<()> {
        for direction in Direction::ALL {
            self.set(cell, direction, chosen.side(direction))?;
            if chosen.side(direction) == Link::Connected {
                pieces.union(self.cell_index(cell), self.cell_index(cell + direction));
            }
        }
        Ok(())
    }

    /// Whether `candidate` could go on `cell`: it must agree with the sides already known,
    /// and:
    /// - every neighbor it touches can still have exactly 2 connected sides, and
    /// - it doesn't close a loop, unless that loop is the whole circuit (all
    ///   `trace_cells`).
    ///
    /// For the neighbor check the sides are written in place and put back before
    /// returning. The loop check only asks `pieces`; nothing is joined.
    fn survives(
        &mut self,
        cell: Point,
        candidate: CellLinks,
        pieces: &mut UnionFind,
        trace_cells: usize,
    ) -> bool {
        let current = self.cell(cell);
        let agrees = Direction::ALL.into_iter().all(|direction| {
            let known = current.side(direction);
            known == Link::Unknown || known == candidate.side(direction)
        });
        if !agrees {
            return false;
        }

        let newly_set = Direction::ALL
            .into_iter()
            .filter(|&direction| current.side(direction) == Link::Unknown);

        for direction in newly_set.clone() {
            *self.slot_mut(cell, direction) = candidate.side(direction);
        }
        let neighbors_ok = newly_set.clone().all(|direction| {
            let neighbor = self.cell(cell + direction);
            let connected = neighbor.count(Link::Connected);
            connected <= 2 && connected + neighbor.count(Link::Unknown) >= 2
        });
        for direction in newly_set {
            *self.slot_mut(cell, direction) = Link::Unknown;
        }

        neighbors_ok && !self.closes_early_loop(cell, current, candidate, pieces, trace_cells)
    }

    /// Whether the links `candidate` would newly connect join a piece to itself (closing a
    /// loop) before every trace cell is in it.
    ///
    /// Each new connection joins `cell`'s piece to a neighbor's. It closes a loop when that
    /// neighbor's piece is one already joined: `cell`'s own, or the other new neighbor's.
    fn closes_early_loop(
        &self,
        cell: Point,
        current: CellLinks,
        candidate: CellLinks,
        pieces: &mut UnionFind,
        trace_cells: usize,
    ) -> bool {
        // `cell`'s piece, then at most two more (a trace has two connected sides).
        let mut joined = [pieces.find(self.cell_index(cell)); 3];
        let mut joined_count = 1;
        let mut loop_size = pieces.size_of_root(joined[0]);
        let mut closes = false;

        for direction in Direction::ALL {
            if current.side(direction) != Link::Unknown
                || candidate.side(direction) != Link::Connected
            {
                continue;
            }
            let root = pieces.find(self.cell_index(cell + direction));
            if joined[..joined_count].contains(&root) {
                closes = true;
            } else {
                joined[joined_count] = root;
                joined_count += 1;
                loop_size += pieces.size_of_root(root);
            }
        }

        closes && loop_size != trace_cells
    }
}

pub struct Solution;

impl Day for Solution {
    type Parsed = Grid;

    fn parse(input: &str) -> Result<Self::Parsed> {
        Grid::parse(input)
    }

    fn part1(grid: &Self::Parsed) -> Result<String> {
        let mut grid = grid.clone();
        grid.deduce_all()?;
        Ok(grid.print_time().to_string())
    }

    fn part2(grid: &Self::Parsed) -> Result<String> {
        let mut grid = grid.clone();
        grid.deduce_all()?;
        grid.build_circuit()?;
        Ok(grid.print_time().to_string())
    }

    // Part 2 unlocks once part 1 is accepted. Until you add a `part2` here, the trait's
    // default returns an error, so the `test_2*` tests below fail.
}

#[cfg(test)]
mod tests {
    use aoc_common::input;

    use super::*;

    const SMALL: &str = "\
F-7
|#|
L-J
";

    const UNDEDUCED: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

    const DEDUCED: &str = "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
";

    #[test]
    fn print_time_of_small_grid() {
        let grid = Grid::parse(SMALL).unwrap();

        assert_eq!(grid.print_time(), 50_104);
    }

    #[test]
    fn deduce_all_fills_in_the_undeduced_grid() {
        let mut grid = Grid::parse(UNDEDUCED).unwrap();

        grid.deduce_all().unwrap();

        assert_eq!(grid, Grid::parse(DEDUCED).unwrap());
    }

    #[test]
    fn print_time_of_deduced_grid() {
        let mut grid = Grid::parse(UNDEDUCED).unwrap();

        grid.deduce_all().unwrap();

        assert_eq!(grid.print_time(), 1_853_455);
    }

    const UNBUILT_SMALL: &str = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
";

    const BUILT_SMALL: &str = "\
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ
";

    // Built from `DEDUCED`.
    const BUILT_LARGE: &str = "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J
";

    #[test]
    fn build_circuit_completes_the_small_grid() {
        let mut grid = Grid::parse(UNBUILT_SMALL).unwrap();
        grid.deduce_all().unwrap();

        grid.build_circuit().unwrap();

        assert_eq!(grid, Grid::parse(BUILT_SMALL).unwrap());
    }

    #[test]
    fn print_time_of_built_small_grid() {
        let mut grid = Grid::parse(UNBUILT_SMALL).unwrap();
        grid.deduce_all().unwrap();

        grid.build_circuit().unwrap();

        assert_eq!(grid.print_time(), 662_985);
    }

    #[test]
    fn build_circuit_completes_the_deduced_grid() {
        let mut grid = Grid::parse(DEDUCED).unwrap();

        grid.build_circuit().unwrap();

        assert_eq!(grid, Grid::parse(BUILT_LARGE).unwrap());
    }

    #[test]
    fn print_time_of_built_large_grid() {
        let mut grid = Grid::parse(DEDUCED).unwrap();

        grid.build_circuit().unwrap();

        assert_eq!(grid.print_time(), 2_663_193);
    }

    #[test]
    fn link_sides_are_shared_between_neighbors() {
        let grid = Grid::parse("...\n...\n").unwrap();
        let links = Links::from_grid(&grid).unwrap();

        for (cell, _) in grid.cells() {
            for (direction, opposite) in [
                (Direction::Right, Direction::Left),
                (Direction::Down, Direction::Up),
            ] {
                let other = cell + direction;
                if grid.tile(other).is_some() {
                    let (axis, index) = links.index(cell, direction);
                    let (other_axis, other_index) = links.index(other, opposite);
                    assert_eq!(index, other_index, "{cell:?} {direction:?}");
                    assert_eq!(format!("{axis:?}"), format!("{other_axis:?}"));
                }
            }
        }
    }

    #[test]
    fn border_links_start_cut_and_inner_links_unknown() {
        let grid = Grid::parse("...\n...\n").unwrap();
        let links = Links::from_grid(&grid).unwrap();

        assert_eq!(
            links.cell(Point::new(0, 0)),
            CellLinks {
                up: Link::Cut,
                left: Link::Cut,
                right: Link::Unknown,
                down: Link::Unknown,
            }
        );
        assert_eq!(
            links.cell(Point::new(1, 1)),
            CellLinks {
                up: Link::Unknown,
                left: Link::Unknown,
                right: Link::Unknown,
                down: Link::Cut,
            }
        );
    }

    #[test]
    fn known_tiles_seed_their_links() {
        let grid = Grid::parse("F7\nLJ\n").unwrap();
        let links = Links::from_grid(&grid).unwrap();

        assert_eq!(
            links.get(Point::new(0, 0), Direction::Right),
            Link::Connected
        );
        assert_eq!(
            links.get(Point::new(0, 0), Direction::Down),
            Link::Connected
        );
        assert_eq!(links.trace_at(Point::new(1, 1)).unwrap(), Some(Trace::J));
    }

    #[test]
    fn adjacent_tiles_that_disagree_are_a_contradiction() {
        // `-` opens to its right, `|` is closed on its left.
        let grid = Grid::parse("-|\n").unwrap();

        assert!(Links::from_grid(&grid).is_err());
    }

    #[test]
    fn set_reports_changes_and_rejects_contradictions() {
        let grid = Grid::parse("..\n").unwrap();
        let mut links = Links::from_grid(&grid).unwrap();
        let cell = Point::new(0, 0);

        assert!(links.set(cell, Direction::Right, Link::Connected).unwrap());
        assert!(!links.set(cell, Direction::Right, Link::Connected).unwrap());
        assert_eq!(
            links.get(Point::new(1, 0), Direction::Left),
            Link::Connected
        );
        assert!(links.set(cell, Direction::Right, Link::Cut).is_err());
        assert!(links.set(cell, Direction::Right, Link::Unknown).is_err());
    }

    #[test]
    fn links_round_trip_known_grids() {
        for input in [DEDUCED, BUILT_SMALL, BUILT_LARGE] {
            let grid = Grid::parse(input).unwrap();
            let links = Links::from_grid(&grid).unwrap();
            let mut written = grid.clone();

            links.write_tiles(&mut written).unwrap();

            assert_eq!(written, grid);
        }
    }

    #[test]
    fn propagate_on_a_clone_leaves_the_original_alone() {
        let grid = Grid::parse(UNDEDUCED).unwrap();
        let original = Links::from_grid(&grid).unwrap();
        let mut copy = original.clone();

        copy.propagate(grid.cells().map(|(cell, _)| cell)).unwrap();

        assert_eq!(original, Links::from_grid(&grid).unwrap());
        assert_ne!(copy, original);
        let mut written = grid.clone();
        copy.write_tiles(&mut written).unwrap();
        assert_eq!(written, Grid::parse(DEDUCED).unwrap());
    }

    #[test]
    fn contains_is_false_off_every_edge() {
        let links = Links::from_grid(&Grid::parse("...\n...\n...\n").unwrap()).unwrap();
        assert!(links.contains(Point::new(0, 0)));
        assert!(links.contains(Point::new(2, 2)));
        for outside in [(-1, 0), (0, -1), (3, 0), (0, 3)] {
            assert!(!links.contains(Point::new(outside.0, outside.1)));
        }
    }

    // --- Throwaway debugging: is a finished grid one circuit? ---

    /// Walks the circuit from the first non-obstruction tile using only the tiles' own
    /// shapes, and checks that it:
    /// - never meets a `.`,
    /// - only steps into tiles that connect back,
    /// - returns to the start without revisiting a tile first, and
    /// - visits every non-obstruction tile on the way.
    fn check_single_circuit(grid: &Grid) -> Result<()> {
        let trace_cells = grid
            .cells()
            .filter(|&(_, tile)| tile != Tile::Obstruction)
            .count();
        let Some((start, _)) = grid.cells().find(|&(_, tile)| tile != Tile::Obstruction) else {
            return Ok(());
        };
        let sides = |cell: Point| -> Result<CellLinks> {
            let tile = grid.tile(cell).context("walked off the grid")?;
            CellLinks::of(tile).with_context(|| format!("{cell:?} is still unknown"))
        };

        let mut seen = vec![false; grid.tiles.len()];
        let mut at = start;
        let mut came_from = None;
        let mut steps = 0;
        loop {
            let index = grid.index(at).context("walked off the grid")?;
            ensure!(!seen[index], "revisited {at:?} after {steps} steps");
            seen[index] = true;
            steps += 1;

            let here = sides(at)?;
            let next = Direction::ALL
                .into_iter()
                .find(|&direction| {
                    Some(direction) != came_from && here.side(direction) == Link::Connected
                })
                .with_context(|| format!("dead end at {at:?}"))?;
            let to = at + next;
            ensure!(
                sides(to)?.side(next.opposite()) == Link::Connected,
                "{at:?} connects {next:?}, but {to:?} doesn't connect back"
            );

            at = to;
            came_from = Some(next.opposite());
            if at == start {
                break;
            }
        }

        ensure!(
            steps == trace_cells,
            "the loop through {start:?} has {steps} tiles, but there are {trace_cells}"
        );
        Ok(())
    }

    #[test]
    fn debug_the_built_samples_are_one_circuit() {
        for input in [BUILT_SMALL, BUILT_LARGE] {
            check_single_circuit(&Grid::parse(input).unwrap()).unwrap();
        }
    }

    #[test]
    fn debug_two_loops_or_a_gap_are_rejected() {
        let two_rings = Grid::parse("F7F7\nLJLJ\n").unwrap();
        let err = check_single_circuit(&two_rings).unwrap_err().to_string();
        assert!(err.contains("has 4 tiles, but there are 8"), "{err}");

        let unknown = Grid::parse("F7\nL.\n").unwrap();
        assert!(check_single_circuit(&unknown).is_err());
    }

    #[test]
    fn debug_the_built_real_input_is_one_circuit() {
        let mut grid = Solution::parse(&input::load(2026, 9).unwrap()).unwrap();
        grid.deduce_all().unwrap();
        grid.build_circuit().unwrap();

        check_single_circuit(&grid).unwrap();
    }

    // A made-up grid that exercises the plumbing; it is not a puzzle sample.
    const PLUMBING: &str = "#-|\n.FJ\n7L#\n";

    #[test]
    fn parse_reads_every_glyph() {
        let grid = Grid::parse(PLUMBING).unwrap();

        assert_eq!(grid.tile(Point::new(0, 0)), Some(Tile::Obstruction));
        assert_eq!(
            grid.tile(Point::new(1, 0)),
            Some(Tile::Trace(Trace::Horizontal))
        );
        assert_eq!(
            grid.tile(Point::new(2, 0)),
            Some(Tile::Trace(Trace::Vertical))
        );
        assert_eq!(grid.tile(Point::new(0, 1)), Some(Tile::Unknown));
        assert_eq!(grid.tile(Point::new(1, 1)), Some(Tile::Trace(Trace::F)));
        assert_eq!(grid.tile(Point::new(2, 1)), Some(Tile::Trace(Trace::J)));
        assert_eq!(grid.tile(Point::new(0, 2)), Some(Tile::Trace(Trace::Seven)));
        assert_eq!(grid.tile(Point::new(1, 2)), Some(Tile::Trace(Trace::L)));
    }

    #[test]
    fn parse_rejects_bad_glyphs_and_ragged_rows() {
        assert!(Grid::parse("#x#").is_err());
        assert!(Grid::parse("###\n##\n").is_err());
    }

    #[test]
    fn tile_is_none_off_the_grid() {
        let grid = Grid::parse(PLUMBING).unwrap();

        assert_eq!(grid.tile(Point::new(-1, 0)), None);
        assert_eq!(grid.tile(Point::new(0, -1)), None);
        assert_eq!(grid.tile(Point::new(3, 0)), None);
        assert_eq!(grid.tile(Point::new(0, 3)), None);
    }

    #[test]
    fn rows_are_slices_top_to_bottom() {
        let grid = Grid::parse(PLUMBING).unwrap();

        assert_eq!((grid.width, grid.height), (3, 3));
        let rows: Vec<_> = grid.rows().collect();
        assert_eq!(rows.len(), 3);
        assert_eq!(
            rows[1],
            [Tile::Unknown, Tile::Trace(Trace::F), Tile::Trace(Trace::J)]
        );
    }

    #[test]
    fn cells_pair_each_tile_with_its_position() {
        let grid = Grid::parse(PLUMBING).unwrap();
        let cells: Vec<_> = grid.cells().collect();

        assert_eq!(cells.len(), 9);
        assert_eq!(cells[0], (Point::new(0, 0), Tile::Obstruction));
        assert_eq!(cells[5], (Point::new(2, 1), Tile::Trace(Trace::J)));
        assert_eq!(cells[7], (Point::new(1, 2), Tile::Trace(Trace::L)));
        for (position, tile) in cells {
            assert_eq!(grid.tile(position), Some(tile));
        }
    }

    #[test]
    fn cells_mut_edits_in_place() {
        let mut grid = Grid::parse(PLUMBING).unwrap();

        for (position, tile) in grid.cells_mut() {
            if position == Point::new(0, 1) {
                *tile = Tile::Obstruction;
            }
        }

        assert_eq!(grid.tile(Point::new(0, 1)), Some(Tile::Obstruction));
        assert!(grid.cells().all(|(_, tile)| tile != Tile::Unknown));
    }

    #[test]
    fn an_empty_grid_has_no_rows_or_cells() {
        let grid = Grid::parse("").unwrap();

        assert_eq!(grid.rows().count(), 0);
        assert_eq!(grid.cells().count(), 0);
    }

    #[test]
    fn obstruction_is_cut_on_every_side() {
        assert_eq!(
            CellLinks::of(Tile::Obstruction),
            Some(CellLinks {
                up: Link::Cut,
                left: Link::Cut,
                right: Link::Cut,
                down: Link::Cut,
            })
        );
    }

    #[test]
    fn unknown_implies_no_links() {
        assert_eq!(CellLinks::of(Tile::Unknown), None);
    }

    #[test]
    fn every_trace_has_two_connected_sides() {
        for trace in Trace::ALL {
            let links = CellLinks::of(Tile::Trace(trace)).unwrap();
            let connected = Direction::ALL
                .into_iter()
                .filter(|&direction| links.side(direction) == Link::Connected)
                .count();
            assert_eq!(connected, 2, "{trace:?}");
        }
    }

    #[test]
    fn union_find_joins_groups_and_tracks_their_size() {
        let mut groups = UnionFind::new(5);
        assert!(groups.union(0, 1));
        assert!(groups.union(3, 4));
        assert!(!groups.union(1, 0));
        assert_eq!(groups.find(0), groups.find(1));
        assert_ne!(groups.find(1), groups.find(3));

        assert!(groups.union(1, 4));
        let root = groups.find(3);
        assert_eq!(groups.find(0), root);
        assert_eq!(groups.size_of_root(root), 4);
        let alone = groups.find(2);
        assert_eq!(groups.size_of_root(alone), 1);
    }

    #[test]
    fn pieces_follow_connected_links() {
        // F-7 is one piece, and it reaches down into the two cells under the F and the 7.
        let links = Links::from_grid(&Grid::parse("F-7\n...\n").unwrap()).unwrap();
        let mut pieces = links.pieces();
        let top = pieces.find(links.cell_index(Point::new(0, 0)));
        assert_eq!(pieces.find(links.cell_index(Point::new(2, 0))), top);
        assert_eq!(pieces.find(links.cell_index(Point::new(2, 1))), top);
        assert_eq!(pieces.size_of_root(top), 5);
        assert_ne!(pieces.find(links.cell_index(Point::new(1, 1))), top);
    }

    #[test]
    fn closing_a_small_ring_does_not_survive() {
        // Under the F7, the two cells are already in the F7's piece. An L on the left one
        // connects them, closing a ring of four: the whole circuit in a 2x2 grid, but too
        // early in a 4x2 grid.
        let l = CellLinks::of(Tile::Trace(Trace::L)).unwrap();
        let left = Point::new(0, 1);

        let mut links = Links::from_grid(&Grid::parse("F7\n..\n").unwrap()).unwrap();
        let mut pieces = links.pieces();
        assert!(links.survives(left, l, &mut pieces, 4));

        let mut links = Links::from_grid(&Grid::parse("F7..\n....\n").unwrap()).unwrap();
        let mut pieces = links.pieces();
        assert!(!links.survives(left, l, &mut pieces, 8));
    }

    #[test]
    fn from_links_inverts_cell_links_of() {
        for trace in Trace::ALL {
            let links = CellLinks::of(Tile::Trace(trace)).unwrap();
            assert_eq!(Trace::from_links(links), Some(trace));
        }
        let obstruction = CellLinks::of(Tile::Obstruction).unwrap();
        assert_eq!(Trace::from_links(obstruction), None);
        let unknown = CellLinks {
            up: Link::Connected,
            left: Link::Unknown,
            right: Link::Cut,
            down: Link::Connected,
        };
        assert_eq!(Trace::from_links(unknown), None);
    }

    #[test]
    fn f_connects_right_and_down() {
        assert_eq!(
            CellLinks::of(Tile::Trace(Trace::F)),
            Some(CellLinks {
                up: Link::Cut,
                left: Link::Cut,
                right: Link::Connected,
                down: Link::Connected,
            })
        );
    }

    #[test]
    fn tile_mut_changes_the_grid() {
        let mut grid = Grid::parse(PLUMBING).unwrap();

        *grid.tile_mut(Point::new(0, 1)).unwrap() = Tile::Trace(Trace::Vertical);

        assert!(grid.cells().all(|(_, tile)| tile != Tile::Unknown));
    }

    // Read at run time, so the sample tests still compile and run without the real input.
    fn real_input() -> String {
        input::load(2026, 9).unwrap()
    }

    #[test]
    fn test_1() {
        let parsed = Solution::parse(&real_input()).unwrap();

        assert_eq!(Solution::part1(&parsed).unwrap(), "7984704548");
    }

    #[test]
    fn test_2() {
        let parsed = Solution::parse(&real_input()).unwrap();

        assert_eq!(Solution::part2(&parsed).unwrap(), "TODO");
    }
}
