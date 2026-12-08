use color_eyre::eyre::OptionExt;
use tap::prelude::*;

pub mod part1;
pub mod part2;

#[derive(Debug)]
pub struct Puzzle {
    seed: String,
    start: usize,
    len: usize,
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
        Self {
            seed: lines
                .next()
                .and_then(|pair| parse_field(pair, "Seed"))
                .ok_or_eyre("Missing seed")?
                .into(),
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
