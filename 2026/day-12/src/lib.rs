use color_eyre::eyre::OptionExt;
use itertools::Itertools;
use tap::prelude::*;

use common::grid::Grid;

pub mod part1;

#[derive(Debug)]
pub struct Puzzle {
    rooms: Vec<(char, Room)>,
}

#[derive(Debug)]
pub struct Room {
    mundane: Grid<bool>,
    recursive: Grid<char>,
}

impl std::str::FromStr for Puzzle {
    type Err = color_eyre::Report;

    fn from_str(s: &str) -> color_eyre::Result<Self> {
        s.trim()
            .split("\n\n\n")
            .map(|r| {
                let (h, rec, mun) = r
                    .trim()
                    .split("\n\n")
                    .collect_tuple()
                    .ok_or_eyre("Incorrect number of elements")?;

                (
                    h.trim()
                        .strip_suffix(r#"":"#)
                        .and_then(|h| h.chars().next_back())
                        .ok_or_eyre("Invalid room header")?,
                    Room {
                        mundane: mun.parse::<Grid<u8>>()?.map(|b| (b & 1) == 0),
                        recursive: rec.parse()?,
                    },
                )
                    .pipe(color_eyre::eyre::Ok)
            })
            .try_collect()
            .map(|rooms| Self { rooms })
    }
}

pub fn init_tracing() -> color_eyre::Result<()> {
    use tracing_subscriber::{EnvFilter, layer::SubscriberExt};

    let log_filter: EnvFilter = std::env::var(EnvFilter::DEFAULT_ENV)
        .map(String::leak)
        .map(|s| s as &str)
        .or_else(|err| match err {
            std::env::VarError::NotPresent => Ok("day_12=debug"),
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
