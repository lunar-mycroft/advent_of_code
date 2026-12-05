use std::collections::HashSet;

use tap::prelude::*;

use crate::Puzzle;

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle) -> u32 {
    let (mut found, mut new) = (
        HashSet::new(),
        puzzle.instructions.len().pipe(Vec::with_capacity),
    );
    found.insert(0);
    for _ in 0..3 {
        new.clear();
        for n in found.iter().copied() {
            new.extend(
                puzzle
                    .instructions
                    .iter()
                    .copied()
                    .map(|inst| inst.apply(n)),
            );
        }
        found.extend(new.iter().copied());
    }
    found.into_iter().sum()
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example("example.txt", 4268)]
    #[case::puzzle("input.txt", 23972)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: u32) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
