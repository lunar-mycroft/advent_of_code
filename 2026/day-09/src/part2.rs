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
    // blocked
    #[rustfmt::skip]
    let mut ub = matches!(up,Tile::RightLeft | Tile::UpRight | Tile::UpLeft | Tile::Wall);
    #[rustfmt::skip]
    let mut rb = matches!(right,Tile::UpDown | Tile::RightDown | Tile::UpRight | Tile::Wall);
    #[rustfmt::skip]
    let mut db = matches!(down,Tile::RightLeft | Tile::RightDown | Tile::DownLeft | Tile::Wall);
    #[rustfmt::skip]
    let mut lb = matches!(left,Tile::UpDown | Tile::DownLeft | Tile::UpLeft | Tile::Wall);

    // connected
    let uc = matches!(up, Tile::UpDown | Tile::RightDown | Tile::DownLeft);
    let rc = matches!(right, Tile::RightLeft | Tile::DownLeft | Tile::UpLeft);
    let dc = matches!(down, Tile::UpDown | Tile::UpRight | Tile::UpLeft);
    let lc = matches!(left, Tile::RightLeft | Tile::RightDown | Tile::UpRight);

    // free
    #[rustfmt::skip]
    let uf = matches!(up, Tile::UpDown | Tile::RightDown | Tile::DownLeft | Tile::Damaged);
    #[rustfmt::skip]
    let rf = matches!(right, Tile::RightLeft | Tile::DownLeft | Tile::UpLeft | Tile::Damaged);
    #[rustfmt::skip]
    let df = matches!(down, Tile::UpDown | Tile::UpRight | Tile::UpLeft | Tile::Damaged);
    #[rustfmt::skip]
    let lf = matches!(left, Tile::RightLeft | Tile::RightDown | Tile::UpRight | Tile::Damaged);

    if !lc && pred(pos, pos - IVec2::X) {
        lb = true;
    }
    if !rc && pred(pos, pos + IVec2::X) {
        rb = true;
    }
    if !uc && pred(pos, pos - IVec2::Y) {
        ub = true;
    }
    if !dc && pred(pos, pos + IVec2::Y) {
        db = true;
    }
    #[expect(clippy::useless_let_if_seq)]
    let mut n = (lb && rb).then_some(Tile::UpDown);

    if ub && db {
        n = Some(Tile::RightLeft);
    }

    if lb && ub && rf && df {
        n = Some(Tile::RightDown);
    }
    if rb && ub && lf && df {
        n = Some(Tile::DownLeft);
    }
    if lb && db && rf && uf {
        n = Some(Tile::UpRight);
    }
    if rb && db && lf && uf {
        n = Some(Tile::UpLeft);
    }

    if lb && rb && uc && df {
        n = Some(Tile::UpDown);
    }
    if lb && rb && uf && dc {
        n = Some(Tile::UpDown);
    }
    if ub && db && lc && rf {
        n = Some(Tile::RightLeft);
    }
    if ub && db && lf && rc {
        n = Some(Tile::RightLeft);
    }

    if rc && dc {
        n = Some(Tile::RightDown);
    }
    if lc && dc {
        n = Some(Tile::DownLeft);
    }
    if rc && uc {
        n = Some(Tile::UpRight);
    }
    if lc && uc {
        n = Some(Tile::UpLeft);
    }

    if uc && dc {
        n = Some(Tile::UpDown);
    }
    if lc && rc {
        n = Some(Tile::RightLeft);
    }

    n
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
        let u_c = matches!(up, Tile::UpDown | Tile::RightDown | Tile::DownLeft);
        let r_c = matches!(right, Tile::RightLeft | Tile::DownLeft | Tile::UpLeft);
        let d_c = matches!(down, Tile::UpDown | Tile::UpRight | Tile::UpLeft);
        let l_c = matches!(left, Tile::RightLeft | Tile::RightDown | Tile::UpRight);
        match (u_c, r_c, d_c, l_c) {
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
