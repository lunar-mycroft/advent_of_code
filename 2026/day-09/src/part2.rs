use glam::IVec2;
use tap::prelude::*;

use crate::{Puzzle, Tile};

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle) -> u64 {
    let mut dsu = Dsu {
        parents: common::grid::Grid::from_positions(
            |pos| match puzzle.get_or_obstruction(pos) {
                Tile::Wall => None,
                Tile::Damaged
                | Tile::UpDown
                | Tile::RightLeft
                | Tile::RightDown
                | Tile::DownLeft
                | Tile::UpRight
                | Tile::UpLeft => Some(pos),
            },
            puzzle.tiles.size(),
        ),
    };
    for (pos, (a, b)) in puzzle
        .tiles
        .positions()
        .map(|pos| (pos, puzzle.tiles[pos]))
        .filter_map(|(pos, tile)| (pos, tile.connects_to_pos()?).pipe(Some))
    {
        dsu.join(pos, pos + a);
        dsu.join(pos, pos + b);
    }

    let puzzle = deduce(puzzle, &mut dsu);
    puzzle.print_cost()
}

fn deduce(mut puzzle: Puzzle, dsu: &mut Dsu) -> Puzzle {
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
            if let Some(new_tile) =
                insert_tile2(up, right, down, left, pos, |a, b| dsu.creates_cycle(a, b))
            {
                count += 1;
                puzzle.tiles[pos] = new_tile;
                let (a, b) = new_tile.connects_to_pos().expect("");
                dsu.join(pos, pos + a);
                dsu.join(pos, pos + b);
            }
        }
        if count == 0 {
            break;
        }
    }
    puzzle
}

fn insert_tile2(
    up: Tile,
    right: Tile,
    down: Tile,
    left: Tile,
    pos: IVec2,
    pred: impl Fn(IVec2, IVec2) -> bool,
) -> Option<Tile> {
    // connected
    let uc = matches!(up, Tile::UpDown | Tile::RightDown | Tile::DownLeft);
    let rc = matches!(right, Tile::RightLeft | Tile::DownLeft | Tile::UpLeft);
    let dc = matches!(down, Tile::UpDown | Tile::UpRight | Tile::UpLeft);
    let lc = matches!(left, Tile::RightLeft | Tile::RightDown | Tile::UpRight);

    // blocked
    #[rustfmt::skip]
    let ub = matches!(up,Tile::RightLeft | Tile::UpRight | Tile::UpLeft | Tile::Wall)
        || (!uc && pred(pos, pos - IVec2::Y));
    #[rustfmt::skip]
    let rb = matches!(right,Tile::UpDown | Tile::RightDown | Tile::UpRight | Tile::Wall)
        || (!rc && pred(pos, pos + IVec2::X));
    #[rustfmt::skip]
    let db = matches!(down,Tile::RightLeft | Tile::RightDown | Tile::DownLeft | Tile::Wall)
        || (!dc && pred(pos, pos + IVec2::Y));
    #[rustfmt::skip]
    let lb = matches!(left,Tile::UpDown | Tile::DownLeft | Tile::UpLeft | Tile::Wall)
        || (!lc && pred(pos, pos - IVec2::X));

    match (ub, rb, db, lb) {
        (true, true, false, false) => return Some(Tile::DownLeft),
        (true, false, true, false) => return Some(Tile::RightLeft),
        (true, false, false, true) => return Some(Tile::RightDown),
        (false, true, true, false) => return Some(Tile::UpLeft),
        (false, true, false, true) => return Some(Tile::UpDown),
        (false, false, true, true) => return Some(Tile::UpRight),
        _ => {}
    }

    match (uc, rc, dc, lc) {
        (true, true, _, _) => return Some(Tile::UpRight),
        (true, _, true, _) => return Some(Tile::UpDown),
        (true, _, _, true) => return Some(Tile::UpLeft),
        (_, true, true, _) => return Some(Tile::RightDown),
        (_, true, _, true) => return Some(Tile::RightLeft),
        (_, _, true, true) => return Some(Tile::DownLeft),
        (false, false, _, false)
        | (false, false, false, true)
        | (false, true, false, false)
        | (true, false, false, false) => {}
    }

    // free
    #[rustfmt::skip]
    let uf = matches!(up, Tile::UpDown | Tile::RightDown | Tile::DownLeft | Tile::Damaged);
    #[rustfmt::skip]
    let rf = matches!(right, Tile::RightLeft | Tile::DownLeft | Tile::UpLeft | Tile::Damaged);
    #[rustfmt::skip]
    let df = matches!(down, Tile::UpDown | Tile::UpRight | Tile::UpLeft | Tile::Damaged);
    #[rustfmt::skip]
    let lf = matches!(left, Tile::RightLeft | Tile::RightDown | Tile::UpRight | Tile::Damaged);

    if lb && rb && ((uc && df) || (uf && dc)) {
        Some(Tile::UpDown)
    } else if ub && db && ((lc && rf) || (lf && rc)) {
        Some(Tile::RightLeft)
    } else {
        None
    }
}

#[expect(unused)]
fn insert_tile(
    up: Tile,
    right: Tile,
    down: Tile,
    left: Tile,
    pos: IVec2,
    pred: impl Fn(IVec2, IVec2) -> bool,
) -> Option<Tile> {
    use itertools::Itertools as _;

    let required = {
        let uc = matches!(up, Tile::UpDown | Tile::RightDown | Tile::DownLeft);
        let rc = matches!(right, Tile::RightLeft | Tile::DownLeft | Tile::UpLeft);
        let dc = matches!(down, Tile::UpDown | Tile::UpRight | Tile::UpLeft);
        let lc = matches!(left, Tile::RightLeft | Tile::RightDown | Tile::UpRight);
        match (uc, rc, dc, lc) {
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
        .filter(|&t| match t.connects_to_pos() {
            Some((a, b)) => !(pred(pos, pos + a) || pred(pos, pos + b)),
            None => unreachable!(),
        })
    };
    if let Some(tile) = required {
        return Some(tile);
    }
    {
        let ub = matches!(
            up,
            Tile::RightLeft | Tile::UpRight | Tile::UpLeft | Tile::Wall
        );
        let rb = matches!(
            right,
            Tile::UpDown | Tile::RightDown | Tile::UpRight | Tile::Wall
        );
        let db = matches!(
            down,
            Tile::RightLeft | Tile::RightDown | Tile::DownLeft | Tile::Wall
        );
        let lb = matches!(
            left,
            Tile::UpDown | Tile::DownLeft | Tile::UpLeft | Tile::Wall
        );
        match (ub, rb, db, lb) {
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
    }
    .iter()
    .copied()
    .filter(|&t| match t.connects_to_pos() {
        Some((a, b)) => pred(a, b),
        None => unreachable!(),
    })
    .exactly_one()
    .ok()
}

struct Dsu {
    parents: common::grid::Grid<Option<IVec2>>,
}

impl Dsu {
    fn root(&self, mut pos: IVec2) -> Option<IVec2> {
        loop {
            let parent = self.parents.get(pos).copied().flatten()?;
            if parent == pos {
                break Some(pos);
            }
            pos = parent;
        }
    }

    fn join(&mut self, a: IVec2, b: IVec2) -> bool {
        match (self.root(a), self.root(b)) {
            (None | Some(_), None) | (None, Some(_)) => false,
            (Some(root_a), Some(root_b)) if root_a == root_b => false,
            (Some(root_a), Some(root_b)) => {
                self.parents[root_a] = Some(root_b);
                true
            }
        }
    }

    fn creates_cycle(&self, a: IVec2, b: IVec2) -> bool {
        match (self.root(a), self.root(b)) {
            (None | Some(_), None) | (None, Some(_)) => false,
            (Some(root_a), Some(root_b)) => root_a == root_b,
        }
    }
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example01("example01.txt", 662_985)]
    #[case::example03("example03.txt", 2_663_193)]
    #[case::puzzle("input.txt", 8_729_634_752)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: u64) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
