use std::collections::HashMap;

use color_eyre::eyre::{OptionExt, ensure};
use itertools::Itertools;
use tap::prelude::*;

use common::grid::Grid;

pub mod part1;

#[derive(Debug)]
pub struct Puzzle {
    rooms: Vec<Room>,
    // rooms: Vec<(char, Room)>,
}

#[derive(Debug)]
pub struct Room {
    mundane: Grid<bool>,
    recursive: Grid<usize>,
}

impl std::str::FromStr for Puzzle {
    type Err = color_eyre::Report;

    fn from_str(s: &str) -> color_eyre::Result<Self> {
        let mut rooms: HashMap<_, _> = s
            .trim()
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
                    (
                        mun.parse::<Grid<u8>>()?.map(|b| (b & 1) == 0),
                        rec.parse::<Grid<char>>()?,
                    ),
                )
                    .pipe(color_eyre::eyre::Ok)
            })
            .try_collect()?;
        let (indicies, ord) = {
            let mut zero = None;
            let mut indicies: HashMap<_, _> = rooms
                .keys()
                .copied()
                .enumerate()
                .map(|(idx, c)| {
                    if idx == 0 {
                        zero = Some(c);
                    }
                    (c, idx)
                })
                .collect();
            let prev_t = indicies.remove(&'T').ok_or_eyre("Missing room 'T'")?;
            indicies.insert('T', 0);
            indicies.insert(zero.ok_or_eyre("Missing")?, prev_t);
            let mut ord = indicies.iter().map(|(&c, &i)| (c, i)).collect_vec();
            ord.sort_unstable_by_key(|(_, idx)| *idx);
            ensure!(ord.iter().tuple_windows().all(|(l, r)| l != r));
            (indicies, ord)
        };
        Self {
            rooms: ord
                .iter()
                .filter_map(|(c, _)| rooms.remove(c))
                .map(|(mundane, rec)| Room {
                    mundane,
                    recursive: rec.map(|c| indicies[&c]),
                })
                .collect_vec(),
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
