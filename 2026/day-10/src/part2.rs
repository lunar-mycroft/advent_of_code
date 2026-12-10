use common::grid::Grid;
use glam::IVec2;
use tap::prelude::*;

use crate::{Puzzle, Tile};

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(Puzzle { regions }: Puzzle) -> u64 {
    regions.iter().map(distance).product()
}

fn distance(region: &Grid<Tile>) -> u64 {
    let heuristic = crate::region_distances(region);
    let (robots, shelters): (heapless::Vec<IVec2, 16, u8>, heapless::Vec<IVec2, 16, u8>) =
        region.positions().fold(
            (heapless::Vec::new(), heapless::Vec::new()),
            |(mut s, mut e), p| {
                match region[p] {
                    Tile::Path | Tile::Crystal => {}
                    Tile::Robot => s.push(p).expect("Not to fill the vec"),
                    Tile::Shelter => e.push(p).expect("Not to fill the vec"),
                }
                (s, e)
            },
        );
    let (mut queue, mut min_cost) = (
        region
            .len()
            .pipe(std::collections::BinaryHeap::with_capacity),
        {
            let mut fx = rustc_hash::FxHashMap::default();
            fx.reserve(region.len());
            fx
        },
    );
    queue.push(Entry {
        key: 0,
        positions: robots.clone(),
        steps: 0,
    });
    min_cost.insert(robots, 0u64);
    while let Some(Entry {
        key: _,
        positions,
        steps,
    }) = queue.pop()
    {
        if positions == shelters {
            return steps;
        }
        if steps > min_cost[&positions] {
            continue;
        }
        [IVec2::X, IVec2::Y, -IVec2::X, -IVec2::Y]
            .into_iter()
            .map(|dir| {
                positions
                    .iter()
                    .map(|&p| {
                        let n = p + dir;
                        match region.get(n) {
                            Some(Tile::Crystal) | None => p,
                            Some(Tile::Path | Tile::Robot | Tile::Shelter) => n,
                        }
                    })
                    .collect::<heapless::Vec<_, 16, u8>>()
            })
            .for_each(|next| {
                let (s, h) = (
                    steps + 1,
                    next.iter()
                        .filter_map(|&p| heuristic.get(p).copied())
                        .max()
                        .unwrap_or(u64::MAX),
                );
                if min_cost.get(&next).is_none_or(|&c| s < c) {
                    queue.push(Entry {
                        key: s + h,
                        positions: next.clone(),
                        steps: s,
                    });
                    min_cost.insert(next, s);
                }
            });
    }
    unreachable!()
}

struct Entry {
    key: u64,
    positions: heapless::Vec<IVec2, 16, u8>,
    steps: u64,
}

impl std::cmp::PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl std::cmp::Eq for Entry {}

impl std::cmp::PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl std::cmp::Ord for Entry {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.key.cmp(&other.key).reverse()
    }
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example("example.txt", 11_424)]
    #[case::puzzle("input.txt", 798_033_600)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: u64) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
