use glam::IVec2;

use crate::{Puzzle, Tile};

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle) -> u64 {
    deduce(puzzle).print_cost()
}

#[must_use]
pub fn deduce(mut puzzle: Puzzle) -> Puzzle {
    loop {
        let mut count = 0;
        for pos in puzzle.tiles.positions() {
            if puzzle.tiles[pos] != Tile::Damaged {
                continue;
            }
            let (up, right, down, left) = (
                puzzle.get_or_obstruction(pos - IVec2::Y),
                puzzle.get_or_obstruction(pos + IVec2::X),
                puzzle.get_or_obstruction(pos + IVec2::Y),
                puzzle.get_or_obstruction(pos - IVec2::X),
            );
            if let Some(new_tile) = insert_tile(up, right, down, left) {
                count += 1;
                puzzle.tiles[pos] = new_tile;
            }
        }
        if count == 0 {
            break;
        }
    }
    puzzle
}

fn insert_tile(up: Tile, right: Tile, down: Tile, left: Tile) -> Option<Tile> {
    let possible = {
        let no_u = matches!(
            up,
            Tile::RightLeft | Tile::UpRight | Tile::UpLeft | Tile::Wall
        );
        let no_r = matches!(
            right,
            Tile::UpDown | Tile::RightDown | Tile::UpRight | Tile::Wall
        );
        let no_d = matches!(
            down,
            Tile::RightLeft | Tile::RightDown | Tile::DownLeft | Tile::Wall
        );
        let no_l = matches!(
            left,
            Tile::UpDown | Tile::DownLeft | Tile::UpLeft | Tile::Wall
        );
        match (no_u, no_r, no_d, no_l) {
            (true, true, false, false) => &[Tile::DownLeft][..],
            (true, false, true, false) => &[Tile::RightLeft],
            (true, false, false, true) => &[Tile::RightDown],
            (false, true, true, false) => &[Tile::UpLeft],
            (false, true, false, true) => &[Tile::UpDown],
            (false, false, true, true) => &[Tile::UpRight],
            (true, false, false, false) => &[Tile::RightLeft, Tile::RightDown, Tile::DownLeft],
            (false, true, false, false) => &[Tile::UpDown, Tile::DownLeft, Tile::UpLeft],
            (false, false, true, false) => &[Tile::RightLeft, Tile::UpRight, Tile::UpLeft],
            (false, false, false, true) => &[Tile::UpDown, Tile::RightDown, Tile::UpRight],
            (false, false, false, false) => &[
                Tile::RightLeft,
                Tile::UpDown,
                Tile::RightDown,
                Tile::DownLeft,
                Tile::UpRight,
                Tile::UpLeft,
            ],
            (_, true, true, true)
            | (true, true, true, false)
            | (true, true, false, true)
            | (true, false, true, true) => &[],
        }
    };
    let required = {
        let u = matches!(up, Tile::UpDown | Tile::RightDown | Tile::DownLeft);
        let r = matches!(right, Tile::RightLeft | Tile::DownLeft | Tile::UpLeft);
        let d = matches!(down, Tile::UpDown | Tile::UpRight | Tile::UpLeft);
        let l = matches!(left, Tile::RightLeft | Tile::RightDown | Tile::UpRight);
        match (u, r, d, l) {
            (true, true, false, false) => Some(Tile::UpRight),
            (true, false, true, false) => Some(Tile::UpDown),
            (true, false, false, true) => Some(Tile::UpLeft),
            (false, true, true, false) => Some(Tile::RightDown),
            (false, true, false, true) => Some(Tile::RightLeft),
            (false, false, true, true) => Some(Tile::DownLeft),
            (false, false, _, false)
            | (false, false, false, true)
            | (false, true, false, false)
            | (true, false, false, false)
            | (true, true, false, true) => None,
            (true, false | true, true, true)
            | (true, true, true, false)
            | (false, true, true, true) => return None,
        }
    };
    match (possible, required) {
        ([] | &[_, _, ..], None) => None,
        (&[t], None) => Some(t),
        (arr, Some(t)) if arr.contains(&t) => Some(t),
        (&[a], Some(b)) if a != b => panic!("Conflicting solution"),
        (_, Some(_)) => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use itertools::Itertools as _;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example("example01.txt", 290_521)]
    #[case::example("example02.txt", 50_104)]
    #[case::example("example03.txt", 1_853_455)]
    #[case::puzzle("input.txt", 8_055_099_007)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: u64) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }

    #[rstest]
    #[case(b"#..#", Some(Tile::RightDown))]
    #[case(b"##..", Some(Tile::DownLeft))]
    #[case(b"#7.F", Some(Tile::RightLeft))]
    #[case(b".##.", Some(Tile::UpLeft))]
    #[case(b"..##", Some(Tile::UpRight))]
    #[case(b"#.#.", Some(Tile::RightLeft))]
    #[case(b".#.#", Some(Tile::UpDown))]
    #[case(b"F.F#", Some(Tile::UpRight))]
    #[case(b"L.L#", Some(Tile::RightDown))]
    fn finds_replacement(#[case] neighbors: &[u8], #[case] expected: Option<Tile>) {
        let (up, right, down, left) = neighbors
            .iter()
            .copied()
            .filter_map(Tile::from_byte)
            .collect_tuple()
            .expect("Invalid test case");
        assert_eq!(insert_tile(up, right, down, left), expected);
    }
}
