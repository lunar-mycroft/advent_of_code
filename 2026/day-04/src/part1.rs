use crate::Puzzle;

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn process(Puzzle { lines }: Puzzle) -> usize {
    lines.into_iter().map(shortest_program).sum()
}

pub(crate) fn shortest_program(barcode: &str) -> usize {
    let mut buff = Vec::with_capacity(barcode.len());
    if barcode.chars().all(|c| c == '?') {
        return 1;
    }
    (1..barcode.len())
        .find(|&len| {
            buff.clear();
            buff.extend(barcode.chars().take(len));
            barcode[len..].chars().enumerate().all(|(idx, target)| {
                match (target, buff[idx % len]) {
                    ('?', _) => true,
                    (target, '?') => {
                        buff[idx % len] = target;
                        true
                    }
                    (target, actual) => target == actual,
                }
            })
        })
        .unwrap_or(barcode.len())
}

#[cfg(test)]
mod tests {
    use color_eyre::Result;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example("example.txt", 16)]
    #[case::puzzle("input.txt", 8132)]
    fn finds_solution(#[case] input_path: &str, #[case] expected: usize) -> Result<()> {
        let input: Puzzle = common::read_input!(input_path).parse()?;
        let output = process(input);
        assert_eq!(output, expected);
        Ok(())
    }

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case::illegible1("?", 1)]
    #[case::illegible2("??", 1)]
    #[case::illegible3("???", 1)]
    #[case::illegible4("????", 1)]
    #[case::illegible5("?????", 1)]
    #[case::illegible6("??????", 1)]
    #[case::illegible7("???????", 1)]
    #[case::illegible8("????????", 1)]
    fn finds_example(#[case] line: &str, #[case] expected: usize) {
        assert_eq!(shortest_program(line), expected);
    }
}
