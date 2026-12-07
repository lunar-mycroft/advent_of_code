use color_eyre::eyre::OptionExt;
use glam::IVec2;
use itertools::Itertools as _;
use tap::prelude::*;

pub mod part1;
pub mod part2;

type Node = heapless::String<6>;

#[derive(Debug)]
pub struct Puzzle {
    instructions: std::collections::HashMap<Node, Instruction>,
}

#[derive(Debug)]
enum Instruction {
    At(IVec2),
    Relative { offset: IVec2, from: Node },
    Between(Node, Node),
}

impl std::str::FromStr for Puzzle {
    type Err = color_eyre::Report;

    fn from_str(s: &str) -> color_eyre::Result<Self> {
        s.lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|line| {
                let (node, rest) = line.split_once(" is ").ok_or_eyre("Missing divider")?;
                let inst = if let Some(rest) = rest.strip_prefix("at ") {
                    let (x, y) = rest.split_once(',').ok_or_eyre("Missing ','")?;
                    IVec2 {
                        x: x.parse()?,
                        y: y.parse()?,
                    }
                    .pipe(Instruction::At)
                } else if let Some(rest) = rest.strip_prefix("between ") {
                    let (a, b) = rest
                        .split_once(" and ")
                        .ok_or_eyre("Missing and seperator")?;
                    Instruction::Between(Node::try_from(a)?, Node::try_from(b)?)
                } else {
                    let (coords, node) = rest.split_once(" from ").ok_or_eyre("Missing from")?;
                    let (x, y) = coords.split_once(',').ok_or_eyre("Missing ','")?;
                    let offset = IVec2 {
                        x: x.trim_matches('+').parse()?,
                        y: y.trim_matches('+').parse()?,
                    };
                    Instruction::Relative {
                        offset,
                        from: Node::try_from(node)?,
                    }
                };
                (Node::try_from(node)?, inst).pipe(Ok)
            })
            .try_collect()
            .map(|instructions| Self { instructions })
    }
}

pub fn init_tracing() -> color_eyre::Result<()> {
    use tracing_subscriber::{EnvFilter, layer::SubscriberExt};

    let log_filter: EnvFilter = std::env::var(EnvFilter::DEFAULT_ENV)
        .map(String::leak)
        .map(|s| s as &str)
        .or_else(|err| match err {
            std::env::VarError::NotPresent => Ok("day_07=debug"),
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
