//! TK-1125 trend filter v6 (`kb/task/TK-1125/trend-filter/SPEC-v8.md` § 3, decision В-344): the Kalman centre of the base as a trend measure. Rule В-339: computing code is Rust.
//!
//! Owner: «А проверяли по цене плбс калману или только по цене?» · «Нужно посчитать минутное, 5 минутное, 15 минутное, 30 минутное тоже».
//!
//! What this module is: the DERIVED per-minute store `k42` of a coin and the prefix arrays the features read. The filter is the base's own (`wickentry::filter::grid_filter`, bit-equal to the walker's), run over the tick tape in chunks
//! (5 days + 1 warm-up day in front); each minute bar keeps three numbers: the centre at the START of the bar `cb`, and over the 60 seconds that END at the next boundary the count of valid seconds `n` and the sum of the
//! displacement `D = (y - c) / sigma`. Position `i` = the minute being formed (`i = k + DM`, as `regime.rs`); the state at the start of bar `i` holds the prints of the bars `<= i - 1` only, the convention of every other
//! feature (spec v5 § 2). A feature of a window of `W` minutes at `i` reads `cb[i]`, `cb[i - W]` and the prefix sums over the bars `i - W ..= i - 1`. Two measures (owner: «Добавь 2 фильтра по калману тоже виесте с этим»):
//! K1 the slope of the centre, K2 the distance of the price from the centre over the window (distance x time away).
//!
//! Unknown never refuses: a window is known only when all `60 W` seconds are valid (sigma finite and positive, so never in the first 300 s of a chunk and never over a day the tape lacks).
//! File `<SYM>.k42` (little endian): `b"K42B"`, `u32` first position, `u32` bars, then `cb[np]` `f64`, `sd[np]` `f64`, `n[np]` `u8`.

use super::levers::px;
use super::regime::CONSTS;
use super::regimeg::{chunk_recs, write_g42, GRec};
use super::{DAY0, DAY1, DM, NPOS};
use crate::wickentry::filter::grid_filter;
use crate::wickwalk::month::Month;
use crate::wickwalk::tape::{CoinTape, DAY_MS};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

pub const MAGIC: &[u8; 4] = b"K42B";
/// seconds of a minute bar
const SEC: usize = 60;
/// minutes of a day
const DAY_MIN: usize = 1440;

/// One minute bar of the store.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bar {
    /// the centre after the last print before the START of the bar (`NaN` when unknown)
    pub cb: f64,
    /// valid seconds of the bar (`0 ..= 60`)
    pub n: u8,
    /// the sum of `D` over the valid seconds
    pub sd: f64,
}

impl Bar {
    pub const UNKNOWN: Bar = Bar {
        cb: f64::NAN,
        n: 0,
        sd: 0.0,
    };
}

/// The bars of a coin over whole days: `bars[j]` is position `p_lo + j`.
#[derive(Clone, Debug, PartialEq)]
pub struct KData {
    pub p_lo: usize,
    pub bars: Vec<Bar>,
}

/// The bars of one chunk from its filter arrays: bar `b` has its boundary at second `s0 + 60 b` and its seconds are `s0 + 60 b + 1 ..= s0 + 60 b + 60`. A bar that reaches past the arrays is unknown.
pub fn aggregate(y: &[f64], c: &[f64], sg: &[f64], s0: usize, nbars: usize) -> Vec<Bar> {
    let len = y.len().min(c.len()).min(sg.len());
    let mut out = Vec::with_capacity(nbars);
    for b in 0..nbars {
        let sb = s0 + SEC * b;
        let (Some(&cb), true) = (c.get(sb), sb + SEC < len) else {
            out.push(Bar::UNKNOWN);
            continue;
        };
        let mut bar = Bar {
            cb: if cb.is_finite() && cb > 0.0 {
                cb
            } else {
                f64::NAN
            },
            n: 0,
            sd: 0.0,
        };
        for s in sb + 1..=sb + SEC {
            let (Some(&ys), Some(&cs), Some(&gs)) = (y.get(s), c.get(s), sg.get(s)) else {
                continue;
            };
            if ys.is_finite() && cs.is_finite() && gs.is_finite() && gs > 0.0 {
                bar.n += 1;
                bar.sd += (ys - cs) / gs;
            }
        }
        out.push(bar);
    }
    out
}

/// The bars of a chunk from its prints: the base's filter from `w0` over `ns` seconds, then [`aggregate`] for `nbars` bars whose first boundary is `first_bar_ms` (a whole second after `w0`).
pub fn chunk_bars(
    t: &[i64],
    p: &[f64],
    w0: i64,
    ns: usize,
    first_bar_ms: i64,
    nbars: usize,
) -> Vec<Bar> {
    let (y, c, sg) = grid_filter(t, p, w0, ns);
    let s0 = usize::try_from((first_bar_ms - w0) / 1000).unwrap_or(0);
    aggregate(&y, &c, &sg, s0, nbars)
}

/// What a build did, per coin.
#[derive(Clone, Copy, Debug, Default)]
pub struct BuildStats {
    pub chunks: usize,
    pub chunks_unknown: usize,
    pub ticks: usize,
}

/// One chunk of a build plan: the days `ds ..= de` (epoch days); `skip` = not read, its bars and records are unknown (the plan of the EK2 check of `regimeek.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub ds: i64,
    pub de: i64,
    pub skip: bool,
}

/// The registered plan: chunks of `chunk_days` days from `d_first` to `d_last` (the last one is shorter when the range does not divide).
pub fn chunk_plan(d_first: i64, d_last: i64, chunk_days: i64) -> Vec<Span> {
    let step = chunk_days.max(1);
    let mut plan = Vec::new();
    let mut ds = d_first;
    while ds <= d_last {
        let de = (ds + step - 1).min(d_last);
        plan.push(Span {
            ds,
            de,
            skip: false,
        });
        ds = de + 1;
    }
    plan
}

/// The bars of the days `d_first ..= d_last` (epoch days inside the tape's window) of one coin, in chunks of [`CONSTS.k_chunk_days`] days with [`CONSTS.k_warm_days`] days of warm-up in front, and the gate-instant
/// records (`regimeg`, spec v7 § 3a) of the instants `instants` (ms) that fall in the days of a known chunk; an instant in an unknown chunk, or outside the days, has no record. A chunk with a day missing in its span
/// is unknown (its bars are [`Bar::UNKNOWN`]); a warm-up day the tape lacks only shortens the warm-up.
pub fn build_coin(
    tape: &mut CoinTape,
    d_first: i64,
    d_last: i64,
    instants: &[i64],
) -> Result<(KData, Vec<GRec>, BuildStats)> {
    let plan = chunk_plan(d_first, d_last, CONSTS.k_chunk_days);
    build_coin_plan(tape, d_first, d_last, instants, &plan)
}

/// [`build_coin`] over an explicit plan: the chunks must tile `d_first ..= d_last` in order. The chunk code is the registered one; only the chunk boundaries (and `skip`) come from the plan.
pub fn build_coin_plan(
    tape: &mut CoinTape,
    d_first: i64,
    d_last: i64,
    instants: &[i64],
    plan: &[Span],
) -> Result<(KData, Vec<GRec>, BuildStats)> {
    if d_first < DAY0 || d_last > DAY1 || d_last < d_first {
        bail!("days {d_first} .. {d_last} are outside the tape window {DAY0} .. {DAY1}");
    }
    let mut next = d_first;
    for sp in plan {
        if sp.ds != next || sp.de < sp.ds {
            bail!(
                "plan: chunk {} .. {} does not follow day {next}",
                sp.ds,
                sp.de
            );
        }
        next = sp.de + 1;
    }
    if next != d_last + 1 {
        bail!("plan ends at day {}, the range at {d_last}", next - 1);
    }
    let ndays = usize::try_from(d_last - d_first + 1)?;
    let mut bars: Vec<Bar> = Vec::with_capacity(ndays * DAY_MIN);
    let mut st = BuildStats::default();
    let mut recs: Vec<GRec> = Vec::new();
    for sp in plan {
        let (ds, de) = (sp.ds, sp.de);
        let nb = usize::try_from(de - ds + 1)? * DAY_MIN;
        let w0 = (ds - CONSTS.k_warm_days) * DAY_MS;
        let end = (de + 1) * DAY_MS;
        st.chunks += 1;
        let sl = if sp.skip {
            None
        } else {
            Some(tape.slice(w0, end, ds * DAY_MS))
        };
        match sl {
            Some(sl) if sl.ok && !sl.t.is_empty() => {
                st.ticks += sl.t.len();
                let p: Vec<f64> = sl.pe8.iter().map(|&x| px(x)).collect();
                let ns = usize::try_from((end - w0) / 1000)?;
                let (y, c, sg) = grid_filter(&sl.t, &p, w0, ns);
                let s0 = usize::try_from((ds * DAY_MS - w0) / 1000)?;
                bars.extend(aggregate(&y, &c, &sg, s0, nb));
                let here: Vec<i64> = instants
                    .iter()
                    .copied()
                    .filter(|&g| g >= ds * DAY_MS && g < end)
                    .collect();
                if !here.is_empty() {
                    recs.extend(chunk_recs(&sl.t, &p, w0, &y, &c, &sg, &here));
                }
            }
            _ => {
                st.chunks_unknown += 1;
                bars.extend(std::iter::repeat_n(Bar::UNKNOWN, nb));
            }
        }
    }
    let p_lo = DM + usize::try_from(d_first - DAY0)? * DAY_MIN;
    Ok((KData { p_lo, bars }, recs, st))
}

fn put_u32(b: &mut Vec<u8>, v: usize) -> Result<()> {
    b.extend_from_slice(&u32::try_from(v)?.to_le_bytes());
    Ok(())
}

/// The bytes of a `k42` file.
pub fn encode(d: &KData) -> Result<Vec<u8>> {
    let np = d.bars.len();
    let mut b = Vec::with_capacity(12 + np * 17);
    b.extend_from_slice(MAGIC);
    put_u32(&mut b, d.p_lo)?;
    put_u32(&mut b, np)?;
    for x in &d.bars {
        b.extend_from_slice(&x.cb.to_le_bytes());
    }
    for x in &d.bars {
        b.extend_from_slice(&x.sd.to_le_bytes());
    }
    b.extend(d.bars.iter().map(|x| x.n));
    Ok(b)
}

fn rd_u32(b: &[u8], p: usize) -> Result<usize> {
    let s: [u8; 4] = b
        .get(p..p + 4)
        .and_then(|x| x.try_into().ok())
        .context("k42 truncated")?;
    Ok(usize::try_from(u32::from_le_bytes(s))?)
}

fn rd_f64s(b: &[u8], p: usize, n: usize) -> Result<Vec<f64>> {
    let s = b.get(p..p + 8 * n).context("k42 truncated")?;
    Ok(s.chunks_exact(8)
        .map(|c| {
            let mut a = [0u8; 8];
            a.copy_from_slice(c);
            f64::from_le_bytes(a)
        })
        .collect())
}

/// Parse the bytes of a `k42` file.
pub fn decode(b: &[u8]) -> Result<KData> {
    if b.get(..4).is_none_or(|m| m != MAGIC.as_slice()) {
        bail!("not a k42 file");
    }
    let p_lo = rd_u32(b, 4)?;
    let np = rd_u32(b, 8)?;
    let cb = rd_f64s(b, 12, np)?;
    let sd = rd_f64s(b, 12 + 8 * np, np)?;
    let q = 12 + 16 * np;
    let n = b.get(q..q + np).context("k42 truncated")?;
    let bars = (0..np)
        .map(|j| Bar {
            cb: cb.get(j).copied().unwrap_or(f64::NAN),
            n: n.get(j).copied().unwrap_or(0),
            sd: sd.get(j).copied().unwrap_or(0.0),
        })
        .collect();
    Ok(KData { p_lo, bars })
}

pub fn write_k42(path: &Path, d: &KData) -> Result<()> {
    fs::write(path, encode(d)?).with_context(|| format!("write {}", path.display()))
}

/// `None` when the coin has no `k42` file.
pub fn read_k42(path: &Path) -> Result<Option<KData>> {
    if !path.exists() {
        return Ok(None);
    }
    let b = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    Ok(Some(
        decode(&b).with_context(|| path.display().to_string())?,
    ))
}

/// The window numbers of a known window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KWin {
    /// `ln(cb[i] / cb[i - W])`
    pub rk: f64,
    /// valid seconds (always `60 W` for a known window)
    pub n: u32,
    pub sd: f64,
}

/// The prefix arrays over the working positions (`NPOS`), the form the features read.
#[derive(Clone, Debug)]
pub struct KMin {
    cb: Vec<f64>,
    pn: Vec<u32>,
    psd: Vec<f64>,
}

impl KMin {
    /// Positions outside the data are unknown (`cb` NaN, no valid second).
    pub fn new(d: &KData) -> KMin {
        let mut cb = vec![f64::NAN; NPOS];
        let mut pn = Vec::with_capacity(NPOS + 1);
        let mut psd = Vec::with_capacity(NPOS + 1);
        let (mut an, mut asd) = (0u32, 0.0f64);
        pn.push(an);
        psd.push(asd);
        for j in 0..NPOS {
            if let Some(b) = j.checked_sub(d.p_lo).and_then(|k| d.bars.get(k)) {
                if let Some(slot) = cb.get_mut(j) {
                    *slot = b.cb;
                }
                an += u32::from(b.n);
                asd += b.sd;
            }
            pn.push(an);
            psd.push(asd);
        }
        KMin { cb, pn, psd }
    }

    /// The store as the features see it at position `i` and no later one (check E1): everything after `i` is dropped.
    pub fn cut(&self, i: usize) -> KMin {
        let k = i + 1;
        KMin {
            cb: self.cb.get(..k).unwrap_or(&self.cb).to_vec(),
            pn: self.pn.get(..k).unwrap_or(&self.pn).to_vec(),
            psd: self.psd.get(..k).unwrap_or(&self.psd).to_vec(),
        }
    }

    /// The window of the bars `i - W ..= i - 1`; `None` unless every one of its `60 W` seconds is valid and both centres are known.
    pub fn window(&self, i: usize, w: usize) -> Option<KWin> {
        let lo = i.checked_sub(w).filter(|_| w > 0)?;
        let need = u32::try_from(SEC.checked_mul(w)?).ok()?;
        let n = self.pn.get(i)?.checked_sub(*self.pn.get(lo)?)?;
        if n != need {
            return None;
        }
        let (hi_c, lo_c) = (*self.cb.get(i)?, *self.cb.get(lo)?);
        if !(hi_c.is_finite() && lo_c.is_finite() && hi_c > 0.0 && lo_c > 0.0) {
            return None;
        }
        Some(KWin {
            rk: (hi_c / lo_c).ln(),
            n,
            sd: *self.psd.get(i)? - *self.psd.get(lo)?,
        })
    }
}

impl KWin {
    /// `Dk_W` (K2): the mean signed displacement of the price from the centre in sigmas over the window = the distance integrated over the time away, per second (signed; `|.|` is the feature).
    pub fn distance(&self) -> f64 {
        self.sd / f64::from(self.n)
    }
}

/// The days the store must cover for the months of a run: from `fit_days + 1` days before the first month (the features of the first fit minute read a window of up to 240 minutes behind it) to the last day of the
/// last month, clamped to the tape's window.
pub fn day_range(months: &[Month]) -> Result<(i64, i64)> {
    let first = months.iter().map(|m| m.ms0.div_euclid(DAY_MS)).min();
    let last = months.iter().map(|m| (m.ms1 - 1).div_euclid(DAY_MS)).max();
    let (Some(first), Some(last)) = (first, last) else {
        bail!("no month given");
    };
    let fit = i64::try_from(CONSTS.fit_days)?;
    Ok(((first - fit - 1).max(DAY0), last.min(DAY1)))
}

/// The coins of the fills files (the distinct `sym` column), sorted.
pub fn syms_of_fills(files: &[PathBuf]) -> Result<Vec<String>> {
    let mut set = BTreeSet::new();
    for f in files {
        let fills = super::io::read_fills(f)?;
        let i = fills.col("sym")?;
        for r in &fills.rows {
            set.insert(
                r.get(i)
                    .ok_or_else(|| anyhow!("fills row too short"))?
                    .clone(),
            );
        }
    }
    Ok(set.into_iter().collect())
}

/// What `kstore` does.
pub struct StoreOpts {
    /// the tick store (`wickwalk::tape::ROOT`)
    pub root: PathBuf,
    /// where `<SYM>.k42` is written
    pub out: PathBuf,
    pub syms: Vec<String>,
    /// the gate instants (ms) per coin from the fills files (spec v7 § 3a); a coin listed here also gets `<SYM>.g42`
    pub instants: std::collections::BTreeMap<String, Vec<i64>>,
    pub d_first: i64,
    pub d_last: i64,
    pub threads: usize,
}

/// One coin of a store build.
#[derive(Clone, Debug)]
pub struct CoinBuilt {
    pub sym: String,
    pub stats: BuildStats,
    /// gate-instant records written to `<SYM>.g42` (0 when the coin has no instants)
    pub recs: usize,
    /// instants asked for
    pub asked: usize,
    pub wall_s: f64,
}

/// Build `<out>/<SYM>.k42` for every coin, one coin per thread job; the results come back in the order of `syms`.
pub fn build_store(o: &StoreOpts) -> Result<Vec<CoinBuilt>> {
    fs::create_dir_all(&o.out).with_context(|| format!("create {}", o.out.display()))?;
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, CoinBuilt)>> = Mutex::new(Vec::new());
    let err: Mutex<Option<anyhow::Error>> = Mutex::new(None);
    std::thread::scope(|sc| {
        for _ in 0..o.threads.max(1) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(sym) = o.syms.get(i) else {
                    break;
                };
                let t0 = Instant::now();
                let r = (|| -> Result<CoinBuilt> {
                    let mut tape = CoinTape::new(&o.root, sym);
                    let ins: &[i64] = o.instants.get(sym).map_or(&[], Vec::as_slice);
                    let (d, recs, stats) = build_coin(&mut tape, o.d_first, o.d_last, ins)?;
                    write_k42(&o.out.join(format!("{sym}.k42")), &d)?;
                    if !ins.is_empty() {
                        write_g42(&o.out.join(format!("{sym}.g42")), &recs)?;
                    }
                    Ok(CoinBuilt {
                        sym: sym.clone(),
                        stats,
                        recs: recs.len(),
                        asked: ins.len(),
                        wall_s: t0.elapsed().as_secs_f64(),
                    })
                })();
                match r {
                    Ok(c) => {
                        if let Ok(mut g) = done.lock() {
                            g.push((i, c));
                        }
                    }
                    Err(e) => {
                        if let Ok(mut g) = err.lock() {
                            g.get_or_insert(e.context(format!("coin {sym}")));
                        }
                        break;
                    }
                }
            });
        }
    });
    if let Ok(mut g) = err.lock() {
        if let Some(e) = g.take() {
            return Err(e);
        }
    }
    let mut v = done.into_inner().unwrap_or_default();
    v.sort_by_key(|x| x.0);
    Ok(v.into_iter().map(|x| x.1).collect())
}
