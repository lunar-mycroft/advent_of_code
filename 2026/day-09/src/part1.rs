use glam::IVec2;

use crate::{Puzzle, Tile};

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(mut puzzle: Puzzle) -> u64 {
    puzzle = deduce(puzzle);
    puzzle
        .tiles
        .positions()
        .map(|pos| {
            (
                pos,
                match puzzle.tiles[pos] {
                    Tile::Obstruction | Tile::Damaged => 0,
                    Tile::Vertical => 2,
                    Tile::Horizontal => 3,
                    Tile::TopLeft => 5,
                    Tile::TopRight => 7,
                    Tile::BotLeft => 11,
                    Tile::BotRight => 13,
                },
            )
        })
        .map(|(pos, base)| {
            base * u64::try_from(pos.y + 1000 * pos.x + 1)
                .expect("position to be in the correct quad")
        })
        .sum()
}

fn deduce(mut puzzle: Puzzle) -> Puzzle {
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

enum Connection {
    Yes,
    No,
    Maybe,
}

fn insert_tile(up: Tile, right: Tile, down: Tile, left: Tile) -> Option<Tile> {
    let by_elim = {
        let no_u = matches!(
            up,
            Tile::Horizontal | Tile::BotLeft | Tile::BotRight | Tile::Obstruction
        );
        let no_r = matches!(
            right,
            Tile::Vertical | Tile::TopLeft | Tile::BotLeft | Tile::Obstruction
        );
        let no_d = matches!(
            down,
            Tile::Horizontal | Tile::TopLeft | Tile::TopRight | Tile::Obstruction
        );
        let no_l = matches!(
            left,
            Tile::Vertical | Tile::TopRight | Tile::BotRight | Tile::Obstruction
        );
        match (no_u, no_r, no_d, no_l) {
            (true, true, false, false) => Some(Tile::TopRight),
            (true, false, true, false) => Some(Tile::Horizontal),
            (true, false, false, true) => Some(Tile::TopLeft),
            (false, true, true, false) => Some(Tile::BotRight),
            (false, true, false, true) => Some(Tile::Vertical),
            (false, false, true, true) => Some(Tile::BotLeft),
            (_, true, true, true)
            | (true, true, true, false)
            | (true, true, false, true)
            | (true, false, true, true) => return None,
            (false, false, _, false)
            | (false, true, false, false)
            | (false, false, false, true)
            | (true, false, false, false) => None,
        }
    };
    let by_req = {
        let u = matches!(up, Tile::Vertical | Tile::TopLeft | Tile::TopRight);
        let r = matches!(right, Tile::Horizontal | Tile::TopRight | Tile::BotRight);
        let d = matches!(down, Tile::Vertical | Tile::BotLeft | Tile::BotRight);
        let l = matches!(left, Tile::Horizontal | Tile::TopLeft | Tile::BotLeft);
        match (u, r, d, l) {
            (true, true, false, false) => Some(Tile::BotLeft),
            (true, false, true, false) => Some(Tile::Vertical),
            (true, false, false, true) => Some(Tile::BotRight),
            (false, true, true, false) => Some(Tile::TopLeft),
            (false, true, false, true) => Some(Tile::Horizontal),
            (false, false, true, true) => Some(Tile::TopRight),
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
    match (by_elim, by_req) {
        (None, None) => None,
        (None, Some(t)) | (Some(t), None) => Some(t),
        (Some(a), Some(b)) => (a == b).then_some(a),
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
    #[case(b"#..#", Some(Tile::TopLeft))]
    #[case(b"##..", Some(Tile::TopRight))]
    #[case(b"#7.F", Some(Tile::Horizontal))]
    #[case(b".##.", Some(Tile::BotRight))]
    #[case(b"..##", Some(Tile::BotLeft))]
    #[case(b"#.#.", Some(Tile::Horizontal))]
    #[case(b".#.#", Some(Tile::Vertical))]
    #[case(b"F.F#", Some(Tile::BotLeft))]
    #[case(b"L.L#", Some(Tile::TopLeft))]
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
