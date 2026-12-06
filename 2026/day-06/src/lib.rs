use std::collections::{HashMap, HashSet};

use color_eyre::eyre::{OptionExt, ensure};
use glam::IVec2;
use itertools::Itertools;
use tap::prelude::*;

pub mod part1;
pub mod part2;

#[derive(Debug)]
pub struct Puzzle {
    nodes: HashMap<u16, HashSet<u16>>,
}

pub struct PuzzleSummary {
    center: u16,
    target: IVec2,
    references: [IVec2; 3],
}

impl PuzzleSummary {
    fn new(Puzzle { nodes }: Puzzle, target_id: u16) -> color_eyre::Result<Self> {
        let side = nodes.len().isqrt();
        let center_point = IVec2 {
            x: i32::try_from(side / 2)?,
            y: i32::try_from(side / 2)?,
        };
        let (mut coordinates, mut row, mut buff) = (
            nodes.len().pipe(HashMap::with_capacity),
            Vec::with_capacity(side),
            Vec::with_capacity(side),
        );
        let (mut center, mut target, mut references, mut found) =
            (None::<u16>, None::<IVec2>, [None::<IVec2>; 3], 0);
        let mut visit_node = |n: u16, p: IVec2| {
            if (1..=3).contains(&n) {
                ensure!(
                    references[(n - 1) as usize].replace(p).is_none(),
                    "Tried to set reference {n} twice"
                );
                found += 1;
            }
            if n == target_id {
                ensure!(target.replace(p).is_none(), "Tried to set target twice");
                found += 1;
            }
            if p == center_point {
                ensure!(center.replace(n).is_none(), "Tried to set target twice");
                found += 1;
            }
            Ok(found == 5)
        };
        let origin_node = nodes
            .iter()
            .filter_map(|(&node, edges)| (edges.len() == 2).then_some(node))
            .min()
            .ok_or_eyre("Missing corner")?;
        visit_node(origin_node, IVec2::ZERO)?;

        coordinates.insert(origin_node, IVec2::ZERO);
        row.push(origin_node);
        coordinates.insert(origin_node, IVec2::ZERO);
        row.push(origin_node);
        {
            let (mut coord, mut node) = (
                IVec2::X,
                nodes[&origin_node]
                    .iter()
                    .copied()
                    .min()
                    .ok_or_eyre("Corner had no edges")?,
            );
            loop {
                coordinates.insert(node, coord);
                visit_node(node, coord).and_then(|finished| {
                    ensure!(!finished, "Finished on initial row");
                    Ok(())
                })?;
                row.push(node);
                if nodes[&node].len() == 2 {
                    break;
                }
                coord += IVec2::X;
                node = *nodes[&node]
                    .iter()
                    .filter(|&node| !coordinates.contains_key(node))
                    .min_by_key(|&node| nodes[node].len())
                    .expect("To find a next node");
            }
        }
        // fill the remaining rows
        while !row.is_empty() {
            buff.clear();
            row.iter()
                .flat_map(|node| {
                    nodes[node]
                        .iter()
                        .filter(|&n| !coordinates.contains_key(n))
                        .map(|&n| (n, coordinates[node] + IVec2::Y))
                })
                .pipe(|it| buff.extend(it));
            row.clear();
            row.extend(buff.iter().map(|(n, _)| *n));
            coordinates.extend(buff.iter().copied());
            if buff
                .iter()
                .map(|&(n, p)| visit_node(n, p))
                .process_results(|mut it| it.any(std::convert::identity))?
            {
                break;
            }
        }
        Self {
            center: center.take().ok_or_eyre("Missing center")?,
            target: target.take().ok_or_eyre("Missing target")?,
            references: [
                references[0].ok_or_eyre("Missing node 1")?,
                references[1].ok_or_eyre("Missing reference 2")?,
                references[2].ok_or_eyre("Missing reference 3")?,
            ],
        }
        .pipe(Ok)
    }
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
