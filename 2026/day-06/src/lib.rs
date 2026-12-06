use std::collections::{HashMap, HashSet};

use color_eyre::eyre::ensure;
use tap::prelude::*;

pub mod part1;
pub mod part2;

#[derive(Debug)]
pub struct Puzzle {
    nodes: HashMap<u16, HashSet<u16>>,
}

impl std::str::FromStr for Puzzle {
    type Err = color_eyre::Report;

    fn from_str(s: &str) -> color_eyre::Result<Self> {
        s.trim()
            .lines()
            .map(str::trim)
            .filter_map(|s| s.split_once('-'))
            .flat_map(|(src, snk)| snk.split(',').map(move |snk| (src, snk)))
            .map(|(src, snk)| (src.parse::<u16>()?, snk.parse::<u16>()?).pipe(color_eyre::eyre::Ok))
            .try_fold(
                HashMap::<_, HashSet<_>>::with_capacity(2048),
                |mut map, res| {
                    let (src, snk) = res?;
                    map.entry(src).or_default().insert(snk);
                    map.entry(snk).or_default().insert(src);
                    Ok(map)
                },
            )
            .and_then(|nodes| {
                let side = nodes.len().isqrt();
                ensure!(side * side == nodes.len(), "Puzzle input not a square");
                ensure!(
                    nodes.values().map(HashSet::len).sum::<usize>() == side * (side - 1) * 4,
                    "Puzzle input not a grid"
                );
                Ok(nodes)
            })
            .map(|nodes| Self { nodes })
    }
}

pub fn init_tracing() -> color_eyre::Result<()> {
    use tracing_subscriber::{EnvFilter, layer::SubscriberExt};

    let log_filter: EnvFilter = std::env::var(EnvFilter::DEFAULT_ENV)
        .map(String::leak)
        .map(|s| s as &str)
        .or_else(|err| match err {
            std::env::VarError::NotPresent => Ok("day_06=debug"),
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
