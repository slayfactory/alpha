//! TK-1125, the new days of December 2026 (cards В-399, В-400): the periods that end with them read off the lots `alpha-look
//! assembly --size` writes (every order of the four grids, and the send of each), dealt once from 1 October with the page's own
//! counter: a fixed 500 $ at 1x, the engine's fill cap alone, with and without the launch brake. Nothing is chosen here.
//!
//! usage: dec28 book <first> <last> <name> <size dir> <share of the take> <fills dir | -> <out dir>
//!        dec28 year <first> <last> <name> <size dir from February> <share of the take> <out dir>
//!        dec28 sticks <first> <last> <blows.tsv> <days.tsv> <daily.tsv> <blow-orders.tsv> <cell> <out dir>
//!        (`first`, `last` = the new days, as days since 1970)

mod book;
mod sticks;

use std::process::ExitCode;

/// 4 hours: the page's days and hours are GMT+4.
pub const GMT4: i64 = 4 * 3_600_000;
pub const DAY_MS: i64 = 86_400_000;

/// Days since 1970 of the days the periods start and end at.
pub const FEB1: i64 = 20_485;
pub const OCT1: i64 = 20_727;
pub const NOV1: i64 = 20_758;
pub const DEC1: i64 = 20_788;
pub const DEC19: i64 = 20_806;

/// The new days of a reading, both in December 2026.
#[derive(Clone, Copy)]
pub struct New {
    pub first: i64,
    pub last: i64,
}

impl New {
    fn parse(first: &str, last: &str) -> Result<Self, String> {
        let day = |s: &str| s.parse::<i64>().map_err(|_| format!("not a day: {s}"));
        let new = Self {
            first: day(first)?,
            last: day(last)?,
        };
        if DEC19 <= new.first && new.first <= new.last && new.last < DEC1 + 31 {
            Ok(new)
        } else {
            Err(format!("new days {first} .. {last}: not 19 - 31.12.2026"))
        }
    }
}

/// `28.12` of one day of December 2026, `19-28.12` of several.
pub fn label(from: i64, last: i64) -> String {
    let day = |d: i64| d - DEC1 + 1;
    if from == last {
        format!("{}.12", day(last))
    } else {
        format!("{}-{}.12", day(from), day(last))
    }
}

fn run(args: &[String]) -> Result<(), String> {
    match args {
        [stage, first, last, name, dir, half, fills, out] if stage == "book" => {
            let half = half
                .parse::<f64>()
                .map_err(|_| format!("not a share: {half}"))?;
            book::run(New::parse(first, last)?, name, dir, half, fills, out)
        }
        [stage, first, last, name, dir, half, out] if stage == "year" => {
            let half = half
                .parse::<f64>()
                .map_err(|_| format!("not a share: {half}"))?;
            book::months(New::parse(first, last)?, name, dir, half, out)
        }
        [stage, first, last, blows, days, daily, orders, cell, out] if stage == "sticks" => {
            sticks::run(
                New::parse(first, last)?,
                blows,
                days,
                daily,
                orders,
                cell,
                out,
            )
        }
        _ => Err("usage: dec28 book|year|sticks ...".to_string()),
    }
}

pub fn read(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

pub fn write(path: &str, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|e| format!("{path}: {e}"))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
