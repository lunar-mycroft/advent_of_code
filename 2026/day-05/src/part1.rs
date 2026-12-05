use crate::Puzzle;

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(puzzle: Puzzle) -> u32 {
    let (mut found, mut sum) = ([false; 1000], 0u32);
    found[0] = true;
    for _ in 0..3 {
        let mut new_found = found;
        for digit in 0..1000 {
            if !found[digit as usize] {
                continue;
            }
            for &btn in &puzzle.buttons {
                let new = btn.press(digit);
                if !new_found[new as usize] {
                    new_found[new as usize] = true;
                    sum += new;
                }
            }
        }
        found = new_found;
    }
    sum
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example("example.txt", 4268)]
    #[case::puzzle("input.txt", 23972)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: u32) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
