use std::collections::BTreeMap;

use crate::{Instruction, Predicate, Puzzle};

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle) -> i64 {
    let (mut ranges, mut buff) = (BTreeMap::new(), Vec::new());
    ranges.insert(2026, 2027);
    for Instruction {
        num,
        acc_sign,
        pred,
    } in puzzle.instructions.into_iter().rev()
    {
        if ranges.is_empty() {
            return 0;
        }
        buff.clear();
        buff.extend(ranges.iter().map(|(&a, &b)| (a, b)));
        ranges.clear();
        for &(start, end) in &buff {
            let new = if acc_sign > 0 {
                (start - num, end - num)
            } else {
                (num - (end - 1), num - start + 1)
            };
            match pred {
                Predicate::True => {
                    insert_range(&mut ranges, new);
                }
                Predicate::Gt(bound) => {
                    let original = (start, end.min(bound + 1));
                    let new = (new.0.max(bound + 1), new.1);
                    if original.0 < original.1 {
                        insert_range(&mut ranges, original);
                    }
                    if new.0 < new.1 {
                        insert_range(&mut ranges, new);
                    }
                }
                Predicate::Lt(bound) => {
                    let original = (start.max(bound), end);
                    let new = (new.0, new.1.min(bound));
                    if original.0 < original.1 {
                        insert_range(&mut ranges, original);
                    }
                    if new.0 < new.1 {
                        insert_range(&mut ranges, new);
                    }
                }
            }
        }
    }
    ranges.into_iter().map(|(start, end)| end - start).sum()
}

#[inline]
fn insert_range(ranges: &mut BTreeMap<i64, i64>, (a, b): (i64, i64)) {
    match ranges.range(..=a).next_back() {
        _ if a == b => {}
        Some((&start, &end)) if end >= a => {
            ranges.remove(&start);
            ranges.insert(start, b.max(end));
        }
        _ => {
            ranges.insert(a, b);
        }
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
