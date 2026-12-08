pub use crate::process;

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use crate::{Puzzle, process};

    #[rstest]
    #[case::example("example.txt", "dceacbed")]
    #[case::puzzle("input.txt", "shjgrcqwhjqcshqc")]
    fn finds_solution(#[case] input_path: &str, #[case] expected: &str) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }
}
