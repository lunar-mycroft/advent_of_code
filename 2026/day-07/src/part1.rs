use std::collections::HashMap;

use color_eyre::eyre::OptionExt;
use glam::IVec2;
use tap::prelude::*;

use crate::{Instruction, Node, Puzzle};

#[allow(clippy::needless_pass_by_value)]
pub fn process(Puzzle { instructions }: Puzzle) -> color_eyre::Result<IVec2> {
    let mut cache = instructions.len().pipe(HashMap::with_capacity);
    let instructions: HashMap<_, _> = instructions.into_iter().collect();
    location_of("SHOVEL", &instructions, &mut cache).ok_or_eyre("Couldn't locate shovel")
}

fn location_of<'s>(
    node: &'s str,
    instructions: &'s HashMap<Node, Instruction>,
    cache: &mut HashMap<&'s str, IVec2>,
) -> Option<IVec2> {
    if let Some(p) = cache.get(node).copied() {
        return Some(p);
    }
    let p = match instructions.get(node)? {
        Instruction::At(p) => *p,
        Instruction::Relative { offset, from } => location_of(from, instructions, cache)? + offset,
        Instruction::Between(a, b) => {
            (location_of(a, instructions, cache)? + location_of(b, instructions, cache)?) / 2
        }
    };
    cache.insert(node, p);
    Some(p)
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example("example.txt", IVec2 { x: 10_185, y: 13_797 })]
    #[case::puzzle("input.txt", IVec2 { x: 13_156, y: 13_841 })]
    fn finds_solution(#[case] input_path: &str, #[case] expected: IVec2) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input)?;
        assert_eq!(output, expected);
        Ok(())
    }
}
