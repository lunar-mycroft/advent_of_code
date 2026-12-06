use std::collections::{HashMap, HashSet};

use color_eyre::eyre::{OptionExt, ensure};
use glam::IVec2;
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
    references: [IVec2; 2],
}

impl PuzzleSummary {
    #[allow(clippy::needless_pass_by_value)]
    pub fn new(puzzle: Puzzle, target_id: u16) -> color_eyre::Result<Self> {
        let side_len = puzzle.nodes.len().isqrt();
        let side = i32::try_from(side_len)?;
        let center_point = IVec2 {
            x: side / 2,
            y: side / 2,
        };
        let (mut seen, mut buff) = ([false; 2048], Vec::with_capacity(side_len));
        let (mut center, mut target, mut references, mut found) =
            (None::<u16>, None::<IVec2>, [None::<IVec2>; 3], 0);
        let mut visit_node = |n: u16, p: IVec2| {
            if (1..=2).contains(&n) {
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
            Ok(found == 4)
        };

        let origin_node = puzzle
            .nodes
            .iter()
            .filter_map(|(&node, edges)| (edges.len() == 2).then_some(node))
            .min()
            .ok_or_eyre("Missing corner")?;
        seen[origin_node as usize] = true;
        buff.push((origin_node, IVec2::ZERO));
        {
            let (mut coord, mut node) = (
                IVec2::X,
                puzzle.nodes[&origin_node]
                    .iter()
                    .copied()
                    .min()
                    .ok_or_eyre("Corner had no edges")?,
            );
            loop {
                buff.push((node, coord));
                seen[node as usize] = true;
                if puzzle.nodes[&node].len() == 2 {
                    break;
                }
                coord += IVec2::X;
                node = *puzzle.nodes[&node]
                    .iter()
                    .filter(|&node| !seen[*node as usize])
                    .min_by_key(|&node| puzzle.nodes[node].len())
                    .expect("To find a next node");
            }
        }
        for &(n, p) in &buff {
            visit_node(n, p)?;
        }
        for _ in 1..side {
            for (n, p) in &mut buff {
                *p += IVec2::Y;
                *n = *puzzle.nodes[n]
                    .iter()
                    .find(|&n| !seen[*n as usize])
                    .unwrap_or(n);
                seen[*n as usize] = true;
                if visit_node(*n, *p)? {
                    break;
                }
            }
        }
        // fill the remaining rows
        Self {
            center: center.take().ok_or_eyre("Missing center")?,
            target: target.take().ok_or_eyre("Missing target")?,
            references: [
                references[0].ok_or_eyre("Missing reference 1")?,
                references[1].ok_or_eyre("Missing reference 2")?,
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
