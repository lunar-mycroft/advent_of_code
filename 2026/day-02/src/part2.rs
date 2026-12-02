use std::collections::HashMap;

use tap::prelude::*;

use crate::{Puzzle, Waypoint};

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle) -> u16 {
    let counts = puzzle
        .program
        .into_iter()
        .fold(HashMap::with_capacity(6), |mut map, waypoint| {
            *map.entry(waypoint).or_insert(0u16) += 1;
            map
        });
    let mut current = Waypoint::Red;
    counts.get(&Waypoint::Red).copied().unwrap_or(0) * 6
        + [
            Waypoint::Violet,
            Waypoint::Blue,
            Waypoint::Green,
            Waypoint::Yellow,
            Waypoint::Orange,
        ]
        .into_iter()
        .filter_map(|canidate| (canidate, counts.get(&canidate).copied()?).pipe(Some))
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
