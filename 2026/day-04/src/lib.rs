use itertools::Itertools as _;
use tap::prelude::*;

pub mod part1;
pub mod part2;

#[derive(Debug)]
pub struct Puzzle {
    lines: Box<[&'static str]>,
}

fn shortest_program(barcode: &[u8]) -> usize {
    (1..barcode.len())
        .find(|&len| {
            (0..len).all(|idx| {
                let mut iter = barcode[idx..].iter().step_by(len).filter(|&&c| c != b'?');
                iter.next().is_none_or(|&first| iter.all(|&c| c == first))
            })
        })
        .unwrap_or(barcode.len())
}

impl std::str::FromStr for Puzzle {
    type Err = color_eyre::Report;

    fn from_str(s: &str) -> color_eyre::Result<Self> {
        color_eyre::eyre::ensure!(s.is_ascii(), "Non-ascii input");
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
    #[case(b"rgbrgbrgbr", 3)]
    #[case(b"?rv", 2)]
    #[case(b"o??v???y", 5)]
    #[case(b"??bg?v??", 4)]
    #[case(b"??b?????", 1)]
    #[case(
        b"rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
        16
    )]
    #[case::illegible1(b"?", 1)]
    #[case::illegible2(b"??", 1)]
    #[case::illegible3(b"???", 1)]
    #[case::illegible4(b"????", 1)]
    #[case::illegible5(b"?????", 1)]
    #[case::illegible6(b"??????", 1)]
    #[case::illegible7(b"???????", 1)]
    #[case::illegible8(b"????????", 1)]
    fn finds_example(#[case] line: &[u8], #[case] expected: usize) {
        assert_eq!(shortest_program(line), expected);
    }
}
