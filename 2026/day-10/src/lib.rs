use common::grid::Grid;
use itertools::Itertools as _;

pub mod part1;
pub mod part2;

#[derive(Debug)]
pub struct Puzzle {
    regions: Vec<Grid<Tile>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl std::str::FromStr for Puzzle {
    type Err = color_eyre::Report;

    fn from_str(s: &str) -> color_eyre::Result<Self> {
        s.split("\n\n")
            .map(str::parse::<Grid<char>>)
            .map(|res| {
                res?.try_map(|c| match c {
                    '.' => Ok(Tile::Path),
                    '#' => Ok(Tile::Crystal),
                    '@' => Ok(Tile::Robot),
                    'S' => Ok(Tile::Shelter),
                    other => color_eyre::eyre::bail!("{other:?} is not a valid character"),
                })
            })
            .try_collect()
            .map(|regions| Self { regions })
    }
}

pub fn init_tracing() -> color_eyre::Result<()> {
    use tracing_subscriber::{EnvFilter, layer::SubscriberExt};

    let log_filter: EnvFilter = std::env::var(EnvFilter::DEFAULT_ENV)
        .map(String::leak)
        .map(|s| s as &str)
        .or_else(|err| match err {
            std::env::VarError::NotPresent => Ok("day_10=debug"),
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
