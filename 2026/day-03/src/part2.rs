use std::collections::HashSet;

use glam::IVec2;
use itertools::Itertools as _;
use tap::prelude::*;

use crate::Puzzle;

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(Puzzle { grid }: Puzzle) -> usize {
    grid.positions()
        .filter(|&pos| grid.get(pos).copied() == Some(b'#'))
        // .filter(|&pos| pos == IVec2 { x: 4, y: 0 })
        .flat_map(|pos| {
            let max_size = (grid.size() - pos).max_element();
            (0..max_size)
                .cartesian_product(0..max_size)
                .filter(|&(x, y)| x != 0 || y != 0)
                // .filter(|&(x, y)| (x, y) == (2, 4))
                .map(move |(x, y)| {
                    let delta = IVec2 { x, y };
                    (
                        pos,
                        pos + delta,
                        pos + delta.perp(),
                        pos + delta + delta.perp(),
                    )
                })
        })
        .filter(|&(_, a, b, c)| {
            grid.get(a).copied().unwrap_or(0) == b'#'
                && grid.get(b).copied().unwrap_or(0) == b'#'
                && grid.get(c).copied().unwrap_or(0) == b'#'
        })
        .map(|(a, b, c, d)| {
            let mut arr = [(a.x, a.y), (b.x, b.y), (c.x, c.y), (d.x, d.y)];
            arr.sort_unstable();
            arr
        })
        .unique()
        .count()
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example11("p2_examples/01-01.txt", 1)]
    #[case::example12("p2_examples/01-02.txt", 1)]
    #[case::example13("p2_examples/01-03.txt", 1)]
    #[case::example14("p2_examples/01-04.txt", 1)]
    #[case::example61("p2_examples/06-01.txt", 6)]
    #[case::example62("p2_examples/06-02.txt", 6)]
    #[case::example5("p2_examples/05.txt", 5)]
    #[case::example30("p2_examples/196.txt", 196)]
    #[case::puzzle("input.txt", 0)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: usize) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
