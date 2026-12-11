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
    bound: i64,
    calc: fn(i64, i64, i64) -> i64,
    pred: Predicate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
                match (&buff[2..5], pred) {
                    (["acc", "+", n] | [n, "+", "acc"], ["if", "acc", "<", bound]) => {
                        Instruction::new(
                            n.parse()?,
                            1,
                            bound.parse()?,
                            |acc, n, b| if acc < b { acc + n } else { acc },
                            Predicate::Lt,
                        )
                        .pipe(color_eyre::eyre::Ok)
                    }
                    (["acc", "+", n] | [n, "+", "acc"], ["if", "acc", ">", bound]) => {
                        Instruction::new(
                            n.parse()?,
                            1,
                            bound.parse()?,
                            |acc, n, b| if acc > b { acc + n } else { acc },
                            Predicate::Gt,
                        )
                        .pipe(Ok)
                    }
                    (["acc", "+", n] | [n, "+", "acc"], []) => {
                        Instruction::new(n.parse()?, 1, 0, |acc, n, _| acc + n, |_| Predicate::True)
                            .pipe(Ok)
                    }
                    (
                        ["-acc", "+", n] | [n, "+", "-acc"] | [n, "-", "acc"],
                        ["if", "acc", "<", bound],
                    ) => Instruction::new(
                        n.parse()?,
                        -1,
                        bound.parse()?,
                        |acc, n, b| if acc < b { n - acc } else { acc },
                        Predicate::Lt,
                    )
                    .pipe(Ok),
                    (
                        ["-acc", "+", n] | [n, "+", "-acc"] | [n, "-", "acc"],
                        ["if", "acc", ">", bound],
                    ) => Instruction::new(
                        n.parse()?,
                        -1,
                        bound.parse()?,
                        |acc, n, b| if acc > b { n - acc } else { acc },
                        Predicate::Gt,
                    )
                    .pipe(Ok),
                    (["-acc", "+", n] | [n, "+", "-acc"] | [n, "-", "acc"], []) => {
                        Instruction::new(
                            n.parse()?,
                            -1,
                            0,
                            |acc, n, _| n - acc,
                            |_| Predicate::True,
                        )
                        .pipe(Ok)
                    }
                    _ => bail!("Invalid op {s}"),
                }
            })
            .try_collect()
            .map(|instructions| Self { instructions })
    }
}

impl Instruction {
    fn new(
        num: i64,
        acc_sign: i64,
        bound: i64,
        calc: fn(i64, i64, i64) -> i64,
        pred: fn(i64) -> Predicate,
    ) -> Self {
        Self {
            num,
            acc_sign,
            bound,
            calc,
            pred: pred(bound),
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
