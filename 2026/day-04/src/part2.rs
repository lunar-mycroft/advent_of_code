use tap::prelude::*;

use crate::{Puzzle, shortest_program};

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(Puzzle { lines }: Puzzle) -> usize {
    let barcode = lines.join("");
    shortest_program(
        barcode.as_bytes(),
        &mut barcode.len().pipe(Vec::with_capacity),
    )
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::puzzle("input.txt", 1642)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: usize) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
