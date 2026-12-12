use std::collections::VecDeque;

use common::grid::Grid;
use glam::IVec2;
use tap::prelude::*;

use crate::Puzzle;

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle) -> u64 {
    let (mut next, mut current): (Vec<_>, Vec<_>) = (
        puzzle.rooms.len().pipe(Vec::with_capacity),
        puzzle.rooms.iter().map(Room::new).collect(),
    );
    for _ in 0..9 {
        next.clear();
        current
            .iter()
            .map(|r| r.recurse(&current))
            .pipe(|iter| next.extend(iter));
        (current, next) = (next, current);
    }
    current[0].cost_rl.expect("To find a solution")
}

struct Room<'r> {
    recursive: &'r Grid<usize>,
    cost_tr: Option<u64>,
    cost_tb: Option<u64>,
    cost_tl: Option<u64>,
    cost_rb: Option<u64>,
    cost_rl: Option<u64>,
    cost_bl: Option<u64>,
}

impl<'r> Room<'r> {
    fn new(crate::Room { mundane, recursive }: &'r crate::Room) -> Self {
        let cost_grid = |start: IVec2| {
            let (mut distances, mut queue) = (
                Grid::from_value(None::<u64>, mundane.size()),
                mundane.len().pipe(VecDeque::with_capacity),
            );
            queue.push_back((start, 0u64));
            while let Some((pos, cost)) = queue.pop_front() {
                if !mundane.get(pos).copied().unwrap_or(false) {
                    continue;
                }
                if distances
                    .get(pos)
                    .copied()
                    .flatten()
                    .is_some_and(|old| old < cost)
                {
                    continue;
                }
                match distances.get_mut(pos) {
                    Some(c) => {
                        *c = Some(cost);
                    }
                    None => continue,
                }
                [IVec2::X, IVec2::Y, -IVec2::X, -IVec2::Y]
                    .into_iter()
                    .map(|dir| (pos + dir, cost + 1))
                    .pipe(|iter| queue.extend(iter));
            }
            distances
        };
        let IVec2 { x: w, y: h } = mundane.size();
        let (top, right, bottom, left) = (
            (0..w)
                .map(|x| IVec2 { x, y: 0 })
                .find(|&pos| mundane[pos])
                .expect("To find an opening"),
            (0..h)
                .map(|y| IVec2 { x: w - 1, y })
                .find(|&pos| mundane[pos])
                .expect("To find an opening"),
            (0..mundane.size().x)
                .map(|x| IVec2 { x, y: h - 1 })
                .find(|&pos| mundane[pos])
                .expect("To find an opening"),
            (0..h)
                .map(|y| IVec2 { x: 0, y })
                .find(|&pos| mundane[pos])
                .expect("To find an opening"),
        );
        let costs_from_top = cost_grid(top);
        let costs_from_right = cost_grid(right);
        Self {
            recursive,
            cost_tr: costs_from_top[right],
            cost_tb: costs_from_top[bottom],
            cost_tl: costs_from_top[left],
            cost_rb: costs_from_right[bottom],
            cost_rl: costs_from_right[left],
            cost_bl: cost_grid(bottom)[left],
        }
    }

    fn rec_distances(
        &self,
        starts: impl IntoIterator<Item = ((IVec2, Side), u64)>,
        others: &[Self],
    ) -> Grid<[Option<u64>; 4]> {
        let (mut distances, mut queue) = (
            Grid::from_value([None::<u64>; 4], self.recursive.size()),
            self.recursive.len().pipe(VecDeque::with_capacity),
        );
        queue.extend(starts);
        while let Some(((pos, side), cost)) = queue.pop_front() {
            let Some(r) = self.recursive.get(pos).and_then(|&id| others.get(id)) else {
                continue;
            };
            if distances
                .get(pos)
                .and_then(|arr| arr[side.idx()])
                .is_some_and(|old| old < cost)
            {
                continue;
            }
            distances[pos][side.idx()] = Some(cost);
            let (external, internal) = match side {
                Side::Top => (
                    (pos - IVec2::Y, Side::Bottom),
                    [
                        (Side::Left, r.cost_tl),
                        (Side::Bottom, r.cost_tb),
                        (Side::Right, r.cost_tr),
                    ],
                ),
                Side::Right => (
                    (pos + IVec2::X, Side::Left),
                    [
                        (Side::Top, r.cost_tr),
                        (Side::Left, r.cost_rl),
                        (Side::Bottom, r.cost_rb),
                    ],
                ),
                Side::Bottom => (
                    (pos + IVec2::Y, Side::Top),
                    [
                        (Side::Left, r.cost_bl),
                        (Side::Top, r.cost_tb),
                        (Side::Right, r.cost_rb),
                    ],
                ),
                Side::Left => (
                    (pos - IVec2::X, Side::Right),
                    [
                        (Side::Top, r.cost_tl),
                        (Side::Right, r.cost_rl),
                        (Side::Bottom, r.cost_bl),
                    ],
                ),
            };
            queue.push_back((external, cost + 1));
            internal
                .into_iter()
                .filter_map(|(s, c)| ((pos, s), c? + cost).pipe(Some))
                .pipe(|iter| queue.extend(iter));
        }
        distances
    }

    fn recurse(&self, others: &[Self]) -> Self {
        let IVec2 { x: w, y: h } = self.recursive.size();
        let costs_from_top =
            self.rec_distances((0..w).map(|x| ((IVec2::new(x, 0), Side::Top), 0)), others);
        let costs_from_right = self.rec_distances(
            (0..h).map(|y| ((IVec2::new(w - 1, y), Side::Right), 0)),
            others,
        );
        let costs_from_bottom = self.rec_distances(
            (0..w).map(|x| ((IVec2::new(x, h - 1), Side::Bottom), 0)),
            others,
        );
        Self {
            recursive: self.recursive,
            cost_tr: (0..h)
                .map(|y| (IVec2::new(w - 1, y), Side::Right))
                .filter_map(|(p, s)| costs_from_top[p][s.idx()])
                .min(),
            cost_tb: (0..w)
                .map(|x| (IVec2::new(x, h - 1), Side::Bottom))
                .filter_map(|(p, s)| costs_from_top[p][s.idx()])
                .min(),
            cost_tl: (0..h)
                .map(|y| (IVec2::new(0, y), Side::Left))
                .filter_map(|(p, s)| costs_from_top[p][s.idx()])
                .min(),
            cost_rb: (0..w)
                .map(|x| (IVec2::new(x, h - 1), Side::Bottom))
                .filter_map(|(p, s)| costs_from_right[p][s.idx()])
                .min(),
            cost_rl: (0..h)
                .map(|y| (IVec2::new(0, y), Side::Left))
                .filter_map(|(p, s)| costs_from_right[p][s.idx()])
                .min(),
            cost_bl: (0..h)
                .map(|y| (IVec2::new(0, y), Side::Left))
                .filter_map(|(p, s)| costs_from_bottom[p][s.idx()])
                .min(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
enum Side {
    Top,
    Right,
    Bottom,
    Left,
}

impl Side {
    fn idx(self) -> usize {
        usize::from(self as u8)
    }
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example("example.txt", 19_472_200)]
    #[case::puzzle("input.txt", 1_014_643_972_861_384)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: u64) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
