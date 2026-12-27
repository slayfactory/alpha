//! `book walk --stop-at`: every stop exit (`how` 4) priced again as the stop sent at the same print and filled `N` ms later (protocol
//! blow-elsewhere § 4b). The trigger is the engine's own: `t_out_ms` less `mx_stop_gap_ms` of `macd-shape.tsv`; the fill is the engine's own
//! (`taker_fill_at_bm`: the first print of the exit's aggressor from trigger + `N`). Whether the signal (the MACD break, `BarSignals`) would
//! have filled before it is marked; such a lot still leaves by the stop.

use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use super::risktables::par_map;
use super::tsv;
use super::walk::Lot;
use crate::wickentry::macd::{BarSignals, MacdCfg, MacdMemo};
use crate::wickentry::walk::{exit_side_ok, taker_fill_at_bm, TakerFill};
use crate::wickwalk::num::f64_from_i64;
use crate::wickwalk::tape::CoinTape;

pub const HOW_STOP: u8 = 4;
/// the exits by the signal: the break in plus and in minus
const HOW_SIGNAL: [u8; 2] = [30, 36];
/// the tape read before a fill: more than the MACD's warm-up
const BEFORE_MS: i64 = 3_600_000;
/// and after the latest moment asked
const AFTER_MS: i64 = 600_000;
const SHAPE_FILE: &str = "macd-shape.tsv";

pub struct Req {
    /// ms from the trigger
    pub at: Vec<i64>,
    pub ticks: PathBuf,
    /// the cells' signal and order delay
    pub signal: MacdCfg,
    /// grid -> the offset of its MACD bars, ms (`mo` of its cells)
    pub offsets: BTreeMap<String, i64>,
    pub threads: usize,
}

/// The Extras tail of the run's cells (`mx=1;mr=P;...;ml=100`) as the engine reads it.
pub fn signal_cfg(keys: &str) -> Result<MacdCfg> {
    let cfg = crate::wickentry::run::parse_extras(keys)?.macd;
    ensure!(
        cfg.on() && cfg.lat_ms > 0,
        "--signal: the keys of the signal exit with its delay (mx, ml)"
    );
    Ok(cfg)
}

/// `grid:offset,...` as `--grid-mo` takes it.
pub fn offsets(s: &str) -> Result<BTreeMap<String, i64>> {
    s.split(',')
        .map(|pair| {
            let (grid, mo) = pair.split_once(':').context("--grid-mo: grid:offset,...")?;
            Ok((grid.to_string(), tsv::parse(mo)?))
        })
        .collect()
}

/// A later sale of a stopped lot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub t: i64,
    /// the model price: the print's, the run's slippage kept
    pub p: f64,
    /// the signal's order would have filled before this one
    pub signal_first: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stopped {
    /// which of the given lots
    pub lot: usize,
    /// the trigger print after the fill, ms
    pub touch_ms: i64,
    pub at: Vec<Moment>,
}

/// The counts of the check against the stored run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Check {
    /// stop lots
    pub stops: usize,
    /// of them: the engine's fill at trigger + delay is not the stored `t_out_ms`
    pub off: usize,
    /// of them: the rebuilt signal fills before the stored stop
    pub early_signal: usize,
    /// lots that left by the signal
    pub signals: usize,
    /// of them: the rebuilt signal fills at the stored `t_out_ms`
    pub signals_same: usize,
}

impl Check {
    fn add(&mut self, o: Check) {
        self.stops += o.stops;
        self.off += o.off;
        self.early_signal += o.early_signal;
        self.signals += o.signals;
        self.signals_same += o.signals_same;
    }
}

/// The prints of one coin around a lot.
pub struct Prints<'a> {
    pub t: &'a [i64],
    pub p: &'a [f64],
    pub bm: &'a [bool],
}

/// The fill print of the first MACD break after the lot's fill, when it is not later than `until_ms`.
fn signal_fill(tape: &Prints<'_>, l: &Lot, until_ms: i64, cfg: &MacdCfg) -> Option<usize> {
    let sd = f64::from(l.sd);
    let ie = tape.t.partition_point(|&t| t < l.t_in);
    let mut memo = MacdMemo::default();
    let mut bars = BarSignals::new(tape.t, tape.p, ie, sd, cfg, &mut memo)?;
    while let Some(b) = bars.next(tape.t, tape.p) {
        if b.t.saturating_add(cfg.lat_ms) > until_ms {
            break;
        }
        if b.broke && b.t > l.t_in {
            let from = tape
                .t
                .partition_point(|&t| t < b.t.saturating_add(cfg.lat_ms))
                .max(b.kc);
            return (from..tape.t.len()).find(|&k| exit_side_ok(Some(tape.bm), k, sd));
        }
    }
    None
}

/// The moments of one stopped lot; `true` beside = the fill at the run's own delay is the stored one.
pub fn later(
    tape: &Prints<'_>,
    l: &Lot,
    gap_ms: i64,
    at: &[i64],
    cfg: &MacdCfg,
) -> Result<(i64, Vec<Moment>, bool, bool)> {
    let sd = f64::from(l.sd);
    let trigger = l.t_out - gap_ms;
    let k = tape.t.partition_point(|&t| t < trigger);
    ensure!(
        tape.t.get(k) == Some(&trigger),
        "{} at {trigger}: no print at the stop's trigger",
        l.coin
    );
    let last = tape.t.len() - 1;
    // the first print from trigger + N of the exit's own aggressor, else the tape's last (the engine's end)
    let fill = |delay_ms: i64| {
        let tf = TakerFill {
            delay_ms,
            slip: 0.0,
            standing: false,
        };
        taker_fill_at_bm(tape.t, tape.p, k, sd, &tf, Some(tape.bm)).map_or(last, |f| f.0)
    };
    let own = fill(cfg.lat_ms);
    let same = tape.t.get(own) == Some(&l.t_out);
    let slip = sd * (tape.p.get(own).context("no print")? - l.p_out);
    let fills: Vec<usize> = at.iter().map(|&n| fill(n)).collect();
    let until = fills
        .iter()
        .chain([&own])
        .filter_map(|&m| tape.t.get(m))
        .max()
        .copied()
        .unwrap_or(l.t_out);
    let signal = signal_fill(tape, l, until, cfg);
    let moments = fills
        .iter()
        .map(|&m| {
            Ok(Moment {
                t: *tape.t.get(m).context("no print")?,
                p: tape.p.get(m).context("no print")? - sd * slip,
                signal_first: signal.is_some_and(|s| s < m),
            })
        })
        .collect::<Result<_>>()?;
    let early = signal.is_some_and(|s| s < own);
    Ok((trigger - l.t_in, moments, same, early))
}

/// The same lot leaving at a later moment: the walk prices it as any other.
pub fn moved(l: &Lot, m: &Moment) -> Lot {
    let size = l.notional();
    let shift = f64::from(l.sd) * (m.p - l.p_out) / l.p_in * 1e4;
    Lot {
        t_out: m.t,
        p_out: m.p,
        net_bps: l.net_bps + shift,
        net_usd: l.net_usd + size * shift * 1e-4,
        size_usd: Some(size),
        ..l.clone()
    }
}

pub(super) type Key = (usize, u32, String, String, String, String, String);

fn key_of(l: &Lot) -> Key {
    (
        l.file,
        l.cell,
        l.phase.clone(),
        l.job.clone(),
        l.coin.clone(),
        l.pos.clone(),
        l.lot.clone(),
    )
}

/// `mx_stop_gap_ms` of the stopped lots, from the `macd-shape.tsv` beside each fills file.
pub(super) fn gaps(fills: &[PathBuf]) -> Result<HashMap<Key, i64>> {
    let mut out = HashMap::new();
    for (file, path) in fills.iter().enumerate() {
        read_gaps(file, &path.with_file_name(SHAPE_FILE), &mut out)?;
    }
    Ok(out)
}

fn read_gaps(file: usize, path: &Path, out: &mut HashMap<Key, i64>) -> Result<()> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "cell",
            "phase",
            "job",
            "coin",
            "pos",
            "lot",
            "mx_stop_gap_ms",
        ],
    )?;
    for line in lines {
        let line = line?;
        let [cell, phase, job, coin, pos, lot, gap] = tsv::fields(&line, &at)?;
        let Ok(gap) = gap.parse::<f64>() else {
            continue;
        };
        if !gap.is_finite() {
            continue;
        }
        let key = (
            file,
            tsv::parse(cell)?,
            phase.into(),
            job.into(),
            coin.into(),
            pos.into(),
            lot.into(),
        );
        // whole ms, written as a number
        let gap = format!("{gap:.0}").parse()?;
        out.insert(key, gap);
    }
    Ok(())
}

/// Every stopped lot of `lots` with its later moments, and the check against the stored run.
pub fn plan(lots: &[Lot], fills: &[PathBuf], req: &Req) -> Result<(Vec<Stopped>, Check)> {
    ensure!(!req.at.is_empty(), "--stop-at: no moments");
    let gaps = gaps(fills)?;
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, l) in lots.iter().enumerate() {
        if l.how == HOW_STOP || HOW_SIGNAL.contains(&l.how) {
            by.entry(&l.coin).or_default().push(i);
        }
    }
    let coins: Vec<(&str, Vec<usize>)> = by.into_iter().collect();
    let max = req.at.iter().copied().max().unwrap_or(0);
    let done = par_map(&coins, req.threads, |(coin, of)| -> Result<_> {
        let last_day = of
            .iter()
            .filter_map(|&i| lots.get(i))
            .map(|l| (l.t_out + max + AFTER_MS).div_euclid(86_400_000))
            .max()
            .unwrap_or(0);
        let mut tape = CoinTape::with_last_day(&req.ticks, coin, last_day);
        let mut out = Vec::new();
        let mut check = Check::default();
        let mut of = of.clone();
        of.sort_by_key(|&i| lots.get(i).map_or(0, |l| l.t_in));
        for i in of {
            let l = lots.get(i).context("no lot")?;
            let mut signal = req.signal;
            signal.off_ms = *req
                .offsets
                .get(&l.phase)
                .with_context(|| format!("--grid-mo lacks the grid {}", l.phase))?;
            let end = l.t_out + max + AFTER_MS;
            let (slice, _, bm) = tape.slice_usd_bm(l.t_in - BEFORE_MS, end, l.t_in);
            ensure!(
                slice.ok && !slice.t.is_empty(),
                "{coin} at {}: no tape",
                l.t_in
            );
            let p: Vec<f64> = slice.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
            let prints = Prints {
                t: &slice.t,
                p: &p,
                bm: &bm,
            };
            if l.how == HOW_STOP {
                let gap = *gaps.get(&key_of(l)).with_context(|| {
                    format!("{coin} at {}: a stop with no gap in {SHAPE_FILE}", l.t_in)
                })?;
                let (touch_ms, at, same, early) = later(&prints, l, gap, &req.at, &signal)?;
                check.stops += 1;
                check.off += usize::from(!same);
                check.early_signal += usize::from(early);
                out.push(Stopped {
                    lot: i,
                    touch_ms,
                    at,
                });
            } else {
                check.signals += 1;
                let fill = signal_fill(&prints, l, l.t_out, &signal);
                check.signals_same +=
                    usize::from(fill.and_then(|k| prints.t.get(k)) == Some(&l.t_out));
            }
        }
        Ok((out, check))
    });
    let mut out = Vec::new();
    let mut check = Check::default();
    for d in done {
        let (mut stopped, c) = d?;
        out.append(&mut stopped);
        check.add(c);
    }
    out.sort_by_key(|s| s.lot);
    Ok((out, check))
}

#[cfg(test)]
#[path = "stopat_tests.rs"]
mod tests;
