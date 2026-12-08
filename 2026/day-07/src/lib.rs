use color_eyre::eyre::{OptionExt, bail};
use glam::IVec2;
use itertools::Itertools as _;
use tap::prelude::*;

pub mod part1;
pub mod part2;

type Node = heapless::String<6>;

#[derive(Debug)]
pub struct Puzzle {
    instructions: Vec<(Node, Instruction)>,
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
        let mut tokens = heapless::Vec::<_, 16>::new();
        s.lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|line| {
                tokens.clear();
                for tok in line.split([' ', ',']) {
                    tokens.push(tok).ok().ok_or_eyre("line too long")?;
                }
                match tokens[..] {
                    [id, "is", "at", x, y] => (
                        Node::try_from(id)?,
                        IVec2 {
                            x: x.parse()?,
                            y: y.parse()?,
                        }
                        .pipe(Instruction::At),
                    )
                        .pipe(Ok),
                    [id, "is", x, y, "from", from] => (
                        Node::try_from(id)?,
                        Instruction::Relative {
                            offset: IVec2 {
                                x: x.trim_matches('+').parse()?,
                                y: y.trim_matches('+').parse()?,
                            },
                            from: Node::try_from(from)?,
                        },
                    )
                        .pipe(Ok),
                    [id, "is", "between", a, "and", b] => (
                        Node::try_from(id)?,
                        Instruction::Between(Node::try_from(a)?, Node::try_from(b)?),
                    )
                        .pipe(Ok),
                    _ => bail!("Invalid line"),
                }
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
