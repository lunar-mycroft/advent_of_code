use crate::Puzzle;

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle) -> u32 {
    let (mut seen, mut todo, mut out) = (
        vec![false; 10_000],
        std::collections::VecDeque::with_capacity(1_000),
        0u32,
    );
    todo.push_back(0u32);
    seen[0] = true;

    while let Some(digits) = todo.pop_front() {
        for &button in &puzzle.buttons {
            let next = button.press(digits);
            if next < 10_000 && !seen[next as usize] {
                todo.push_back(next);
                seen[next as usize] = true;
                out += next;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example("example.txt", 35_332_647)]
    #[case::puzzle("input.txt", 41_361_389)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: u32) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
