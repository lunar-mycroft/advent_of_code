use glam::IVec2;
use tap::prelude::*;

use crate::Puzzle;

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(Puzzle { grid }: Puzzle) -> usize {
    grid.positions()
        .filter(|&pos| grid.get(pos).copied() == Some(b'#'))
        .flat_map(|pos| {
            let max_size = (grid.size() - pos).min_element();
            (1..max_size).map(move |delta| {
                (
                    pos + IVec2 { x: delta, y: delta },
                    pos + IVec2::X * delta,
                    pos + IVec2::Y * delta,
                )
            })
        })
        .filter_map(|(a, b, c)| (*grid.get(a)?, *grid.get(b)?, *grid.get(c)?).pipe(Some))
        .filter(|&(a, b, c)| a == b'#' && b == b'#' && c == b'#')
        .count()
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example11("p1_examples/01-01.txt", 1)]
    #[case::example12("p1_examples/01-02.txt", 1)]
    #[case::example13("p1_examples/01-03.txt", 1)]
    #[case::example14("p1_examples/01-04.txt", 1)]
    #[case::example21("p1_examples/02-01.txt", 2)]
    #[case::example22("p1_examples/02-02.txt", 2)]
    #[case::example23("p1_examples/02-03.txt", 2)]
    #[case::example24("p1_examples/02-04.txt", 2)]
    #[case::example5("p1_examples/05.txt", 5)]
    #[case::example30("p1_examples/30.txt", 30)]
    #[case::puzzle("input.txt", 312)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: usize) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
