use std::collections::VecDeque;

use common::grid::Grid;
use glam::IVec2;
use tap::prelude::*;

use crate::{Puzzle, Tile};

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(Puzzle { regions }: Puzzle) -> u64 {
    regions.iter().map(find_distances).product()
}

fn find_distances(region: &Grid<Tile>) -> u64 {
    let mut distances = Grid::from_positions(
        |pos| match region[pos] {
            Tile::Robot => 0,
            Tile::Path | Tile::Crystal | Tile::Shelter => u64::MAX,
        },
        region.size(),
    );
    let mut queue = region.len().pipe(VecDeque::with_capacity);
    queue.extend(
        distances
            .positions()
            .filter(|&pos| region[pos] == Tile::Robot)
            .map(|pos| (pos, 0)),
    );
    while let Some((pos, dist)) = queue.pop_front() {
        let current = distances[pos];
        if current < dist {
            continue;
        }
        distances[pos] = dist;
        [IVec2::X, IVec2::Y, -IVec2::X, -IVec2::Y]
            .into_iter()
            .map(|dir| dir + pos)
            .filter_map(|next| match region.get(next).copied()? {
                Tile::Crystal => None,
                Tile::Robot | Tile::Shelter | Tile::Path => (next, dist + 1).pipe(Some),
            })
            .pipe(|iter| queue.extend(iter));
    }
    region
        .positions()
        .map(|pos| match region[pos] {
            Tile::Path | Tile::Crystal | Tile::Robot => 0,
            Tile::Shelter => distances[pos],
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
    #[case::puzzle("input.txt", 0)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: u64) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
