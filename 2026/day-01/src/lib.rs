use itertools::Itertools as _;
use tap::prelude::*;

pub mod part1;
pub mod part2;

#[derive(Debug)]
pub struct Puzzle {
    ids: Box<[u16]>,
}

impl Puzzle {
    fn by_frequency(&self) -> impl DoubleEndedIterator<Item = u16> {
        let mut counts = self
            .ids
            .iter()
            .copied()
            .collect::<common::counter::Counter<u16>>()
            .into_iter()
            .collect_vec();
        counts.sort_unstable_by_key(|&(_, n)| n);
        counts.into_iter().map(|(id, _)| id)
    }
}

impl std::str::FromStr for Puzzle {
    type Err = color_eyre::Report;

    fn from_str(s: &str) -> color_eyre::Result<Self> {
        Self {
            ids: s
                .split('\n')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::parse::<u16>)
                .collect::<Result<_, _>>()?,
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
            std::env::VarError::NotPresent => Ok("day_01=debug"),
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
