use std::ops::Range;

use crate::{Instruction, Predicate, Puzzle};

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle) -> i64 {
    #[allow(clippy::single_range_in_vec_init)]
    let (mut current, mut next) = (vec![2026..2027], Vec::new());
    for Instruction {
        num,
        acc_sign,
        pred,
        ..
    } in puzzle.instructions.into_iter().rev()
    {
        #[allow(clippy::iter_with_drain)]
        for Range { start, end } in current.drain(..) {
            let new = if acc_sign > 0 {
                start - num..end - num
            } else {
                num - (end - 1)..num - start + 1
            };
            match pred {
                Predicate::True => {
                    push_range(&mut next, new);
                }
                Predicate::Gt(bound) => {
                    let original = start..end.min(bound + 1);
                    let new = new.start.max(bound + 1)..new.end;
                    push_range(&mut next, original);
                    push_range(&mut next, new);
                }
                Predicate::Lt(bound) => {
                    let original = start.max(bound)..end;
                    let new = new.start..new.end.min(bound);
                    push_range(&mut next, original);
                    push_range(&mut next, new);
                }
            }
        }
        next.sort_unstable_by_key(|r| r.start);
        next.dedup_by(|a, b| {
            if a.start <= b.end {
                b.end = b.end.max(a.end);
                true
            } else {
                false
            }
        });
        (current, next) = (next, current);
    }
    current
        .into_iter()
        .map(|Range { start, end }| end - start)
        .sum()
}

fn push_range(v: &mut Vec<Range<i64>>, r: Range<i64>) {
    if !r.is_empty() {
        v.push(r);
    }
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example("example.txt", 40)]
    #[case::puzzle("input.txt", 128_465_305_240_422)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: i64) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
