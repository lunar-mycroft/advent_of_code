use color_eyre::eyre::bail;
use itertools::Itertools as _;

pub mod part1;
pub mod part2;

#[derive(Debug)]
pub struct Puzzle {
    program: Box<[Waypoint]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl std::str::FromStr for Puzzle {
    type Err = color_eyre::Report;

    fn from_str(s: &str) -> color_eyre::Result<Self> {
        s.trim()
            .as_bytes()
            .iter()
            .map(|b| match b {
                b'r' => Ok(Waypoint::Red),
                b'o' => Ok(Waypoint::Orange),
                b'y' => Ok(Waypoint::Yellow),
                b'g' => Ok(Waypoint::Green),
                b'b' => Ok(Waypoint::Blue),
                b'v' => Ok(Waypoint::Violet),
                other => bail!("Invalid byte {other:x}"),
            })
            .try_collect()
            .map(|program| Self { program })
    }
}

impl Waypoint {
    #[must_use]
    fn from_i8(i: i8) -> Option<Self> {
        match i {
            0 => Some(Self::Red),
            1 => Some(Self::Orange),
            2 => Some(Self::Yellow),
            3 => Some(Self::Green),
            4 => Some(Self::Blue),
            5 => Some(Self::Violet),
            _ => None,
        }
    }
}

pub fn init_tracing() -> color_eyre::Result<()> {
    use tracing_subscriber::{EnvFilter, layer::SubscriberExt};

    let log_filter: EnvFilter = std::env::var(EnvFilter::DEFAULT_ENV)
        .map(String::leak)
        .map(|s| s as &str)
        .or_else(|err| match err {
            std::env::VarError::NotPresent => Ok("day_02=debug"),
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
