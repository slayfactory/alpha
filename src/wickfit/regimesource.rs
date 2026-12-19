//! TK-1125 trend filter, spec v8 EK5 (c) (the fourth reading): the source check — `alpha-wickfit source`, run after `kstore` and BEFORE the gate.
//!
//! Owner: «Минутная свеча запаздывает? У тебя ж тики есть» (the verdicts read the ticks, the thresholds read `/data/bars/m42`: the two must see the same minute).
//! Per coin and minute of the days asked: the bar the tick store gives (prints in `[T, T + 60 s)`: close, high, low) against the `m42` bar of that minute. Pass: each of close, high, low agrees to 1e-9 relative in
//! at least 99 % of the minutes where both exist AND the minutes known in one source only are <= 1 % of the minutes known in either. The coins below the bar are listed in `source-fail.txt` («source mismatch»); the gate reads that list
//! (`--price-unknown-syms`) and takes every PRICE verdict of those coins as unknown (kept, counted); the Kalman cells read the tick store only. A minute with no print is unknown in the tick bars; no carry-forward.

use super::bars::{read_minutes_into, Minutes};
use super::levers::px;
use super::{DM, T0_MS};
use crate::wickwalk::num::f64_from_usize;
use crate::wickwalk::tape::{CoinTape, DAY_MS};
use anyhow::{Context, Result};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// The agreement bars (written in the spec).
pub const AGREE: f64 = 0.99;
pub const ONE_SIDED: f64 = 0.01;
/// The relative tolerance of two prices.
pub const TOL: f64 = 1e-9;

/// The counts of one coin.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CoinSrc {
    pub sym: String,
    pub days: usize,
    pub days_missing: usize,
    pub compared: usize,
    pub eq_close: usize,
    pub eq_high: usize,
    pub eq_low: usize,
    pub only_tape: usize,
    pub only_m42: usize,
}

/// (close, high, low) of the prints in `[a, b)`; `NaN`s when there is none.
pub fn tape_bar(t: &[i64], p: &[f64], a: i64, b: i64) -> (f64, f64, f64) {
    let i0 = t.partition_point(|&x| x < a);
    let i1 = t.partition_point(|&x| x < b);
    match p.get(i0..i1) {
        Some(s) if !s.is_empty() => (
            s.last().copied().unwrap_or(f64::NAN),
            s.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            s.iter().copied().fold(f64::INFINITY, f64::min),
        ),
        _ => (f64::NAN, f64::NAN, f64::NAN),
    }
}

fn close_to(a: f64, b: f64) -> bool {
    (a - b).abs() <= TOL * a.abs().max(b.abs())
}

impl CoinSrc {
    /// One minute: the tick bar against the `m42` bar (close, high, low).
    pub fn minute(&mut self, tape: (f64, f64, f64), m: (f64, f64, f64)) {
        match (tape.0.is_finite(), m.0.is_finite()) {
            (true, true) => {
                self.compared += 1;
                self.eq_close += usize::from(close_to(tape.0, m.0));
                self.eq_high += usize::from(close_to(tape.1, m.1));
                self.eq_low += usize::from(close_to(tape.2, m.2));
            }
            (true, false) => self.only_tape += 1,
            (false, true) => self.only_m42 += 1,
            (false, false) => {}
        }
    }

    fn share(n: usize, d: usize) -> f64 {
        if d == 0 {
            f64::NAN
        } else {
            f64_from_usize(n) / f64_from_usize(d)
        }
    }

    /// The coin passes: close, high and low each agree in >= 99 % of the minutes both sources know, and the one-sided minutes are <= 1 % of the minutes either knows.
    pub fn pass(&self) -> bool {
        let either = self.compared + self.only_tape + self.only_m42;
        self.compared > 0
            && [self.eq_close, self.eq_high, self.eq_low]
                .iter()
                .all(|&n| Self::share(n, self.compared) >= AGREE)
            && Self::share(self.only_tape + self.only_m42, either) <= ONE_SIDED
    }
}

/// What `source` does.
pub struct SrcOpts {
    /// the tick store
    pub root: PathBuf,
    /// the minute store (`<SYM>.m42`)
    pub m42: PathBuf,
    pub syms: Vec<String>,
    /// the days checked (the fit days and both months: `regimek::day_range`)
    pub d_first: i64,
    pub d_last: i64,
    pub out: PathBuf,
    pub threads: usize,
}

fn coin(o: &SrcOpts, sym: &str) -> Result<CoinSrc> {
    let mut c = CoinSrc {
        sym: sym.to_string(),
        ..CoinSrc::default()
    };
    let mut m = Minutes::new();
    let have = read_minutes_into(&o.m42.join(format!("{sym}.m42")), &mut m)?;
    let mut tape = CoinTape::new(&o.root, sym);
    for day in o.d_first..=o.d_last {
        c.days += 1;
        let (a, b) = (day * DAY_MS, (day + 1) * DAY_MS);
        let sl = tape.slice(a, b, a);
        if !sl.ok || sl.t.is_empty() {
            c.days_missing += 1;
            continue;
        }
        let p: Vec<f64> = sl.pe8.iter().map(|&x| px(x)).collect();
        for k in 0..1440i64 {
            let s = a + 60_000 * k;
            let idx = usize::try_from((s - T0_MS).div_euclid(60_000) + i64::try_from(DM)?).ok();
            let mb = idx
                .filter(|_| have)
                .map_or((f64::NAN, f64::NAN, f64::NAN), |i| {
                    (
                        m.c.get(i).copied().unwrap_or(f64::NAN),
                        m.h.get(i).copied().unwrap_or(f64::NAN),
                        m.l.get(i).copied().unwrap_or(f64::NAN),
                    )
                });
            c.minute(tape_bar(&sl.t, &p, s, s + 60_000), mb);
        }
    }
    Ok(c)
}

/// The per-coin csv and the failing list.
pub fn report(cs: &[CoinSrc]) -> (String, String) {
    let mut csv = String::from("sym,days,days_missing,compared,eq_close,eq_high,eq_low,only_tape,only_m42,share_close,share_high,share_low,one_sided_share,pass\n");
    let mut fail = String::new();
    for c in cs {
        let either = c.compared + c.only_tape + c.only_m42;
        let f = |x: f64| {
            if x.is_finite() {
                format!("{x:.6}")
            } else {
                String::from("NaN")
            }
        };
        let _ = writeln!(
            csv,
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            c.sym,
            c.days,
            c.days_missing,
            c.compared,
            c.eq_close,
            c.eq_high,
            c.eq_low,
            c.only_tape,
            c.only_m42,
            f(CoinSrc::share(c.eq_close, c.compared)),
            f(CoinSrc::share(c.eq_high, c.compared)),
            f(CoinSrc::share(c.eq_low, c.compared)),
            f(CoinSrc::share(c.only_tape + c.only_m42, either)),
            c.pass()
        );
        if !c.pass() {
            let _ = writeln!(fail, "{}", c.sym);
        }
    }
    (csv, fail)
}

/// The coins listed in a `source-fail.txt` (one per line, `#` lines skipped).
pub fn read_fail_list(path: &Path) -> Result<std::collections::BTreeSet<String>> {
    let t = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    Ok(t.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_string)
        .collect())
}

/// Check every coin (one per thread job), write `source.csv` and `source-fail.txt`; the result is in the order of `syms`.
pub fn run(o: &SrcOpts) -> Result<Vec<CoinSrc>> {
    fs::create_dir_all(&o.out)?;
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Result<CoinSrc>)>> = Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for _ in 0..o.threads.max(1) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(sym) = o.syms.get(i) else { break };
                let r = coin(o, sym);
                if let Ok(mut d) = done.lock() {
                    d.push((i, r));
                }
            });
        }
    });
    let mut v = done
        .into_inner()
        .map_err(|_| anyhow::anyhow!("source: a worker panicked"))?;
    v.sort_by_key(|x| x.0);
    let cs: Vec<CoinSrc> = v.into_iter().map(|x| x.1).collect::<Result<_>>()?;
    let (csv, fail) = report(&cs);
    fs::write(o.out.join("source.csv"), csv)?;
    fs::write(o.out.join("source-fail.txt"), fail)?;
    Ok(cs)
}
