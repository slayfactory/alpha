//! TK-1125 month C, the event and burst inputs in Rust (rule В-339): port of `tools/p42/tk1125/setups.py` (`bars` → candidates, `tape` → events) and of `tools/p42/tk1125/coin_fit.py bursts` (burst rows), numbers equal to the
//! Python's bit for bit (the numpy / pandas operations they use are in [`np`]). Owner: «а че ноябрь есть декабря нет». The only change against the Python is that the day bound of 13.11.2026 is a parameter (`--last`).
//!
//! `alpha-wickfit events --stage bars|tape|bursts|all --out DIR [--first 2025-12-12] [--last 2026-11-13] [--m42 DIR] [--root TICK_STORE] [--threads N]
//!                       [--cand FILE] [--events FILE] [--syms FILE]`
//! Files (TSV, shortest round-trip floats; the glue `tools/p42/tk1125/events_glue.py` converts them to / from the npz layout of the Python and compares):
//!   `syms.txt`        the coins with minute bars in the window (the coin index of candidates and events), one symbol a line
//!   `candidates.tsv`  the loosest-cell candidates with their rank (stage bars)
//!   `events.tsv`      the primary events with the tape columns, `events-meta.txt` = `unreadable <n>` (stage tape)
//!   `attrs.tsv`       one row a burst, `attrs-syms.txt` its coin index (stage bursts)

pub mod bars;
pub mod bursts;
pub mod io;
pub mod np;
pub mod tape;
#[cfg(test)]
mod tests;

use anyhow::{bail, Context, Result};
use std::path::PathBuf;
use std::time::Instant;

/// Minutes of a day.
pub const DM: usize = 1440;
/// Minutes of a day, signed.
pub const DM_I64: i64 = 1440;
/// Milliseconds of a day.
pub const DAY_MS: i64 = 86_400_000;

/// The window of the run: epoch days, both inclusive (`setups.DAY0` / `DAY1`); the day after `day1` is never read.
#[derive(Clone, Copy, Debug)]
pub struct Window {
    pub day0: i64,
    pub day1: i64,
}

impl Window {
    pub fn parse(first: &str, last: &str) -> Result<Window> {
        let day0 = crate::breakout::feat::pdcompat::parse_date(first)?;
        let day1 = crate::breakout::feat::pdcompat::parse_date(last)?;
        if day1 < day0 {
            bail!("--last {last} is before --first {first}");
        }
        Ok(Window { day0, day1 })
    }

    /// Days of the window.
    pub fn days(&self) -> usize {
        usize::try_from(self.day1 - self.day0 + 1).unwrap_or(0)
    }

    /// `setups.NMIN`: minutes of the window.
    pub fn nmin(&self) -> usize {
        self.days() * DM
    }

    /// Minutes of the working array: one more day in front for the NATR look-back.
    pub fn npos(&self) -> usize {
        (self.days() + 1) * DM
    }
}

/// One candidate of the loosest cell (`setups.bar_events`), `i` = the minute since the epoch.
#[derive(Clone, Debug)]
pub struct Cand {
    pub coin: usize,
    pub side: i8,
    pub i: i64,
    pub depth: f64,
    pub z: f64,
    pub share: f64,
    pub wb: f64,
    pub natr: f64,
    pub q: f64,
    pub q60: f64,
    pub ret: f64,
    pub pc: f64,
    pub px: f64,
    pub lo: f64,
    pub hi: f64,
    pub op: f64,
    pub rank: f64,
}

/// The options of `alpha-wickfit events`.
pub struct Opts {
    pub stage: String,
    pub out: PathBuf,
    pub first: String,
    pub last: String,
    pub m42: PathBuf,
    pub root: PathBuf,
    pub threads: usize,
    pub cand: Option<PathBuf>,
    pub events: Option<PathBuf>,
    pub syms: Option<PathBuf>,
}

fn secs(t: Instant) -> f64 {
    t.elapsed().as_secs_f64()
}

/// Run the stage(s); returns the lines to print (counts and the wall of each stage).
pub fn run(o: &Opts) -> Result<Vec<String>> {
    let w = Window::parse(&o.first, &o.last)?;
    std::fs::create_dir_all(&o.out)?;
    let (do_bars, do_tape, do_bursts) = match o.stage.as_str() {
        "bars" => (true, false, false),
        "tape" => (false, true, false),
        "bursts" => (false, false, true),
        "all" => (true, true, true),
        s => bail!("--stage bars|tape|bursts|all, not {s}"),
    };
    let mut log = Vec::new();
    let syms_path = o.syms.clone().unwrap_or_else(|| o.out.join("syms.txt"));
    let mut syms: Vec<String> = Vec::new();
    let mut cands: Vec<Cand> = Vec::new();
    if do_bars {
        let t = Instant::now();
        let b = bars::run_bars(&o.m42, &o.root, &w, o.threads)?;
        io::write_lines(&o.out.join("syms.txt"), &b.syms)?;
        io::write_cands(&o.out.join("candidates.tsv"), &b.cands)?;
        log.push(format!(
            "bars: coins in the store {}, with minute bars in the window {}; candidates (loosest cell) {}; coin-minutes with a NATR {}; wall {:.1} s",
            b.in_store,
            b.syms.len(),
            b.cands.len(),
            b.nat_valid,
            secs(t)
        ));
        syms = b.syms;
        cands = b.cands;
    }
    let mut events: Option<(Vec<String>, Vec<Vec<f64>>)> = None;
    if do_tape {
        if !do_bars {
            syms = io::read_lines(&syms_path)?;
            let cp = o
                .cand
                .clone()
                .unwrap_or_else(|| o.out.join("candidates.tsv"));
            cands = io::read_cands(&cp)?;
        }
        let t = Instant::now();
        let r = tape::run_tape(&cands, &syms, &o.root, &w, o.threads)?;
        let rows: Vec<Vec<f64>> = r.rows.iter().map(tape::Row::cells).collect();
        io::write_matrix(&o.out.join("events.tsv"), tape::COLS, &rows)?;
        io::write_lines(
            &o.out.join("events-meta.txt"),
            &[format!("unreadable {}", r.unreadable)],
        )?;
        log.push(format!(
            "tape: primary events {} on {} coin-days; events with tape {}, unreadable coin-days {}; wall {:.1} s",
            r.primary,
            r.coin_days,
            rows.len(),
            r.unreadable,
            secs(t)
        ));
        events = Some((tape::COLS.iter().map(|s| (*s).to_string()).collect(), rows));
    }
    if do_bursts {
        let (head, rows) = match events {
            Some(e) => e,
            None => {
                let ep = o.events.clone().unwrap_or_else(|| o.out.join("events.tsv"));
                syms = io::read_lines(&syms_path)?;
                io::read_matrix(&ep).with_context(|| ep.display().to_string())?
            }
        };
        let t = Instant::now();
        let r = bursts::run_bursts(&head, &rows, &syms, &o.root, &w, o.threads)?;
        let cells: Vec<Vec<f64>> = r.rows.iter().map(bursts::Attr::cells).collect();
        io::write_matrix(&o.out.join("attrs.tsv"), bursts::ACOLS, &cells)?;
        io::write_lines(&o.out.join("attrs-syms.txt"), &r.syms)?;
        let sum = |f: fn(&bursts::Attr) -> f64| {
            r.rows.iter().map(f).filter(|x| x.is_finite()).sum::<f64>()
        };
        log.push(format!(
            "bursts: {}, tape ok {}, reconciled {}, with a class {}; wall {:.1} s",
            r.rows.len(),
            sum(|a| a.tape_ok),
            sum(|a| a.recon),
            r.rows.iter().filter(|a| a.cls.is_finite()).count(),
            secs(t)
        ));
    }
    Ok(log)
}
