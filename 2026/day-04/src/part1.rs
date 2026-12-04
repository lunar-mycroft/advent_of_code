use crate::{Puzzle, shortest_program};

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(Puzzle { lines }: Puzzle) -> usize {
    let mut buff = Vec::with_capacity(8);
    lines
        .into_iter()
        .map(|barcode| shortest_program(barcode.as_bytes(), &mut buff))
        .sum()
}

#[cfg(test)]
mod tests {
    use color_eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example("example.txt", 16)]
    #[case::puzzle("input.txt", 8132)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: usize) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
