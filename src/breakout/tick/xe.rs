//! TK-951 (`xe`, `xx`; owner 07.12 «тут попробуй еще по частичному снятию, динамике снятия или ускорению снятия»): external entry and exit times.
//!
//! The file `P42_XE` (CSV, header `cell,sym,sig_ms,t_ms`; `sig_ms` — the signal moment of the setup, `t_ms` — the entry or exit moment, both epoch ms) holds the
//! moments chosen outside the engine (a model fire, an eat trigger, a random null draw). A variant picks its cell by `xe` (entry) or `xx` (exit). Read once per process;
//! the engine times are relative to the grid start `P42_T0` (`data::t0_ms`). One lookup per signal (not per trade of the tape).

use super::entry::tape_last_side;
use super::sim::Cursor;
use super::src::TradeSrc;
use super::DAY_MS;
use crate::breakout::data::t0_ms;
use crate::breakout::Side;
use anyhow::{bail, Context, Result};
use std::collections::HashMap;
use std::sync::OnceLock;

/// The age window of the external entry's fill: the prints within 1 s before the order arrives.
pub const XE_W_MS: i64 = 1000;

/// The table: coin → (cell, signal epoch ms) → moment epoch ms.
#[derive(Debug, Default)]
pub struct XeTab {
    m: HashMap<Box<str>, HashMap<(u16, i64), i64>>,
}

impl XeTab {
    /// Parses the CSV text; a repeated (cell, sym, sig_ms) — an error (one moment per setup and cell).
    pub fn parse(text: &str) -> Result<XeTab> {
        let mut lines = text.lines();
        let head = lines.next().context("P42_XE: empty file")?;
        if head.trim_end_matches('\r') != "cell,sym,sig_ms,t_ms" {
            bail!("P42_XE: the header must be `cell,sym,sig_ms,t_ms`");
        }
        let mut t = XeTab::default();
        for (i, l) in lines.enumerate() {
            let l = l.trim_end_matches('\r');
            if l.is_empty() {
                continue;
            }
            let f: Vec<&str> = l.split(',').collect();
            if f.len() != 4 {
                bail!("P42_XE line {}: 4 fields expected", i + 2);
            }
            let cell: u16 = f[0]
                .parse()
                .with_context(|| format!("P42_XE line {}: cell", i + 2))?;
            let sig: i64 = f[2]
                .parse()
                .with_context(|| format!("P42_XE line {}: sig_ms", i + 2))?;
            let at: i64 = f[3]
                .parse()
                .with_context(|| format!("P42_XE line {}: t_ms", i + 2))?;
            if t.m
                .entry(f[1].into())
                .or_default()
                .insert((cell, sig), at)
                .is_some()
            {
                bail!("P42_XE line {}: repeated cell {cell} {} {sig}", i + 2, f[1]);
            }
        }
        Ok(t)
    }

    /// The moment (epoch ms) of cell `cell` for the setup (`sym`, signal epoch ms `sig`).
    pub fn get(&self, cell: u16, sym: &str, sig: i64) -> Option<i64> {
        self.m.get(sym)?.get(&(cell, sig)).copied()
    }
}

static XE: OnceLock<XeTab> = OnceLock::new();

/// Installs a table (tests); `false` — a table is already installed.
#[cfg(test)]
pub fn install(t: XeTab) -> bool {
    XE.set(t).is_ok()
}

/// The table of the process: the installed one or the file `P42_XE` (a missing or bad file — a stop: a variant with `xe` / `xx` cannot run silently without it).
#[allow(clippy::panic)]
fn tab() -> &'static XeTab {
    XE.get_or_init(|| {
        let path =
            std::env::var("P42_XE").unwrap_or_else(|_| panic!("xe / xx need P42_XE (TK-951)"));
        let s = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("P42_XE={path}: {e}"));
        XeTab::parse(&s).unwrap_or_else(|e| panic!("P42_XE={path}: {e:#}"))
    })
}

/// The moment of cell `cell` for the signal `sig_ms` (engine ms) of coin `sym`, in engine ms; `None` — no row.
pub fn at(cell: u16, sym: &str, sig_ms: i64) -> Option<i64> {
    let t0 = t0_ms();
    tab().get(cell, sym, t0 + sig_ms).map(|t| t - t0)
}

/// The fill of a market entry arriving at `t` (engine ms), frame price: the worse for us of the last entry-side print (a short sells at the bid — the last seller-aggressor print)
/// and the last print of any side, both within `XE_W_MS` before `t`; `None` — no entry-side print in the window.
pub fn fill(src: &dyn TradeSrc, sym: &str, side: Side, t: i64) -> Option<i64> {
    let day = (t.max(0) / DAY_MS) as usize;
    let ticks = src.day(sym, day)?;
    let short = side == Side::Short;
    let s = side.s();
    let (pe, ae) = tape_last_side(src, sym, day, &ticks, t, short, XE_W_MS)?;
    let mut p = s * pe;
    if let Some((po, ao)) = tape_last_side(src, sym, day, &ticks, t, !short, XE_W_MS) {
        if ao < ae {
            p = p.max(s * po);
        }
    }
    Some(p)
}

/// TK-1044 (`xea`): the fill of the external entry — `fill_next` when `next`, else the TK-951 `fill`.
pub fn fill_by(src: &dyn TradeSrc, sym: &str, side: Side, t: i64, next: bool) -> Option<i64> {
    if next {
        fill_next(src, sym, side, t)
    } else {
        fill(src, sym, side, t)
    }
}

/// TK-953 (`x2q = 0`): the fill of a market order arriving at `t` (engine ms), frame price — the first entry-side print (a short sells at the bid: the first seller-aggressor print)
/// at or after the arrival within `XE_W_MS`; none — the last entry-side print within `XE_W_MS` before; `None` — neither. Fixes the stale last-print fill of `fill` in fast moves
/// (TK-951: TRADOOR 29.11.2025 2.7617 last-before vs 2.6087 first-after).
pub fn fill_next(src: &dyn TradeSrc, sym: &str, side: Side, t: i64) -> Option<i64> {
    let day = (t.max(0) / DAY_MS) as usize;
    let base = day as i64 * DAY_MS;
    let ticks = src.day(sym, day)?;
    let short = side == Side::Short;
    let idx = ticks.partition_point(|x| base + i64::from(x.off()) < t);
    let mut cur = Cursor::new(src, sym, day, idx);
    while let Some((ms, px, bm)) = cur.next_tick() {
        if ms - t > XE_W_MS {
            break;
        }
        if bm == short {
            return Some(side.s() * px);
        }
    }
    let (pe, _) = tape_last_side(src, sym, day, &ticks, t, short, XE_W_MS)?;
    Some(side.s() * pe)
}
