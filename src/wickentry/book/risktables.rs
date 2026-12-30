//! `book risk`: the reading of the risk run (`risk-reward-prereg.md` § 3 - § 5) from the engine's `rr-positions.tsv`, `rr-lots.tsv`, `rr-cells.tsv`
//! (one run directory a grid) and, with `--real`, the walk table of `book walk`. Tables only, no verdict. Owner: «соответствующий риску профит должен быть» · «чтобы например мы
//! тратили при этом стопе 1 или 2% а зарабатывали в два раза больше» · «лонги надо отделить от шортов» · «в анализе используй мпп и мпу тоже».
//!
//! Unit: $ on one 500 $ deposit, the sum of the grids / their number; counts too. A trade is a position; one still open at the end of its tape is
//! counted apart. R of a position = its $ / (its size x (stop + both fees)). Months are GMT+4 of the close (the engine's), 3-day blocks are of the
//! open (the reader's). The bar of § 5 stands as columns.

use anyhow::Context;
use chrono::Datelike;

use std::fmt::Write as _;
use std::path::PathBuf;

/// the touch columns of `rr-positions.tsv` and their names here
const TOUCHES: [(&str, &str); 7] = [
    ("t_m1_ms", "m1"),
    ("t_m05_ms", "m05"),
    ("t_back0_ms", "back0"),
    ("t_p05_ms", "p05"),
    ("t_p1_ms", "p1"),
    ("t_p2_ms", "p2"),
    ("t_p3_ms", "p3"),
];

pub struct Args {
    pub runs: Vec<PathBuf>,
    pub real: Vec<PathBuf>,
    /// `cells-rr.names`: names, and what a neighbour is
    pub names: Option<PathBuf>,
    pub out: PathBuf,
    /// `s,b`: ids or names
    pub pairs: Vec<String>,
    pub need: Vec<String>,
    /// 0 = no bands
    pub draws: usize,
    pub seed: u64,
    pub threads: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    Target,
    Stop,
    /// the break with the position in plus (`b`) / after the touch
    MacdAfter,
    Tape,
    Other,
}

#[derive(Clone, Debug)]
struct Pos {
    cell: u32,
    phase: String,
    job: String,
    coin: String,
    pos: String,
    sd: i8,
    t_open: i64,
    t_close: i64,
    /// GMT+4 month of the close, `yyyymm`
    month: u32,
    /// the stop, a fraction of the price
    r: f64,
    end: End,
    size: f64,
    /// $ at the model price and through the book
    model: f64,
    real: f64,
    /// the share of the planned size the 500 $ account gave (0 = refused)
    share: f64,
    mfe_r: f64,
    mae_r: f64,
    touch: [bool; TOUCHES.len()],
    exits: u32,
    unknown: u32,
}

/// `f` over `items` on `threads` threads, results in the order of the items.
pub(super) fn par_map<T: Sync, R: Send>(
    items: &[T],
    threads: usize,
    f: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    let chunk = items.len().div_ceil(threads.max(1)).max(1);
    let f = &f;
    std::thread::scope(|s| {
        let parts: Vec<_> = items
            .chunks(chunk)
            .map(|c| s.spawn(move || c.iter().map(f).collect::<Vec<R>>()))
            .collect();
        parts
            .into_iter()
            .flat_map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    })
}

/// (exits, of them without a real price) of the positions.
fn exits<'a>(ps: impl Iterator<Item = &'a Pos>) -> (u64, u64) {
    ps.fold((0, 0), |a, p| {
        (a.0 + u64::from(p.exits), a.1 + u64::from(p.unknown))
    })
}

#[cfg(test)]
#[path = "risktables_tests.rs"]
mod tests;
