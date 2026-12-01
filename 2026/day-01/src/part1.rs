use itertools::Itertools as _;

use crate::Puzzle;

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle) -> u32 {
    let mut all_counts = puzzle
        .ids
        .into_iter()
        .collect::<common::counter::Counter<u16>>()
        .into_iter()
        .collect_vec();
    all_counts.sort_unstable_by_key(|&(_, n)| std::cmp::Reverse(n));
    u32::from(all_counts[0].0) * u32::from(all_counts[1].0) * u32::from(all_counts[2].0)
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example("example.txt", 186_276)]
    #[case::puzzle("input.txt", 145_344_468)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: u32) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
