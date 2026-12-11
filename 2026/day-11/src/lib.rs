use color_eyre::eyre::{bail, ensure};
use itertools::Itertools;
use tap::prelude::*;

pub mod part1;
pub mod part2;

#[derive(Debug)]
pub struct Puzzle {
    instructions: Vec<Instruction>,
}

#[derive(Debug, Clone, Copy)]
struct Instruction {
    num: i64,
    acc_sign: i64,
    pred: Predicate,
}

#[derive(Debug, Clone, Copy)]
enum Predicate {
    True,
    Gt(i64),
    Lt(i64),
}

impl std::str::FromStr for Puzzle {
    type Err = color_eyre::Report;

    fn from_str(s: &str) -> color_eyre::Result<Self> {
        let mut buff = heapless::Vec::<_, 16, u8>::new();
        s.lines()
            .map(str::trim)
            .map(|s| {
                buff.clear();
                buff.extend(s.trim().split(' '));
                ensure!(buff[..2] == ["acc", "="], "Line doesn't assign to acc");
                let pred = &buff[5..];
                match &buff[2..5] {
                    ["acc", "+", n] | [n, "+", "acc"] => Instruction {
                        num: n.parse()?,
                        acc_sign: 1,
                        pred: Predicate::new(pred)?,
                    }
                    .pipe(Ok),
                    ["-acc", "+", n] | [n, "+", "-acc"] | [n, "-", "acc"] => Instruction {
                        num: n.parse()?,
                        acc_sign: -1,
                        pred: Predicate::new(pred)?,
                    }
                    .pipe(Ok),
                    other => bail!("Invalid op {s}"),
                }
            })
            .try_collect()
            .map(|instructions| Self { instructions })
    }
}

impl Predicate {
    fn new(tokens: &[&str]) -> color_eyre::Result<Self> {
        match tokens {
            ["if", "acc", ">", n] => n.parse().map(Self::Gt).map_err(From::from),
            ["if", "acc", "<", n] => n.parse().map(Self::Lt).map_err(From::from),
            [] => Ok(Self::True),
            _ => bail!("Invalid tokens: {tokens:?}"),
        }
    }
}

pub fn init_tracing() -> color_eyre::Result<()> {
    use tracing_subscriber::{EnvFilter, layer::SubscriberExt};

    let log_filter: EnvFilter = std::env::var(EnvFilter::DEFAULT_ENV)
        .map(String::leak)
        .map(|s| s as &str)
        .or_else(|err| match err {
            std::env::VarError::NotPresent => Ok("day_11=debug"),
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
