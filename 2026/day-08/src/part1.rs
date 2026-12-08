use tap::prelude::*;

use crate::Puzzle;

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(Puzzle { seed, start, len }: Puzzle) -> String {
    let (mut range, mut password, mut buff) = (
        0usize..1,
        seed.into_bytes(),
        Vec::with_capacity(start + len),
    );
    while password.len() < start + len + 1 {
        buff.clear();
        buff.extend(password[range.clone()].iter().rev().copied());
        password.extend_from_slice(&buff[..]);
        range.start += 1;
        range.end += 2;
    }
    password[(start - 1)..(start + len - 1)]
        .pipe_ref(str::from_utf8)
        .expect("puzzle is known to be ascii")
        .into()
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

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
