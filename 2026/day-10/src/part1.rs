use common::grid::Grid;

use crate::{Puzzle, Tile};

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(Puzzle { regions }: Puzzle) -> u64 {
    regions.iter().map(sum_of_distances).product()
}

fn sum_of_distances(region: &Grid<Tile>) -> u64 {
    let distances = crate::region_distances(region);
    region
        .positions()
        .map(|pos| match region[pos] {
            Tile::Path | Tile::Crystal | Tile::Shelter => 0,
            Tile::Robot => distances[pos],
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example("example.txt", 48_384)]
    #[case::puzzle("input.txt", 31_473_598_464)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: u64) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
