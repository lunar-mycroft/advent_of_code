use std::collections::HashSet;

use itertools::Itertools as _;
use tap::prelude::*;

pub mod part1;
pub mod part2;

#[derive(Debug)]
pub struct Puzzle {
    buttons: Box<[Instruction]>,
}

impl Puzzle {
    fn press_all_buttons(&self, states: &mut HashSet<u32>, new_buff: &mut Vec<u32>) -> bool {
        new_buff.clear();
        new_buff.reserve(states.len());
        for digits in states.iter().copied() {
            new_buff.extend(
                self.buttons
                    .iter()
                    .copied()
                    .map(|btn| btn.press(digits))
                    .filter(|&n| n < 10_000),
            );
        }
        let old_len = states.len();
        states.extend(new_buff.iter().copied());
        old_len != states.len()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Instruction {
    Append(u8),
    Mul(u8),
    Div(u8),
    Replace(u8, u8),
    Oct,
    Backspace,
}

impl Instruction {
    fn press(self, mut digits: u32) -> u32 {
        match self {
            Self::Append(a) => digits * 10 + u32::from(a),
            Self::Mul(a) => digits * u32::from(a),
            Self::Div(a) => digits / u32::from(a),
            Self::Replace(a, b) if u32::from(a) == digits => u32::from(b),
            Self::Replace(a, b) => {
                let (mut new, mut mag) = (0u32, 1u32);
                while digits > 0 {
                    let d = digits % 10;
                    new += if d == u32::from(a) { u32::from(b) } else { d } * mag;
                    digits /= 10;
                    mag *= 10;
                }
                new
            }
            Self::Oct => {
                let (mut mag, mut new) = (1u32, 0u32);
                while digits > 0 {
                    let d = digits & 7;
                    digits >>= 3;
                    new += mag * d;
                    mag *= 10;
                }
                new
            }
            Self::Backspace => digits / 10,
        }
    }
}

impl std::str::FromStr for Puzzle {
    type Err = color_eyre::Report;

    fn from_str(s: &str) -> color_eyre::Result<Self> {
        if s.trim() == "" {
            return Self {
                buttons: Box::default(),
            }
            .pipe(Ok);
        }
        s.trim()
            .trim_start_matches('[')
            .trim_end_matches(']')
            .split("] [")
            .map(|s| match s.as_bytes() {
                [a @ b'0'..=b'9'] => Instruction::Append(a - b'0').pipe(Ok),
                [b'*', a @ b'0'..=b'9'] => Instruction::Mul(a - b'0').pipe(Ok),
                [b'/', a @ b'0'..=b'9'] => Instruction::Div(a - b'0').pipe(Ok),
                [a @ b'0'..=b'9', b'-', b'>', b @ b'0'..=b'9'] => {
                    Instruction::Replace(a - b'0', b - b'0').pipe(Ok)
                }
                b"oct" => Ok(Instruction::Oct),
                b"bksp" => Ok(Instruction::Backspace),
                _ => color_eyre::eyre::bail!("[{s}] is not a valid instruction"),
            })
            .try_collect()
            .map(|instructions| Self {
                buttons: instructions,
            })
    }
}

pub fn init_tracing() -> color_eyre::Result<()> {
    use tracing_subscriber::{EnvFilter, layer::SubscriberExt};

    let log_filter: EnvFilter = std::env::var(EnvFilter::DEFAULT_ENV)
        .map(String::leak)
        .map(|s| s as &str)
        .or_else(|err| match err {
            std::env::VarError::NotPresent => Ok("day_05=debug"),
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
