use tap::prelude::*;

use crate::Puzzle;

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle) -> u16 {
    let (mut current, mut distance) = (crate::Waypoint::Red, 0);
    for waypoint in puzzle.program {
        distance += match (waypoint as i8 - current as i8).rem_euclid(6) {
            ..0 => unreachable!(),
            0 => 6u16,
            delta => u16::try_from(delta).expect("unknown to be positive"),
        };
        current = waypoint;
    }
    distance
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn examples(#[case] input: &str, #[case] expected: u16) -> Result<()> {
        let input: Puzzle = input.parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }

    #[rstest]
    #[case::puzzle("input.txt", 3341)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: u16) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
