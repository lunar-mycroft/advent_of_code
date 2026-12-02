use crate::{Puzzle, Waypoint};

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle) -> usize {
    let (mut distance, mut overshoot) = (puzzle.program.len() * 6, 0);
    for waypoint in [
        Waypoint::Red,
        Waypoint::Violet,
        Waypoint::Blue,
        Waypoint::Green,
        Waypoint::Yellow,
        Waypoint::Orange,
    ] {
        if puzzle.program.contains(&waypoint) {
            distance -= overshoot;
            overshoot = 1;
        } else {
            overshoot += 1;
        }
    }
    distance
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
    fn examples(#[case] input: &str, #[case] expected: usize) -> Result<()> {
        let input: Puzzle = input.parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }

    #[rstest]
    #[case::puzzle("input.txt", 5497)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: usize) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
