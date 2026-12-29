//! TK-1125, 26 - 28 December 2026 (card В-399): the periods of `kb/task/TK-1125/week-dec28.md` read off the lots `alpha-look
//! assembly --size` writes (every order of the four grids, and the send of each), dealt once from 1 October with the page's own
//! counter: a fixed 500 $ at 1x, the engine's fill cap alone, with and without the launch brake. Nothing is chosen here.
//!
//! usage: dec28 book <name> <size dir> <share of the take> <fills dir | -> <out dir>
//!        dec28 sticks <blows.tsv> <days.tsv> <daily.tsv> <blow-orders.tsv> <cell> <out dir>

mod book;
mod sticks;

use std::process::ExitCode;

/// 4 hours: the page's days and hours are GMT+4.
pub const GMT4: i64 = 4 * 3_600_000;
pub const DAY_MS: i64 = 86_400_000;

/// Days since 1970 of the days the periods start and end at.
pub const OCT1: i64 = 20_727;
pub const NOV1: i64 = 20_758;
pub const DEC1: i64 = 20_788;
pub const DEC19: i64 = 20_806;
pub const DEC26: i64 = 20_813;
pub const DEC29: i64 = 20_816;

fn run(args: &[String]) -> Result<(), String> {
    match args {
        [stage, name, dir, half, fills, out] if stage == "book" => {
            let half = half
                .parse::<f64>()
                .map_err(|_| format!("not a share: {half}"))?;
            book::run(name, dir, half, fills, out)
        }
        [stage, blows, days, daily, orders, cell, out] if stage == "sticks" => {
            sticks::run(blows, days, daily, orders, cell, out)
        }
        _ => Err("usage: dec28 book|sticks ...".to_string()),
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
