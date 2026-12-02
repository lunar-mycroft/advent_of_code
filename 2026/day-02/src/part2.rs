use std::collections::HashMap;

use tap::prelude::*;

use crate::Puzzle;

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle) -> u16 {
    let mut counts =
        puzzle
            .program
            .into_iter()
            .fold(HashMap::with_capacity(6), |mut map, waypoint| {
                *map.entry(waypoint).or_insert(0u16) += 1;
                map
            });
    let (mut current, mut distance) = (
        crate::Waypoint::Red,
        if counts.contains_key(&crate::Waypoint::Red) {
            6
        } else {
            0
        },
    );
    loop {
        distance += match counts.remove(&current) {
            None => match (0i8..6)
                .rev()
                .filter_map(crate::Waypoint::from_i8)
                .find(|w| counts.contains_key(w))
            {
                Some(waypoint) => {
                    let delta = match (waypoint as i8 - current as i8).rem_euclid(6) {
                        ..0 => unreachable!(),
                        0 => 6u16,
                        delta => u16::try_from(delta).expect("unknown to be positive"),
                    };
                    current = waypoint;
                    delta
                }
                None => break,
            },
            Some(n) => (n - 1) * 6,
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
