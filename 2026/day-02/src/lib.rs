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

impl Waypoint {
    #[must_use]
    #[allow(clippy::cast_sign_loss, reason = "Known to be >= 0")]
    fn as_usize(self) -> usize {
        (self as i8) as usize
    }

    fn move_to(&mut self, other: Self) -> u16 {
        let distance = match (other as i8 - *self as i8).rem_euclid(6) {
            ..0 => unreachable!(),
            0 => 6u16,
            distance => u16::try_from(distance).expect("unknown to be positive"),
        };
        *self = other;
        distance
    }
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
