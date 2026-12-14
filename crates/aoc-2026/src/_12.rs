use std::collections::{HashMap, VecDeque};

use anyhow::{Context, Result, bail, ensure};
use aoc_common::day::Day;
use aoc_common::geometry::Direction;
use aoc_common::grid::Grid;
use aoc_common::search::dijkstra_all;
use itertools::Itertools;

pub type Point = aoc_common::geometry::Point<isize>;
pub type Rooms = HashMap<char, Room>;
/// The [`Links`] of every room, all at the same depth of expansion.
pub type Level = HashMap<char, Links>;

/// The room that gets expanded.
pub const START: char = 'T';
/// How many times `START` is recursively expanded.
pub const EXPANSIONS: u32 = 8;

/// One cell of a "mundane" room.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Open,
    Wall,
}

/// Both definitions of one named room.
#[derive(Debug, Clone)]
pub struct Room {
    /// Each cell names another room (its keys in [`Rooms`]).
    pub recursive: Grid<char>,
    /// Paths and obstructions, with exactly one opening on each side.
    pub mundane: Grid<Tile>,
}

/// The cost of traveling between each pair of a room's sides.
///
/// Four sides give six undirected links. A pair with no path between its openings has no link.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Links {
    /// `costs[a][b]` is the cost between sides `a` and `b`, indexed by [`Direction::index`].
    /// Every link is stored twice, as `[a][b]` and `[b][a]`, so a lookup never has to sort.
    costs: [[Option<u64>; 4]; 4],
}

impl Links {
    pub fn insert(&mut self, from: Direction, to: Direction, cost: u64) {
        self.costs[from.index()][to.index()] = Some(cost);
        self.costs[to.index()][from.index()] = Some(cost);
    }

    #[must_use]
    pub fn get(&self, from: Direction, to: Direction) -> Option<u64> {
        self.costs[from.index()][to.index()]
    }

    /// Every side that has a link to `from`, with the cost of that link.
    pub fn reachable_from(&self, from: Direction) -> impl Iterator<Item = (Direction, u64)> {
        Direction::ALL
            .into_iter()
            .filter_map(move |to| Some((to, self.get(from, to)?)))
    }
}

/// The fewest steps from `start` to every open tile connected to it, indexed like `grid.cells()`.
/// Tiles that can't be reached are `None`.
///
/// This is a breadth-first search: a FIFO queue visits tiles in rings of increasing distance, so
/// the first time a tile is reached is by the shortest path and its step count is final. It doesn't
/// stop early. It covers the whole connected region, as a flood fill would.
fn distances(grid: &Grid<Tile>, start: Point) -> Vec<Option<u64>> {
    let mut distance = vec![None; grid.cells().len()];
    let Some(start_index) = grid.index(start) else {
        return distance;
    };
    distance[start_index] = Some(0);

    let mut queue = VecDeque::from([(start, 0)]);
    while let Some((point, steps)) = queue.pop_front() {
        for neighbor in point.neighbors() {
            let Some(index) = grid.index(neighbor) else {
                continue;
            };
            if grid.cells()[index] == Tile::Open && distance[index].is_none() {
                distance[index] = Some(steps + 1);
                queue.push_back((neighbor, steps + 1));
            }
        }
    }
    distance
}

/// The entry of `distances` for `point`, or `None` if it is outside the grid or unreachable.
fn distance_at(grid: &Grid<Tile>, distances: &[Option<u64>], point: Point) -> Option<u64> {
    distances[grid.index(point)?]
}

/// Costs between the four openings of a mundane room. Pairs that can't reach each other get no link.
///
/// A mundane room opens at the middle of each side, so those four tiles are the openings.
///
/// # Errors
/// Returns an error if the middle of a side isn't open.
pub fn mundane_links(mundane: &Grid<Tile>) -> Result<Links> {
    let openings = Direction::ALL.map(|side| (side, mundane.side_midpoint(side)));
    for &(side, point) in &openings {
        ensure!(
            mundane.get(point) == Some(&Tile::Open),
            "the middle of the {side:?} side is not open"
        );
    }

    let mut links = Links::default();
    for (i, &(from, start)) in openings.iter().enumerate() {
        let reached = distances(mundane, start);
        for &(to, end) in &openings[i + 1..] {
            if let Some(cost) = distance_at(mundane, &reached, end) {
                links.insert(from, to, cost);
            }
        }
    }
    Ok(links)
}

/// Where a level's search stands: a child room (by its position in the level's grid) and one of
/// its four middle openings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Node {
    pub cell: Point,
    pub side: Direction,
}

/// `Links` for every room, solved straight from its mundane grid. This is the level every other
/// level is built on.
///
/// # Errors
/// Returns an error if the middle of a mundane room's side isn't open.
pub fn mundane_level(rooms: &Rooms) -> Result<Level> {
    rooms
        .iter()
        .map(|(&name, room)| Ok((name, mundane_links(&room.mundane)?)))
        .collect()
}

/// The middle opening of `side` of a room made of `recursive`: the border child that holds it.
///
/// For a 5x5 grid, `Up` is cell `(2, 0)` and `Right` is cell `(4, 2)`.
#[must_use]
pub fn border_node(recursive: &Grid<char>, side: Direction) -> Node {
    Node {
        cell: recursive.side_midpoint(side),
        side,
    }
}

/// The edges leaving `node` in the graph of `recursive`, a grid of rooms named by char.
///
/// There are two kinds:
/// - **inside the room:** to each other side of the same room that has a link in
///   `links[room]`, costing that link's cost;
/// - **across a seam:** to the opposite side of the neighboring room on `node.side`, costing 1.
///   A side on the outer border of `recursive` has no neighbor, so it has no seam edge.
pub fn neighbors(
    recursive: &Grid<char>,
    links: &Level,
    node: Node,
) -> impl Iterator<Item = (Node, u64)> {
    let inside = recursive
        .get(node.cell)
        .and_then(|name| links.get(name))
        .into_iter()
        .flat_map(move |room| room.reachable_from(node.side))
        .map(move |(side, cost)| {
            let same_room = Node {
                cell: node.cell,
                side,
            };
            (same_room, cost)
        });

    let next_cell = node.cell + node.side;
    let across = recursive.get(next_cell).map(|_| {
        let next_room = Node {
            cell: next_cell,
            side: node.side.opposite(),
        };
        (next_room, 1)
    });

    inside.chain(across)
}

/// The `Links` of the room made of `recursive`, given the `Links` of each child room (one level
/// below). This is one level of expansion for a single room.
///
/// The parent's four openings are the middle openings of its border children (see
/// [`border_node`]), so its links are the cheapest costs between those four nodes. Pairs that
/// can't reach each other get no link.
///
/// # Errors
/// Returns an error if a cell names a room that has no links.
pub fn expand_once(recursive: &Grid<char>, links: &Level) -> Result<Links> {
    for name in recursive.cells() {
        ensure!(links.contains_key(name), "no links for room {name:?}");
    }

    let border_nodes = Direction::ALL.map(|side| border_node(recursive, side));

    // Step 1: search from every side except the last. A link is undirected, so the last side's
    // costs to the others are already in these searches (as their costs *to* the last side).
    let searches = border_nodes[..border_nodes.len() - 1]
        .iter()
        .map(|&from| dijkstra_all(from, |node| neighbors(recursive, links, node)))
        .collect_vec();

    // Step 2: the parent's links are the six pairs of its four sides. Each pair is read from the
    // search that started at its earlier side.
    let mut expanded = Links::default();
    for [(i, from), (_, to)] in border_nodes.iter().enumerate().array_combinations::<2>() {
        // A pair with no route simply gets no link.
        if let Some(&cost) = searches[i].get(to) {
            expanded.insert(from.side, to.side, cost);
        }
    }
    Ok(expanded)
}

/// `Links` for every room after expanding every room's recursive grid `times` times, counted the
/// way the puzzle counts them.
///
/// Starting from the mundane rooms ([`mundane_level`]), the *initial* expansion replaces each cell
/// of a recursive grid with a mundane room (R0). Then the room is expanded `times` more times, so
/// [`expand_once`] runs `times + 1` times in total. `times = 0` gives R0, not the mundane level.
///
/// # Errors
/// Returns an error if a room can't be solved.
pub fn expand_recursively(rooms: &Rooms, times: u32) -> Result<Level> {
    let mut level = mundane_level(rooms)?;

    // The `=` is the initial expansion on top of the `times` further ones.
    for _ in 0..=times {
        level = rooms
            .iter()
            .map(|(&name, room)| Ok((name, expand_once(&room.recursive, &level)?)))
            .collect::<Result<_>>()?;
    }
    Ok(level)
}

fn parse_grid<T>(block: &str, cell: impl Fn(char) -> Result<T>) -> Result<Grid<T>> {
    let mut cells = Vec::new();
    let mut width = 0;
    let mut height = 0;

    for line in block.lines() {
        let row_start = cells.len();
        for c in line.chars() {
            cells.push(cell(c)?);
        }

        let row_width = cells.len() - row_start;
        if height == 0 {
            width = row_width;
        } else {
            ensure!(
                row_width == width,
                "row {height} has {row_width} cells, expected {width}"
            );
        }
        height += 1;
    }

    ensure!(width > 0 && height > 0, "empty grid");
    Grid::new(width, height, cells)
}

fn parse_tile(c: char) -> Result<Tile> {
    match c {
        '.' => Ok(Tile::Open),
        '#' => Ok(Tile::Wall),
        _ => bail!("unexpected tile {c:?}"),
    }
}

/// `header` is `Room "X":`, `recursive_block` the character grid, `mundane_block` the `#`/`.` grid.
fn parse_room(header: &str, recursive_block: &str, mundane_block: &str) -> Result<(char, Room)> {
    let name = header
        .strip_prefix("Room \"")
        .and_then(|rest| rest.strip_suffix("\":"))
        .with_context(|| format!("malformed room header {header:?}"))?;
    let mut chars = name.chars();
    let (Some(name), None) = (chars.next(), chars.next()) else {
        bail!("room name {name:?} is not a single character");
    };

    let recursive = parse_grid(recursive_block, Ok)
        .with_context(|| format!("recursive grid of room {name:?}"))?;
    let mundane = parse_grid(mundane_block, parse_tile)
        .with_context(|| format!("mundane grid of room {name:?}"))?;
    Ok((name, Room { recursive, mundane }))
}

pub struct Solution;

impl Day for Solution {
    type Parsed = Rooms;

    // The final day of the year only has one part.
    const HAS_PART_2: bool = false;

    fn parse(input: &str) -> Result<Self::Parsed> {
        // Blocks repeat in threes: header, recursive grid, mundane grid.
        let blocks = input
            .split("\n\n")
            .map(str::trim)
            .filter(|block| !block.is_empty())
            .collect_vec();
        let (triples, remainder) = blocks.as_chunks::<3>();
        ensure!(
            remainder.is_empty(),
            "expected a multiple of 3 blocks, got {}",
            blocks.len()
        );

        let rooms = triples
            .iter()
            .map(|&[header, recursive, mundane]| parse_room(header, recursive, mundane))
            .collect::<Result<Rooms>>()?;

        ensure!(rooms.contains_key(&START), "no room named {START:?}");
        for (name, room) in &rooms {
            for cell in room.recursive.cells() {
                ensure!(
                    rooms.contains_key(cell),
                    "room {name:?} refers to unknown room {cell:?}"
                );
            }
        }
        Ok(rooms)
    }

    fn part1(rooms: &Self::Parsed) -> Result<String> {
        let level = expand_recursively(rooms, EXPANSIONS)?;
        let cost = level
            .get(&START)
            .with_context(|| format!("room {START:?} was not expanded"))?
            .get(Direction::Left, Direction::Right)
            .context("no route from the left to the right")?;
        Ok(cost.to_string())
    }
}

#[cfg(test)]
mod tests {
    use aoc_common::input;

    use super::*;

    const SAMPLE: &str = "\
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";

    // Read at run time, so the sample tests still compile and run without the real input.
    fn real_input() -> String {
        input::load(2026, 12).unwrap()
    }

    #[test]
    fn parse_sample() {
        let rooms = Solution::parse(SAMPLE).unwrap();

        let mut names = rooms.keys().copied().collect_vec();
        names.sort_unstable();
        assert_eq!(names, ['2', '9', 'T', 't']);

        let room = &rooms[&'T'];
        assert_eq!((room.recursive.width(), room.recursive.height()), (5, 5));
        assert_eq!(room.recursive.row(0)[0], '9');
        assert_eq!(room.recursive.row(2)[0], 'T');
        assert_eq!(room.mundane.row(0)[2], Tile::Open);
        assert_eq!(room.mundane.row(0)[0], Tile::Wall);
    }

    #[test]
    fn parse_rejects_unknown_room() {
        let input = SAMPLE.replace("99t9t", "99x9t");

        assert!(Solution::parse(&input).is_err());
    }

    #[test]
    fn mundane_links_rejects_a_closed_middle() {
        let walls = Grid::new(3, 3, vec![Tile::Wall; 9]).unwrap();

        assert!(mundane_links(&walls).is_err());
    }

    #[test]
    fn links_are_undirected() {
        let mut links = Links::default();
        links.insert(Direction::Left, Direction::Up, 7);

        assert_eq!(links.get(Direction::Up, Direction::Left), Some(7));
        assert_eq!(links.get(Direction::Left, Direction::Up), Some(7));
        assert_eq!(links.get(Direction::Left, Direction::Right), None);
    }

    // Room `9`: every opening is walled in after one or two tiles, so no pair is connected.
    #[test]
    fn reachable_from_lists_each_link_out_of_a_side() {
        let mut links = Links::default();
        links.insert(Direction::Left, Direction::Right, 4);
        links.insert(Direction::Left, Direction::Up, 2);

        assert_eq!(
            links.reachable_from(Direction::Left).sorted().collect_vec(),
            [(Direction::Up, 2), (Direction::Right, 4)]
        );
        assert_eq!(links.reachable_from(Direction::Right).count(), 1);
        assert_eq!(links.reachable_from(Direction::Down).count(), 0);
    }

    #[test]
    fn test_1_sample() {
        let parsed = Solution::parse(SAMPLE).unwrap();

        assert_eq!(Solution::part1(&parsed).unwrap(), "19472200");
    }

    #[test]
    fn test_1() {
        let parsed = Solution::parse(&real_input()).unwrap();

        assert_eq!(Solution::part1(&parsed).unwrap(), "880280834374996");
    }
}
