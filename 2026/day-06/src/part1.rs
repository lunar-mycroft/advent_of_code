use std::collections::{BinaryHeap, HashMap};

use tap::prelude::*;

use crate::Puzzle;

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle) -> u16 {
    let (mut distances, mut todo) = (
        puzzle.nodes.len().pipe(HashMap::with_capacity),
        puzzle.nodes.len().pipe(BinaryHeap::with_capacity),
    );
    for &node in puzzle
        .nodes
        .iter()
        .filter_map(|(node, edges)| (edges.len() == 2).then_some(node))
    {
        distances.insert(node, 0u16);
        todo.push((0u16, node));
    }
    while let Some((dist, node)) = todo.pop() {
        if distances
            .get(&node)
            .copied()
            .is_some_and(|old_dist| old_dist > dist)
        {
            continue;
        }
        for &next in &puzzle.nodes[&node] {
            if distances
                .get(&next)
                .copied()
                .is_none_or(|old_dist| old_dist > dist + 1)
            {
                distances.insert(next, dist + 1);
                todo.push((dist + 1, next));
            }
        }
    }
    debug_assert_eq!(
        distances.len(),
        puzzle.nodes.len(),
        "distances not filled in`"
    );
    distances
        .into_iter()
        .max_by_key(|&(_, dist)| dist)
        .expect("to find a solution")
        .0
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example("example.txt", 6)]
    #[case::puzzle("input.txt", 787)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: u16) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
