//! Stage bursts: port of `coin_fit.py` `stage_bursts` / `burst_attrs` / `classify` and of the `setups.load_events` part they use (the burst id: events of one coin and side within 10 minutes of the previous one).
//! A burst row carries what the per-coin fit needs: the extreme print of the burst, the Kalman centre and sigma at the instant before it (the depth in sigma), the class (A / B / C) and the tape at +60 s / +300 s.
//! The Kalman filter is the stack walker's (`wickwalk::kernel::grid_filter`, the port of `coin_fit.grid_filter`); the day bounds are parameters.

use super::np::{at, ati, np_median, np_quantile, sl};
use super::{Window, DAY_MS};
use crate::breakout::par_map;
use crate::breakout::xgrid::xcols::{date_of_day, read_day_file, Day};
use crate::wickfit::bars::np_max;
use crate::wickwalk::kernel::grid_filter;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, i64_from_f64};
use anyhow::{bail, Context, Result};
use std::path::Path;

const LAT: i64 = 4;
const STEP: i64 = 1000;
const WARM: i64 = 7_200_000;
const A_BACK: f64 = 0.8;
const A_MS: i64 = 1000;
const BURST_GAP: f64 = 10.0;

macro_rules! attr_def {
    ($($f:ident => $name:literal),* $(,)?) => {
        /// One burst row (`coin_fit.ACOLS`): every column NaN until the tape fills it.
        #[derive(Clone, Debug)]
        pub struct Attr { $(pub $f: f64),* }
        impl Attr {
            pub fn nan() -> Attr { Attr { $($f: f64::NAN),* } }
            pub fn cells(&self) -> Vec<f64> { vec![$(self.$f),*] }
        }
        /// The columns of `attrs.tsv`.
        pub const ACOLS: &[&str] = &[$($name),*];
    };
}

attr_def! {
    coin => "coin", side => "side", t_first => "t_first", t_last => "t_last", t_ext => "t_ext", p_ext => "p_ext", n_events => "n_events",
    centre => "centre", sigma => "sigma", depth_pct => "depth_pct", depth_sig => "depth_sig", t_half => "t_half", r1s => "r1s", r60 => "r60",
    r300 => "r300", rng => "rng", cls => "cls", cont300 => "cont300", cont600 => "cont600", tape_ok => "tape_ok", recon => "recon",
}

/// One burst of one coin and side: its first / last / extreme print and the number of events with a tape.
#[derive(Clone, Debug)]
pub struct Burst {
    pub coin: usize,
    pub side: i64,
    pub t_first: f64,
    pub t_last: f64,
    pub t_ext: f64,
    pub p_ext: f64,
    pub n: usize,
}

/// One event of `events.tsv` as the burst builder reads it.
struct Ev {
    sym: String,
    side: i64,
    minute: f64,
    tx: f64,
    px: f64,
}

fn col(head: &[String], name: &str) -> Result<usize> {
    head.iter()
        .position(|h| h == name)
        .with_context(|| format!("column {name} missing"))
}

/// The bursts per symbol, in the order of the sorted symbols.
pub type BurstsBySym = Vec<(String, Vec<Burst>)>;

/// `setups.load_events` (the sort, the burst id) + `stage_bursts` (the events with a tape, the bursts, the coin index of the sorted symbols): the symbols of the file and the bursts per symbol.
pub fn bursts_of(
    head: &[String],
    rows: &[Vec<f64>],
    ev_syms: &[String],
) -> Result<(Vec<String>, BurstsBySym)> {
    let (ic, is, im, it, ip) = (
        col(head, "coin")?,
        col(head, "side")?,
        col(head, "minute")?,
        col(head, "tx_ms")?,
        col(head, "px")?,
    );
    let mut evs = Vec::with_capacity(rows.len());
    for r in rows {
        let g = |k: usize| r.get(k).copied().unwrap_or(f64::NAN);
        let Some(sym) = ev_syms.get(crate::wickwalk::num::usize_from_f64(g(ic))) else {
            bail!("event coin {} is not in the symbol list", g(ic));
        };
        evs.push(Ev {
            sym: sym.clone(),
            side: i64_from_f64(g(is)),
            minute: g(im),
            tx: g(it),
            px: g(ip),
        });
    }
    evs.sort_by(|a, b| {
        a.sym
            .cmp(&b.sym)
            .then(a.side.cmp(&b.side))
            .then(a.minute.total_cmp(&b.minute))
    });
    let mut ids = Vec::with_capacity(evs.len());
    let mut id = 0u64;
    for (k, e) in evs.iter().enumerate() {
        let new = match k.checked_sub(1).and_then(|p| evs.get(p)) {
            Some(p) => p.sym != e.sym || p.side != e.side || e.minute - p.minute > BURST_GAP,
            None => true,
        };
        if new {
            id += 1;
        }
        ids.push(id);
    }
    let kept: Vec<(&Ev, u64)> = evs
        .iter()
        .zip(ids)
        .filter(|(e, _)| !e.tx.is_nan())
        .collect();
    let mut syms: Vec<String> = kept.iter().map(|(e, _)| e.sym.clone()).collect();
    syms.dedup();
    let mut out: Vec<(String, Vec<Burst>)> = Vec::new();
    let mut k = 0;
    while let Some(&(e0, id0)) = kept.get(k) {
        let mut end = k;
        while kept
            .get(end)
            .is_some_and(|&(e, i)| e.sym == e0.sym && i == id0)
        {
            end += 1;
        }
        let run = kept.get(k..end).unwrap_or(&[]);
        let pxs: Vec<f64> = run.iter().map(|(e, _)| e.px).collect();
        let ix = super::np::arg_first(&pxs, e0.side == 1);
        let tx_min = run.iter().map(|(e, _)| e.tx).fold(f64::INFINITY, f64::min);
        let tx_max = run
            .iter()
            .map(|(e, _)| e.tx)
            .fold(f64::NEG_INFINITY, f64::max);
        let (t_ext, p_ext) = run
            .get(ix)
            .map_or((f64::NAN, f64::NAN), |(e, _)| (e.tx, e.px));
        let coin = syms.binary_search(&e0.sym).unwrap_or(0);
        let b = Burst {
            coin,
            side: e0.side,
            t_first: tx_min,
            t_last: tx_max,
            t_ext,
            p_ext,
            n: run.len(),
        };
        match out.last_mut() {
            Some((s, v)) if *s == e0.sym => v.push(b),
            _ => out.push((e0.sym.clone(), vec![b])),
        }
        k = end;
    }
    for (_, v) in &mut out {
        v.sort_by(|a, b| a.t_first.total_cmp(&b.t_first));
    }
    Ok((syms, out))
}

/// The days of one coin, decoded on demand and kept while a later day is asked (`coin_fit.CoinTape`); the days outside `[day0, day1]` do not exist.
struct CoinTape<'a> {
    root: &'a Path,
    sym: &'a str,
    w: &'a Window,
    days: Vec<(i64, Option<Day>)>,
}

impl CoinTape<'_> {
    fn day(&mut self, d: i64) -> Option<&Day> {
        if !(self.w.day0..=self.w.day1).contains(&d) {
            return None;
        }
        if !self.days.iter().any(|(x, _)| *x == d) {
            let path = self
                .root
                .join(self.sym)
                .join(format!("{}-{}.tk", self.sym, date_of_day(d)));
            let r = if path.exists() {
                read_day_file(&path, d)
            } else {
                None
            };
            self.days.retain(|(x, _)| *x >= d - 3);
            self.days.push((d, r));
        }
        self.days
            .iter()
            .find(|(x, _)| *x == d)
            .and_then(|(_, r)| r.as_ref())
    }

    /// `slice(a, b, need_a)`: the prints with `a <= t < b` over every day the span touches, and whether every day from `need_a` on was readable (no day at all: empty and not complete).
    fn slice(&mut self, a: i64, b: i64, need_a: i64) -> (Vec<i64>, Vec<i64>, bool) {
        let (mut t, mut p) = (Vec::new(), Vec::new());
        let (mut ok, mut any) = (true, false);
        for d in a.div_euclid(DAY_MS)..=(b - 1).div_euclid(DAY_MS) {
            match self.day(d) {
                None => {
                    if d * DAY_MS + DAY_MS > need_a {
                        ok = false;
                    }
                }
                Some(x) => {
                    any = true;
                    let i = x.t.partition_point(|&v| v < a);
                    let j = x.t.partition_point(|&v| v < b);
                    t.extend_from_slice(sl(&x.t, i, j));
                    p.extend_from_slice(sl(&x.p, i, j));
                }
            }
        }
        if any {
            (t, p, ok)
        } else {
            (Vec::new(), Vec::new(), false)
        }
    }
}

/// The class of a wick and the tape after its extreme print `ix` (`coin_fit.classify`).
pub struct Class {
    pub cls: f64,
    pub thalf: f64,
    pub r1s: f64,
    pub s60: f64,
    pub s300: f64,
    pub rng: f64,
    pub p60: f64,
    pub p300: f64,
    pub p600: f64,
}

pub fn classify(t: &[i64], p: &[f64], ix: usize, sd: f64, pe: f64, d: f64, te: i64) -> Class {
    let price_at = |tau: i64| {
        let k = t.partition_point(|&v| v <= tau);
        k.checked_sub(1).map_or(f64::NAN, |k| at(p, k))
    };
    let tp = sl(t, ix + 1, t.len());
    let pp = sl(p, ix + 1, p.len());
    let r: Vec<f64> = pp.iter().map(|&x| sd * (x - pe) / d).collect();
    let mut r1s = 0.0;
    let mut seen = false;
    for (&tv, &rv) in tp.iter().zip(&r) {
        if tv <= te + A_MS {
            r1s = if seen { np_max(r1s, rv) } else { rv };
            seen = true;
        }
    }
    let thalf = r
        .iter()
        .position(|&x| x >= 0.5)
        .map_or(f64::NAN, |h| f64_from_i64(ati(tp, h) - te) / 1000.0);
    let sec = |a: i64, b: i64| -> Vec<f64> { (a..=b).map(|s| price_at(te + s * 1000)).collect() };
    let s60 = sd * (np_median(&sec(31, 60)) - pe) / d;
    let s300 = sd * (np_median(&sec(241, 300)) - pe) / d;
    let rr: Vec<f64> = sec(61, 300).iter().map(|&x| sd * (x - pe) / d).collect();
    let rng = np_quantile(&rr, 0.9) - np_quantile(&rr, 0.1);
    let cls = if r1s >= A_BACK {
        0.0
    } else if s60 < 0.5 && s300 < 0.5 && (s300 - s60).abs() <= 0.25 && rng < 0.5 {
        1.0
    } else {
        2.0
    };
    Class {
        cls,
        thalf,
        r1s,
        s60,
        s300,
        rng,
        p60: price_at(te + 60_000),
        p300: price_at(te + 300_000),
        p600: price_at(te + 600_000),
    }
}

/// `coin_fit.burst_attrs` of one coin.
pub fn burst_attrs(sym: &str, bursts: &[Burst], root: &Path, w: &Window) -> Vec<Attr> {
    let mut tape = CoinTape {
        root,
        sym,
        w,
        days: Vec::new(),
    };
    bursts.iter().map(|b| one_burst(&mut tape, b)).collect()
}

fn one_burst(tape: &mut CoinTape<'_>, b: &Burst) -> Attr {
    let mut o = Attr::nan();
    o.coin = f64_from_usize(b.coin);
    o.side = f64_from_i64(b.side);
    o.t_first = b.t_first;
    o.t_last = b.t_last;
    o.t_ext = b.t_ext;
    o.p_ext = b.p_ext;
    o.n_events = f64_from_usize(b.n);
    let te = i64_from_f64(b.t_ext);
    let pe = b.p_ext;
    let (a, bb) = (te - WARM, te + 601_000);
    let (t, pe8, ok) = tape.slice(a, bb, te - 1000);
    if t.len() < 100 || !ok {
        o.tape_ok = 0.0;
        return o;
    }
    o.tape_ok = 1.0;
    let p: Vec<f64> = pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
    let ix = t
        .iter()
        .zip(&p)
        .position(|(&tv, &pv)| tv == te && (pv - pe).abs() <= 1e-7 * pe);
    o.recon = if ix.is_some() { 1.0 } else { 0.0 };
    let Some(ix) = ix else { return o };
    let w0 = a.div_euclid(STEP) * STEP;
    let ns = usize::try_from((te + 601_000 - w0).div_euclid(STEP)).unwrap_or(0);
    let (_, c, sg) = grid_filter(&t, &p, w0, ns);
    let u = usize::try_from((te - LAT - w0).div_euclid(STEP)).unwrap_or(usize::MAX);
    let (c0, s0) = (at(&c, u), at(&sg, u));
    o.centre = c0;
    o.sigma = s0;
    let sd = f64_from_i64(b.side);
    let d = sd * (c0 - pe);
    if d.is_nan() || d <= 0.0 || s0.is_nan() {
        return o;
    }
    o.depth_pct = d / c0 * 100.0;
    o.depth_sig = d / s0;
    let k = classify(&t, &p, ix, sd, pe, d, te);
    o.cls = k.cls;
    o.t_half = k.thalf;
    o.r1s = k.r1s;
    o.r60 = k.s60;
    o.r300 = k.s300;
    o.rng = k.rng;
    o.cont300 = (-sd) * (k.p300 - k.p60) / k.p60 * 1e4;
    o.cont600 = (-sd) * (k.p600 - k.p60) / k.p60 * 1e4;
    o
}

/// The output of the stage.
pub struct BurstsOut {
    pub syms: Vec<String>,
    pub rows: Vec<Attr>,
}

/// `coin_fit.stage_bursts` after `load_events`: the rows of every burst, sorted by coin then first print.
pub fn run_bursts(
    head: &[String],
    rows: &[Vec<f64>],
    ev_syms: &[String],
    root: &Path,
    w: &Window,
    threads: usize,
) -> Result<BurstsOut> {
    let (syms, jobs) = bursts_of(head, rows, ev_syms)?;
    let res = par_map(&jobs, threads, |(s, v)| burst_attrs(s, v, root, w));
    let mut all: Vec<Attr> = res.into_iter().flatten().collect();
    all.sort_by(|a, b| {
        a.coin
            .total_cmp(&b.coin)
            .then(a.t_first.total_cmp(&b.t_first))
    });
    Ok(BurstsOut { syms, rows: all })
}
