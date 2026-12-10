use glam::IVec2;
use itertools::Itertools as _;
use tap::prelude::*;

use common::grid::Grid;

pub mod part1;
pub mod part2;

#[derive(Debug)]
pub struct Puzzle {
    regions: Vec<Grid<Tile>>,
}

pub fn region_distances(region: &Grid<Tile>) -> Grid<u64> {
    let mut distances = Grid::from_value(u64::MAX, region.size());
    let mut queue = region.len().pipe(std::collections::VecDeque::with_capacity);
    queue.extend(
        distances
            .positions()
            .filter(|&pos| region[pos] == Tile::Shelter)
            .map(|pos| (pos, 0)),
    );
    while let Some((pos, dist)) = queue.pop_front() {
        let current = distances[pos];
        if current < dist {
            continue;
        }
        distances[pos] = dist;
        [IVec2::X, IVec2::Y, -IVec2::X, -IVec2::Y]
            .into_iter()
            .map(|dir| dir + pos)
            .filter_map(|next| match region.get(next).copied()? {
                Tile::Crystal => None,
                Tile::Robot | Tile::Shelter | Tile::Path => (next, dist + 1).pipe(Some),
            })
            .pipe(|iter| queue.extend(iter));
    }
    distances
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
