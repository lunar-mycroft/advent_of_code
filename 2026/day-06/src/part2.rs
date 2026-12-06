use std::collections::HashMap;

use glam::IVec2;
use tap::prelude::*;

use crate::Puzzle;

pub const PUZZLE_REF: [IVec2; 3] = [
    IVec2 { x: 47, y: 30 },
    IVec2 { x: 29, y: 59 },
    IVec2 { x: 56, y: 35 },
];

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle, target_node: u16, ref_coords: [IVec2; 3]) -> IVec2 {
    let side = puzzle.nodes.len().isqrt();
    let (mut coordinates, mut row, mut buff) = (
        puzzle.nodes.len().pipe(HashMap::with_capacity),
        Vec::with_capacity(side),
        Vec::with_capacity(side),
    );
    let origin_node = puzzle
        .nodes
        .iter()
        .filter_map(|(&node, edges)| (edges.len() == 2).then_some(node))
        .min()
        .expect("To find a corner");
    coordinates.insert(origin_node, IVec2::ZERO);
    row.push(origin_node);
    // fill the first row
    {
        let (mut coord, mut node) = (
            IVec2::X,
            puzzle.nodes[&origin_node]
                .iter()
                .copied()
                .min()
                .expect("Corner to have edges"),
        );
        loop {
            coordinates.insert(node, coord);
            row.push(node);
            if puzzle.nodes[&node].len() == 2 {
                break;
            }
            coord += IVec2::X;
            node = *puzzle.nodes[&node]
                .iter()
                .filter(|&node| !coordinates.contains_key(node))
                .min_by_key(|&node| puzzle.nodes[node].len())
                .expect("To find a next node");
        }
    }
    // fill the remaining rows
    while !row.is_empty() {
        buff.clear();
        row.iter()
            .flat_map(|node| {
                puzzle.nodes[node]
                    .iter()
                    .filter(|&n| !coordinates.contains_key(n))
                    .map(|&n| (n, coordinates[node] + IVec2::Y))
            })
            .pipe(|it| buff.extend(it));
        row.clear();
        row.extend(buff.iter().map(|(n, _)| *n));
        coordinates.extend(buff.iter().copied());
    }
    let current_basis = coordinates[&2] - coordinates[&1];
    let target_basis = (ref_coords[1]) - (ref_coords[0]);
    let delta = {
        let delta = coordinates[&target_node] - coordinates[&1];
        // checked delta
        if current_basis.abs().x == target_basis.abs().x {
            IVec2 {
                x: delta.x * current_basis.x / target_basis.x,
                y: delta.y * current_basis.y / target_basis.y,
            }
        } else if current_basis.abs().x == target_basis.abs().y {
            IVec2 {
                x: delta.y * current_basis.y / target_basis.x,
                y: delta.x * current_basis.x / target_basis.y,
            }
        } else {
            panic!()
        }
    };
    (ref_coords[0]) + (delta)
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    const EXAMPLE_REF: [IVec2; 3] = [
        IVec2 { x: 11, y: 20 },
        IVec2 { x: 10, y: 22 },
        IVec2 { x: 12, y: 20 },
    ];

    #[rstest]
    #[case::example("example.txt", 7, EXAMPLE_REF, IVec2 { x: 12, y: 22 })]
    #[case::puzzle("input.txt", 2026, PUZZLE_REF, IVec2 { x: 32, y: 50 })]
    fn finds_solution(
        #[case] input_path: &str,
        #[case] target_node: u16,
        #[case] ref_coords: [IVec2; 3],
        #[case] expected: IVec2,
    ) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input, target_node, ref_coords);
        assert_eq!(output, expected);
        Ok(())
    }
}
