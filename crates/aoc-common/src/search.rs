//! Graph searches that don't care what the nodes are.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::hash::Hash;

/// Dijkstra over any graph: the cheapest cost from `start` to every node it can reach.
///
/// `neighbors` lists the edges leaving a node as `(next node, edge cost)`.
pub fn dijkstra_all<N, I>(start: N, mut neighbors: impl FnMut(N) -> I) -> HashMap<N, u64>
where
    N: Copy + Eq + Hash + Ord,
    I: IntoIterator<Item = (N, u64)>,
{
    let mut best = HashMap::from([(start, 0)]);
    let mut heap = BinaryHeap::from([Reverse((0, start))]);
    while let Some(Reverse((cost, node))) = heap.pop() {
        // A cheaper way to this node was already found after this entry was pushed.
        if best.get(&node).is_some_and(|&known| known < cost) {
            continue;
        }
        for (next, step) in neighbors(node) {
            let next_cost = cost + step;
            if best.get(&next).is_none_or(|&known| next_cost < known) {
                best.insert(next, next_cost);
                heap.push(Reverse((next_cost, next)));
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    // The case BFS gets wrong: the direct edge has the fewest edges but not the lowest cost.
    #[test]
    fn prefers_cheaper_over_fewer_edges() {
        let edges = |node: char| match node {
            'S' => vec![('T', 5), ('X', 1)],
            'X' => vec![('T', 1)],
            _ => vec![],
        };

        let best = dijkstra_all('S', edges);

        assert_eq!(best[&'T'], 2);
        assert_eq!(best[&'X'], 1);
    }

    #[test]
    fn unreachable_nodes_are_absent() {
        let edges = |node: u8| if node == 0 { vec![(1, 4)] } else { vec![] };

        let best = dijkstra_all(0, edges);

        assert_eq!(best.len(), 2);
        assert_eq!(best.get(&2), None);
    }

    #[test]
    fn start_costs_nothing() {
        let best = dijkstra_all('A', |_| Vec::<(char, u64)>::new());

        assert_eq!(best, HashMap::from([('A', 0)]));
    }

    #[test]
    fn a_cycle_terminates() {
        let edges = |node: u8| vec![((node + 1) % 3, 1)];

        let best = dijkstra_all(0, edges);

        assert_eq!(best, HashMap::from([(0, 0), (1, 1), (2, 2)]));
    }
}
