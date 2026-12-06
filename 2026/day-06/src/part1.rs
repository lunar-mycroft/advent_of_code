use crate::{Puzzle, PuzzleSummary};

#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle) -> color_eyre::Result<u16> {
    PuzzleSummary::new(puzzle, 1).map(|p| p.center)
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
        let output = process(input)?;
        assert_eq!(output, expected);
        Ok(())
    }
}
