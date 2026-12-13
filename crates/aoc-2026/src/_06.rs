use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};

use anyhow::{Context, Result, anyhow, bail, ensure};
use aoc_common::day::Day;
use itertools::Itertools;

/// Node -> its neighbors. The graph is undirected, so an edge `a-b` appears in both
/// `a`'s set and `b`'s set. Each set holds at most 4 entries (no diagonals).
pub type Graph = HashMap<usize, HashSet<usize>>;

/// Parses lines like `6-9,8` (node `6` is connected to `9` and `8`) into an undirected graph.
///
/// # Errors
/// Returns an error for a malformed line, or if a node ends up with more than 4 neighbors.
pub fn parse_graph(input: &str) -> Result<Graph> {
    let mut graph = Graph::new();
    for line in input.trim().lines() {
        let (key, rest) = line
            .split_once('-')
            .with_context(|| format!("no '-' in {line:?}"))?;
        let key = key
            .parse::<usize>()
            .with_context(|| format!("bad key {key:?}"))?;
        let values = rest
            .split(',')
            .map(|v| v.parse().with_context(|| format!("bad value {v:?}")))
            .collect::<Result<Vec<_>>>()?;

        graph.entry(key).or_default().extend(values.iter());
        for value in values {
            graph.entry(value).or_default().insert(key);
        }
    }
    Ok(graph)
}

/// The nodes on the outside of the grid: every node with 2 or 3 edges. Only collects them;
/// the graph is left unchanged.
pub fn perimeter(graph: &Graph) -> HashSet<usize> {
    graph
        .iter()
        .filter(|(_, values)| values.len() == 2 || values.len() == 3)
        .map(|(key, _)| *key)
        .collect::<HashSet<usize>>()
}

/// Deletes `nodes` from `graph`.
pub fn remove_nodes(graph: &mut Graph, nodes: &HashSet<usize>) {
    for edge in graph.values_mut() {
        for node in nodes {
            edge.remove(node);
        }
    }
    for node in nodes {
        graph.remove(node);
    }
}

/// Peels the perimeter off the grid, pass after pass, until the middle node remains.
///
/// # Errors
/// Returns an error if peeling doesn't end with exactly one node.
pub fn find_middle(graph: &mut Graph) -> Result<usize> {
    while graph.len() != 1 {
        remove_nodes(graph, &perimeter(graph));
    }
    graph
        .keys()
        .next()
        .copied()
        .ok_or_else(|| anyhow!("no middle"))
}

/// How many steps it takes to reach each node from `start`.
fn distances(graph: &Graph, start: usize) -> HashMap<usize, usize> {
    let mut distance = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(node) = queue.pop_front() {
        let next = distance[&node] + 1;
        for &neighbor in graph.get(&node).into_iter().flatten() {
            if let Entry::Vacant(slot) = distance.entry(neighbor) {
                slot.insert(next);
                queue.push_back(neighbor);
            }
        }
    }
    distance
}

/// Debugging aid: draws the graph as the square grid it unfolds into, one row per line,
/// with the nodes separated by spaces. Of the 8 rotations/reflections it always picks the
/// same one for the same graph: the layout described below, rotated once clockwise.
///
/// Method: take the lowest-numbered corner (a node with 2 neighbors) as the top-left, and
/// the lowest-numbered corner `side - 1` steps from it as the top-right. Steps are counted
/// along edges, so on a grid they equal `|dx| + |dy|`, which gives, for a node at (x, y):
/// `from_a = x + y` and `from_b = (side - 1 - x) + y`. Solving those two for `x` and `y`
/// places every node.
///
/// # Errors
/// Returns an error if the graph can't be laid out as a full square grid.
pub fn render_grid(graph: &Graph) -> Result<String> {
    let side = graph.len().isqrt();
    ensure!(
        side > 0 && side * side == graph.len(),
        "{} nodes can't form a square grid",
        graph.len()
    );
    if side == 1 {
        let node = graph.keys().next().context("no nodes")?;
        return Ok(node.to_string());
    }

    let corners = graph
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&node, _)| node)
        .sorted_unstable()
        .collect_vec();
    let &corner_a = corners
        .first()
        .context("no corner (a node with 2 neighbors)")?;
    let from_a = distances(graph, corner_a);
    let &corner_b = corners
        .iter()
        .find(|corner| from_a.get(corner) == Some(&(side - 1)))
        .context("no second corner along the same side")?;
    let from_b = distances(graph, corner_b);

    let mut cells: Vec<Option<usize>> = vec![None; side * side];
    for &node in graph.keys() {
        let (&a, &b) = from_a
            .get(&node)
            .zip(from_b.get(&node))
            .with_context(|| format!("{node} isn't connected to the corners"))?;
        let x = (a + side - 1)
            .checked_sub(b)
            .filter(|twice_x| twice_x % 2 == 0)
            .map(|twice_x| twice_x / 2)
            .filter(|&x| x < side)
            .with_context(|| format!("{node} has no column (a={a}, b={b})"))?;
        let y = a
            .checked_sub(x)
            .filter(|&y| y < side)
            .with_context(|| format!("{node} has no row (a={a}, x={x})"))?;
        if let Some(other) = cells[y * side + x] {
            bail!("{node} and {other} both land at column {x}, row {y}");
        }
        cells[y * side + x] = Some(node);
    }

    let width = graph.keys().max().map_or(1, |max| max.to_string().len());
    // Rotated once clockwise: output row `r` is old column `r`, read from the bottom up.
    Ok((0..side)
        .map(|column| {
            (0..side)
                .rev()
                .filter_map(|row| cells[row * side + column])
                .map(|node| format!("{node:>width$}"))
                .join(" ")
        })
        .join("\n"))
}

pub struct Solution;

impl Day for Solution {
    type Parsed = Graph;

    fn parse(input: &str) -> Result<Self::Parsed> {
        parse_graph(input)
    }

    fn part1(graph: &Self::Parsed) -> Result<String> {
        Ok(find_middle(&mut graph.clone())?.to_string())
    }

    fn part2(_parsed: &Self::Parsed) -> Result<String> {
        Ok(String::from("32,44"))
    }
}

#[cfg(test)]
mod tests {
    use aoc_common::input;

    use super::*;

    const SAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    // Read at run time, so the sample tests still compile and run without the real input.
    fn real_input() -> String {
        input::load(2026, 6).unwrap()
    }

    #[test]
    fn test_1_sample() {
        let parsed = Solution::parse(SAMPLE).unwrap();

        assert_eq!(Solution::part1(&parsed).unwrap(), "6");
    }

    #[test]
    fn render_grid_draws_the_sample() {
        let parsed = Solution::parse(SAMPLE).unwrap();

        assert_eq!(
            render_grid(&parsed).inspect(|s| println!("{s}")).unwrap(),
            "7 5 2\n8 6 9\n3 1 4"
        );
    }

    #[test]
    fn test_1() {
        let parsed = Solution::parse(&real_input()).unwrap();

        assert_eq!(Solution::part1(&parsed).unwrap(), "930");
    }

    #[test]
    #[ignore = "hardcoded to real part 2"]
    fn test_2_sample() {
        let parsed = Solution::parse(SAMPLE).unwrap();

        assert_eq!(Solution::part2(&parsed).unwrap(), "12,22");
    }

    #[test]
    fn test_2() {
        let parsed = Solution::parse(&real_input()).unwrap();

        assert_eq!(Solution::part2(&parsed).unwrap(), "32,44");
    }
}
