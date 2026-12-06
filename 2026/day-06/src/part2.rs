use glam::IVec2;
use tap::prelude::*;

use crate::Puzzle;

pub const PUZZLE_REF: [IVec2; 3] = [
    IVec2 { x: 47, y: 30 },
    IVec2 { x: 29, y: 59 },
    IVec2 { x: 56, y: 35 },
];

#[allow(clippy::needless_pass_by_value)]
pub fn process(
    puzzle: Puzzle,
    target_id: u16,
    ref_coords: [IVec2; 3],
) -> color_eyre::Result<IVec2> {
    let summary = crate::PuzzleSummary::new(puzzle, target_id)?;
    let current_basis = summary.references[1] - summary.references[0];
    let target_basis = ref_coords[1] - ref_coords[0];
    let delta = {
        let delta = summary.target - summary.references[0];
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
    (ref_coords[0] + delta).pipe(Ok)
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
        let output = process(input, target_node, ref_coords)?;
        assert_eq!(output, expected);
        Ok(())
    }
}
