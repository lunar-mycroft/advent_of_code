use crate::{Puzzle, Waypoint};

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(mut puzzle: Puzzle) -> u16 {
    puzzle
        .program
        .sort_unstable_by_key(|waypoint| match *waypoint as i8 {
            0 => -6,
            w => -w,
        });
    crate::part1::process(puzzle)
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn examples(#[case] input: &str, #[case] expected: u16) -> Result<()> {
        let input: Puzzle = input.parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }

    #[rstest]
    #[case::puzzle("input.txt", 5497)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: u16) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
