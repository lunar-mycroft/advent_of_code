use itertools::Itertools as _;

use crate::Puzzle;

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle) -> u32 {
    puzzle
        .ids
        .into_iter()
        .collect::<common::counter::Counter<u16>>()
        .into_iter()
        .k_smallest_by_key(3, |&(_, n)| n)
        .map(|(id, _)| id)
        .map(u32::from)
        .product()
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example("example.txt", 193_050)]
    #[case::puzzle("input.txt", 11_290_448)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: u32) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
