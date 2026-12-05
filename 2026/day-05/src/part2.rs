use std::collections::HashSet;

use itertools::Itertools;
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
    loop {
        new.clear();
        for n in found.iter().copied() {
            new.extend(
                puzzle
                    .instructions
                    .iter()
                    .copied()
                    .map(|inst| inst.apply(n))
                    .filter(|&n| n < 10000),
            );
        }
        let prev_len = found.len();
        found.extend(new.iter().copied());
        if found.len() == prev_len {
            break;
        }
    }
    found.into_iter().sum()
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example("example.txt", 35_332_647)]
    #[case::puzzle("input.txt", 0)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: u32) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
