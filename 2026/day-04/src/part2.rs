use tap::prelude::*;

use crate::{Puzzle, part1::shortest_program};

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(Puzzle { lines }: Puzzle) -> usize {
    lines.join("").pipe_deref(shortest_program)
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::puzzle("input.txt", 0)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: usize) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }

    #[test]
    fn finds_example() {
        assert_eq!(
            shortest_program(
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
            ),
            16
        );
    }
}
