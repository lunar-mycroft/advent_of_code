use std::collections::HashMap;

use glam::Vec2;
use tap::prelude::*;

use crate::{Instruction, Node, Puzzle};

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle) -> Vec2 {
    let mut rows: HashMap<Node, _> = puzzle.instructions.len().pipe(HashMap::with_capacity);
    for (node, inst) in &puzzle.instructions {
        let mut row = match inst {
            Instruction::At(pos) => Equation {
                coefficients: [(node.clone(), 1.0)].into(),
                #[allow(clippy::cast_precision_loss)]
                pos: Vec2 {
                    x: pos.x as f32,
                    y: pos.y as f32,
                },
            },
            Instruction::Relative { offset, from } => Equation {
                coefficients: [(node.clone(), 1.0), (from.clone(), -1.0)].into(),
                #[allow(clippy::cast_precision_loss)]
                pos: Vec2 {
                    x: offset.x as f32,
                    y: offset.y as f32,
                },
            },
            Instruction::Between(a, b) => Equation {
                coefficients: [(node.clone(), 2.0), (a.clone(), -1.0), (b.clone(), -1.0)].into(),
                pos: Vec2::ZERO,
            },
        };

        for (node, other_row) in &rows {
            eliminate(&mut row, other_row, node);
        }

        if let Some((node, c1)) = row
            .coefficients
            .iter()
            .find(|(_, v)| v.abs() >= 1e-9)
            .map(|(k, v)| (k.clone(), *v))
        {
            {
                for v in row.coefficients.values_mut() {
                    *v /= c1;
                }
                row.pos /= c1;
            }
            for other_eq in rows.values_mut() {
                eliminate(other_eq, &row, &node);
            }
            rows.insert(node, row);
        }
    }

    rows["X"].pos
}

struct Equation {
    coefficients: HashMap<Node, f32>,
    pos: Vec2,
}

fn eliminate(a: &mut Equation, b: &Equation, key: &str) {
    if let Some(f) = a.coefficients.get(key).copied().filter(|f| f.abs() >= 1e-9) {
        for (k, v) in &b.coefficients {
            *a.coefficients.entry(k.clone()).or_insert(0.0) -= v * f;
        }
        a.pos -= b.pos * f;
    }
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::puzzle("input.txt", Vec2 { x: 18_726.0, y: 13_976.0 })]
    fn finds_solution(#[case] input_path: &str, #[case] expected: Vec2) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
