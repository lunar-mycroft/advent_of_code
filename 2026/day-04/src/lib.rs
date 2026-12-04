use itertools::Itertools;
use tap::prelude::*;

pub mod part1;
pub mod part2;

#[derive(Debug)]
pub struct Puzzle {
    lines: Box<[&'static str]>,
}

pub fn shortest_program(barcode: &str, buff: &mut Vec<char>) -> usize {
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

impl std::str::FromStr for Puzzle {
    type Err = color_eyre::Report;

    fn from_str(s: &str) -> color_eyre::Result<Self> {
        Self {
            lines: s
                .to_string()
                .leak()
                .lines()
                .map(str::trim)
                .collect_vec()
                .into_boxed_slice(),
        }
        .pipe(Ok)
    }
}

pub fn init_tracing() -> color_eyre::Result<()> {
    use tracing_subscriber::{EnvFilter, layer::SubscriberExt};

    let log_filter: EnvFilter = std::env::var(EnvFilter::DEFAULT_ENV)
        .map(String::leak)
        .map(|s| s as &str)
        .or_else(|err| match err {
            std::env::VarError::NotPresent => Ok("day_04=debug"),
            err @ std::env::VarError::NotUnicode(_) => Err(err),
        })?
        .parse()?;
    let subscriber = tracing_subscriber::FmtSubscriber::builder()
        .with_env_filter(log_filter)
        .with_line_number(true)
        .finish()
        .with(tracing_error::ErrorLayer::default());
    tracing::subscriber::set_global_default(subscriber)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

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
        assert_eq!(shortest_program(line, &mut Vec::with_capacity(8)), expected);
    }
}
