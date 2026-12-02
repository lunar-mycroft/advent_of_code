use crate::{Puzzle, Waypoint};

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle) -> u16 {
    let counts = puzzle
        .program
        .into_iter()
        .fold([0u16; 6], |mut map, waypoint| {
            map[waypoint.as_usize()] += 1;
            map
        });
    let mut current = Waypoint::Red;
    [
        Waypoint::Red,
        Waypoint::Violet,
        Waypoint::Blue,
        Waypoint::Green,
        Waypoint::Yellow,
        Waypoint::Orange,
    ]
    .into_iter()
    .map(|canidate| (canidate, counts[canidate.as_usize()]))
    .filter(|(_, count)| *count > 0)
    .map(|(waypoint, count)| current.move_to(waypoint) + (count - 1) * 6)
    .sum::<u16>()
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
