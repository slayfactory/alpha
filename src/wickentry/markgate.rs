//! TK-1125 H-571 (key `ma`): what stands at a send of the entry on a blow. Owner: «как взять палку ближе к ее концу, иссяканию ее
//! инерции». The page `kb/task/TK-1125/mark-in-live.md`.
//!
//! * A row is a printed row of the exchange's mark price; its move is from the stored row before, as
//!   `looks/src/markevent/fade/rec.rs::steps` reads it (no move after a reset).
//! * A row is known `KNOWN_MS` after its stamp; a big row (`BIG` % and more in the blow's way) stands for `STAND_MS` from its stamp.
//! * `ma=a` drops the order then, `ma=b` holds it for the first calm row (under `CALM` % that way) later than the last big one,
//!   `ma=c` is the control: `ma=a` on the futures' own rows (the last print of each whole second against the one a second before).

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// A row is known this long after its stamp.
pub const KNOWN_MS: i64 = 250;
/// A big row stands this long after its stamp.
pub const STAND_MS: i64 = 60_000;
/// A big row moves at least this in the blow's way, %.
pub const BIG: f64 = 1.0;
/// A calm row moves under this in the blow's way, %.
pub const CALM: f64 = 0.3;
const CAP: f64 = 3.0;
const GAP_MS: i64 = 1_500;
const OFF: f64 = 0.15;

/// The key `ma`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Gate {
    #[default]
    Off,
    /// `ma=a`: the order is not sent
    Skip,
    /// `ma=b`: the order waits for a calm row
    Wait,
    /// `ma=c`: `Skip` on the futures' own rows
    Tape,
}

impl Gate {
    #[must_use]
    pub fn needs_rows(self) -> bool {
        matches!(self, Gate::Skip | Gate::Wait)
    }
}

/// One stored row: its stamp, and its move from the row before, % (NaN = a reset: neither big nor calm).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub t: i64,
    pub moved: f64,
}

/// What the robot does with the send it would make.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Send,
    Drop,
    /// not before this time (`i64::MAX` = no calm row on record)
    Until(i64),
}

/// The rows of stored `(t, mark, index)` records (prices in 1e-8), sorted by `t`, one a stamp.
#[must_use]
pub fn rows_of(mut stored: Vec<(i64, i64, i64)>) -> Vec<Row> {
    stored.sort_by_key(|x| x.0);
    stored.dedup_by_key(|x| x.0);
    let mut out = Vec::with_capacity(stored.len());
    let mut before: Option<(i64, f64)> = None;
    for (t, mark, index) in stored {
        #[allow(clippy::cast_precision_loss)]
        let (mark, index) = (mark as f64, index as f64);
        let moved = before.map_or(f64::NAN, |(t0, m0)| {
            let moved = (mark / m0 - 1.0) * 100.0;
            let capped = (moved.abs() - CAP).abs() < 0.005;
            let reset = t - t0 > GAP_MS || ((mark / index - 1.0).abs() > OFF && !capped);
            if reset {
                f64::NAN
            } else {
                moved
            }
        });
        out.push(Row { t, moved });
        before = Some((t, mark));
    }
    out
}

/// The coin's stored `(t, mark, index)` records of every directory (`<dir>/<coin>.mk`, 24 bytes a record), sorted, one a stamp; no
/// file = none.
pub fn stored(dirs: &[PathBuf], coin: &str) -> Result<Vec<(i64, i64, i64)>> {
    let mut out = Vec::new();
    for dir in dirs {
        let path: PathBuf = Path::new(dir).join(format!("{coin}.mk"));
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e).with_context(|| path.display().to_string()),
        };
        for r in bytes.chunks_exact(24) {
            let at = |a: usize| {
                r.get(a..a + 8)
                    .and_then(|x| <[u8; 8]>::try_from(x).ok())
                    .map(i64::from_le_bytes)
            };
            if let (Some(t), Some(mark), Some(index)) = (at(0), at(8), at(16)) {
                out.push((t, mark, index));
            }
        }
    }
    out.sort_by_key(|x| x.0);
    out.dedup_by_key(|x| x.0);
    Ok(out)
}

/// The coin's rows of every directory.
pub fn load(dirs: &[PathBuf], coin: &str) -> Result<Vec<Row>> {
    Ok(rows_of(stored(dirs, coin)?))
}

/// The place of the last big row that is known at `at` and still stands, for a blow of side `sd` (+1 = we buy a fall).
#[must_use]
pub fn standing(rows: &[Row], at: i64, sd: f64) -> Option<usize> {
    let known = rows.partition_point(|r| r.t <= at.saturating_sub(KNOWN_MS));
    rows.get(..known)?
        .iter()
        .enumerate()
        .rev()
        .take_while(|(_, r)| at.saturating_sub(r.t) <= STAND_MS)
        .find(|(_, r)| -sd * r.moved >= BIG)
        .map(|(i, _)| i)
}

/// The time the first calm row after place `i` is known; `i64::MAX` = none.
#[must_use]
pub fn calm_known(rows: &[Row], i: usize, sd: f64) -> i64 {
    rows.iter()
        .skip(i.saturating_add(1))
        .find(|r| -sd * r.moved < CALM)
        .map_or(i64::MAX, |r| r.t.saturating_add(KNOWN_MS))
}

/// `ma=c`: did the last print of a whole second move `BIG` % and more in the blow's way from the last print a second before, within
/// the same stamps a mark row would stand by.
#[must_use]
pub fn tape_standing(t: &[i64], p: &[f64], at: i64, sd: f64) -> bool {
    let last = |s: i64| {
        t.partition_point(|&x| x <= s)
            .checked_sub(1)
            .and_then(|k| p.get(k))
            .copied()
    };
    let mut s = at.saturating_sub(KNOWN_MS).div_euclid(1_000) * 1_000;
    while at.saturating_sub(s) <= STAND_MS {
        match (last(s), last(s - 1_000)) {
            (Some(now), Some(was)) => {
                if -sd * (now / was - 1.0) * 100.0 >= BIG {
                    return true;
                }
            }
            _ => return false,
        }
        s -= 1_000;
    }
    false
}

/// The verdict on a send at `at` of the blow of side `sd`; `t`, `p` = the tape of the window.
#[must_use]
pub fn verdict(gate: Gate, rows: &[Row], t: &[i64], p: &[f64], at: i64, sd: f64) -> Verdict {
    match gate {
        Gate::Off => Verdict::Send,
        Gate::Skip => standing(rows, at, sd).map_or(Verdict::Send, |_| Verdict::Drop),
        Gate::Tape => {
            if tape_standing(t, p, at, sd) {
                Verdict::Drop
            } else {
                Verdict::Send
            }
        }
        Gate::Wait => match standing(rows, at, sd) {
            Some(i) => {
                let known = calm_known(rows, i, sd);
                if known <= at {
                    Verdict::Send
                } else {
                    Verdict::Until(known)
                }
            }
            None => Verdict::Send,
        },
    }
}
