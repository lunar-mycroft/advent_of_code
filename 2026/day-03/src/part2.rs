use itertools::Itertools as _;

use crate::Puzzle;

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(Puzzle { grid }: Puzzle) -> usize {
    let trees = grid
        .positions()
        .filter(|&pos| grid.get(pos).copied() == Some(b'#'))
        .collect_vec();
    let tree = |point| grid.get(point).copied() == Some(b'#');
    trees
        .iter()
        .enumerate()
        .flat_map(|(i, a)| trees[i + 1..].iter().map(move |b| (a, b)))
        .filter(|(a, b)| a.x < b.x)
        .filter(|&(a, b)| {
            let orth = (b - a).perp();
            tree(a + orth) && tree(b + orth)
        })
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
    #[case::puzzle("input.txt", 1417)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: usize) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
