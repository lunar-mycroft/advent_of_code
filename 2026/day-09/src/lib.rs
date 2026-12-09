use glam::IVec2;
use tap::Pipe;

pub mod part1;
pub mod part2;

#[derive(Debug)]
pub struct Puzzle {
    tiles: common::grid::Grid<Tile>,
}

impl Puzzle {
    fn get_or_obstruction(&self, pos: glam::IVec2) -> Tile {
        self.tiles.get(pos).copied().unwrap_or(Tile::Wall)
    }

    fn print_cost(&self) -> u64 {
        self.tiles
            .positions()
            .map(|pos| {
                (
                    pos,
                    match self.tiles[pos] {
                        Tile::Wall | Tile::Damaged => 0,
                        Tile::UpDown => 2,
                        Tile::RightLeft => 3,
                        Tile::RightDown => 5,
                        Tile::DownLeft => 7,
                        Tile::UpRight => 11,
                        Tile::UpLeft => 13,
                    },
                )
            })
            .map(|(pos, base)| {
                base * u64::try_from(pos.y + 1000 * pos.x + 1)
                    .expect("position to be in the correct quad")
            })
            .sum()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Wall,
    Damaged,
    UpDown,
    RightLeft,
    RightDown,
    DownLeft,
    UpRight,
    UpLeft,
}

impl std::fmt::Debug for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Wall => write!(f, "#"),
            Self::Damaged => write!(f, "."),
            Self::UpDown => write!(f, "|"),
            Self::RightLeft => write!(f, "-"),
            Self::RightDown => write!(f, "F"),
            Self::DownLeft => write!(f, "7"),
            Self::UpRight => write!(f, "L"),
            Self::UpLeft => write!(f, "J"),
        }
    }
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
            b'#' => Some(Self::Wall),
            b'.' => Some(Self::Damaged),
            b'|' => Some(Self::UpDown),
            b'-' => Some(Self::RightLeft),
            b'F' => Some(Self::RightDown),
            b'7' => Some(Self::DownLeft),
            b'L' => Some(Self::UpRight),
            b'J' => Some(Self::UpLeft),
            _ => None,
        }
    }

    fn connects_to_pos(self) -> Option<(IVec2, IVec2)> {
        match self {
            Self::Wall | Self::Damaged => None,
            Self::UpDown => (IVec2::Y, -IVec2::Y).pipe(Some),
            Self::RightLeft => (IVec2::X, -IVec2::X).pipe(Some),
            Self::RightDown => (IVec2::Y, IVec2::X).pipe(Some),
            Self::DownLeft => (IVec2::Y, -IVec2::X).pipe(Some),
            Self::UpRight => (-IVec2::Y, IVec2::X).pipe(Some),
            Self::UpLeft => (-IVec2::Y, -IVec2::X).pipe(Some),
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
