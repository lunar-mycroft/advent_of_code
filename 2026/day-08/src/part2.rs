use itertools::Itertools;
use tap::prelude::*;

use crate::Puzzle;

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(Puzzle { seed, start, len }: Puzzle) -> String {
    let start =
        u64::try_from(start - 1).expect("Not to be on a 128 bit system") + 100_000_000_000_000;
    (start..start + u64::try_from(len).expect("Not to be on a 128 bit system"))
        .map(|idx| convert_index(idx, seed.len()))
        .map(|idx| seed.as_bytes()[idx])
        .collect_vec()
        .pipe(String::from_utf8)
        .expect("seed to be ASCII")
}

fn convert_index(idx: u64, len: usize) -> usize {
    let len64 = u64::try_from(len).expect("Not to be on a 128 bit system");
    if idx < len64 {
        return idx.try_into().expect("Known to be in range");
    }
    let step = (1u64..1_000_000_000)
        .find(|&n| n * (n + 1) / 2 > (idx - len64))
        .expect("To find the step number");
    let start = step - 1;
    let total_len = len64 + step * (step + 1) / 2;
    convert_index(total_len - idx - 1 + start, len)
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example("example.txt", "edebcaac")]
    #[case::puzzle("input.txt", "csjhwqgrccjgrcsh")]
    fn finds_solution(#[case] input_path: &str, #[case] expected: &str) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }

    #[rstest]
    #[case(0, 0)]
    #[case(1, 1)]
    #[case(4, 4)]
    #[case(5, 0)]
    #[case(6, 2)]
    #[case(7, 1)]
    #[case(8, 4)]
    #[case(9, 3)]
    #[case(10, 2)]
    #[case(59, 3)]
    #[case(60, 2)]
    #[case(61, 4)]
    #[case(62, 0)]
    #[case(63, 2)]
    #[case(64, 1)]
    #[case(65, 4)]
    #[case(66, 3)]
    fn converts_index_example(#[case] idx: u64, #[case] expected: usize) {
        assert_eq!(convert_index(idx, 5), expected);
    }
}
