use color_eyre::eyre::OptionExt;
use itertools::Itertools as _;
use tap::prelude::*;

pub mod part1;
pub mod part2;

#[derive(Debug)]
pub struct Puzzle {
    seed: Box<str>,
    start: u64,
    len: usize,
}

#[allow(clippy::needless_pass_by_value)]
pub fn process(Puzzle { seed, start, len }: Puzzle) -> String {
    let start = start - 1;
    (start..start + u64::try_from(len).expect("Not to be on a 128 bit system"))
        .map(|idx| convert_index(idx, seed.len()))
        .map(|idx| seed.as_bytes()[idx])
        .collect_vec()
        .pipe(String::from_utf8)
        .expect("seed to be ASCII")
}

fn convert_index(mut idx: u64, len: usize) -> usize {
    let len64 = u64::try_from(len).expect("Not to be on a 128 bit system");
    while idx >= len64 {
        let step = (8 * (idx - len64) + 1).isqrt().div_ceil(2);
        let total_len = len64 + step * (step + 1) / 2;
        idx = total_len - idx + step - 2;
    }
    usize::try_from(idx).expect("idx < len64 < usize::MAX")
}

impl std::str::FromStr for Puzzle {
    type Err = color_eyre::Report;

    fn from_str(s: &str) -> color_eyre::Result<Self> {
        fn parse_field<'s>((field, value): (&str, &'s str), expected: &str) -> Option<&'s str> {
            (field == expected).then_some(value)
        }

        let mut lines = s
            .trim()
            .lines()
            .map(str::trim)
            .filter_map(|s| s.split_once(": "));
        let seed = lines
            .next()
            .and_then(|pair| parse_field(pair, "Seed"))
            .ok_or_eyre("Missing seed")?;
        color_eyre::eyre::ensure!(seed.is_ascii(), "seed not ascii");
        Self {
            seed: seed.into(),
            start: lines
                .next()
                .and_then(|pair| parse_field(pair, "Password start"))
                .ok_or_eyre("Missing start")?
                .parse()?,
            len: lines
                .next()
                .and_then(|pair| parse_field(pair, "Password length"))
                .ok_or_eyre("Missing len")?
                .parse()?,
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
            std::env::VarError::NotPresent => Ok("day_08=debug"),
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
    #[rstest::rstest]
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
        assert_eq!(super::convert_index(idx, 5), expected);
    }
}
