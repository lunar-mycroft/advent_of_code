use crate::{Instruction, Puzzle};

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle) -> i64 {
    let mut acc = 2026;
    for Instruction {
        num, bound, calc, ..
    } in puzzle.instructions
    {
        acc = calc(acc, num, bound);
    }
    acc
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example("example.txt", 3545)]
    #[case::puzzle("input.txt", 87_339_902)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: i64) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
