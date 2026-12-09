use tap::Pipe;

pub mod part1;
pub mod part2;

#[derive(Debug)]
pub struct Puzzle {
    tiles: common::grid::Grid<Tile>,
}

impl Puzzle {
    fn get_or_obstruction(&self, pos: glam::IVec2) -> Tile {
        self.tiles.get(pos).copied().unwrap_or(Tile::Obstruction)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    TopLeft,
    TopRight,
    BotLeft,
    BotRight,
}

impl std::str::FromStr for Puzzle {
    type Err = color_eyre::Report;

    fn from_str(s: &str) -> color_eyre::Result<Self> {
        if let Some(&invalid) = s.as_bytes().iter().find(|b| !b"#.|-F7LJ\n\r".contains(b)) {
            color_eyre::eyre::bail!(
                "Character {:?} is invalid",
                u32::from(invalid).pipe(char::from_u32)
            );
        }
        s.parse::<common::grid::Grid<u8>>()?
            .map(|b| Tile::from_byte(b).expect("Known valid"))
            .pipe(|tiles| Self { tiles })
            .pipe(Ok)
    }
}

impl Tile {
    const fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            b'#' => Some(Self::Obstruction),
            b'.' => Some(Self::Damaged),
            b'|' => Some(Self::Vertical),
            b'-' => Some(Self::Horizontal),
            b'F' => Some(Self::TopLeft),
            b'7' => Some(Self::TopRight),
            b'L' => Some(Self::BotLeft),
            b'J' => Some(Self::BotRight),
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
            std::env::VarError::NotPresent => Ok("day_09=debug"),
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
