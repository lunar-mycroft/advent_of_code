use crate::{Puzzle, PuzzleSummary};

#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle, target_id: u16) -> color_eyre::Result<u16> {
    PuzzleSummary::new(puzzle, target_id).map(|p| p.center)
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example("example.txt", 7, 6)]
    #[case::puzzle("input.txt", 2026, 787)]
    fn finds_solution(
        #[case] input_path: &str,
        #[case] target_id: u16,
        #[case] expected: u16,
    ) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input, target_id)?;
        assert_eq!(output, expected);
        Ok(())
    }
}
