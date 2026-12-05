use crate::Puzzle;

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle) -> u32 {
    let (mut todo, mut seen, mut head, mut tail) = (vec![0u32; 10_001], [false; 10_001], 0, 1);
    seen[0] = true;

    while head < tail {
        let digits = todo[head];
        head += 1;

        for button in &puzzle.buttons {
            let next = button.press(digits).min(10_000);
            let keep = next < 10_000 && !seen[next as usize];
            todo[tail] = next;
            tail += usize::from(keep);
            seen[next as usize] |= keep;
        }
    }

    todo[..tail].iter().copied().sum()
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
