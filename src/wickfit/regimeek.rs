//! TK-1125 flat with spikes (`kb/task/TK-1125/flat-spikes/SPEC.md` § 6, A5): the checks EK2 and EK4 of the Kalman centre on REAL coins of one part. Rule В-339: computing code is Rust.
//!
//! Owner: «я вроде говорил что если идёт ровно и даёт пики это наше» (В-346). FS1 / FS2 read the centre `kc` of the stored tick records (`<SYM>.g42`, `regimeg.rs`) and the per-coin thresholds of the minute store (`<SYM>.k42`).
//! Both come from the base's filter run in chunks (5 days + 1 warm-up day, `regimek::build_coin`). Two things were never checked on a real coin:
//!
//! * **EK2** chunked = continuous. The same coin is rebuilt in the registered chunks (it must be bit-equal to the stored files: the check that the rebuild is the registered one) and in ONE chunk from the first day after the
//!   coin's last missing day (the filter runs without a restart; the days before it are unknown, as in the stored build). Compared per minute bar (`cb`, `n`, `sd`) and per record of a gate instant (`kc`, `sd`, `kn`).
//! * **EK4** the stored centre is the base's. The base's own window (the fills file's `D`, `wend`, the tape from `D - WARM` to `wend + AFTER`, `wickwalk::kernel::grid_filter` from `w0`, the walker's code, a different
//!   function from the store's `wickentry::filter::grid_filter`) is rebuilt for every fill; its centre at the decision second and the records at the fill's gate instants are compared with the stored ones, and with the `centre`
//!   column of the fills file.
//!
//! The tool also writes the rebuilt records / bars of the checked coins (`store-cont/`, `store-base/`) so that the registered gate can be run again on them and the per-fill verdicts compared (the flags that change).
//! A pair is compared only where both sides are known; a record known on one side only is counted (coverage), never hidden.

use super::io::read_fills;
use super::natr::w0_of;
use super::regimeg::{chunk_recs, read_g42, write_g42, GRec, GStore, KWS};
use super::regimek::{
    build_coin, build_coin_plan, chunk_plan, day_range, read_k42, write_k42, BuildStats, KData,
    Span,
};
use super::{DAY0, DAY1, STEP, WARM};
use crate::wickwalk::kernel::grid_filter as base_filter;
use crate::wickwalk::month::Month;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, i64_from_f64};
use crate::wickwalk::run::{AFTER, LAT};
use crate::wickwalk::tape::{CoinTape, DAY_MS};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

/// the centre pass bar of EK2 (spec v8 § 8): `|dc| / c`
pub const REL_TOL: f64 = 1e-12;
/// the `sd` pass bar of EK2: `|d sd| <= SD_TOL * n` (absolute, per window)
pub const SD_TOL: f64 = 1e-9;

/// The columns of a base fill the checks read.
#[derive(Clone, Debug)]
pub struct FillRow {
    pub sym: String,
    pub d: f64,
    pub wend: i64,
    pub sec: i64,
    pub t_in: i64,
    pub level: f64,
    pub centre: f64,
}

impl FillRow {
    /// the window start of the base (`natr::w0_of`)
    pub fn w0(&self, phase: i64) -> i64 {
        w0_of(self.d, phase)
    }

    /// the decision second of the fill, ms
    pub fn dec_t(&self, phase: i64) -> i64 {
        self.w0(phase) + self.sec * STEP
    }

    /// the gate instant of the print
    pub fn g_t(&self) -> i64 {
        self.t_in - LAT
    }
}

fn num(r: &[String], k: usize, what: &str) -> Result<f64> {
    r.get(k)
        .ok_or_else(|| anyhow!("fills row too short ({what})"))?
        .parse::<f64>()
        .with_context(|| format!("fills column {what}"))
}

/// The fills of a base file and its phase.
pub fn read_rows(path: &Path) -> Result<(Vec<FillRow>, i64)> {
    let f = read_fills(path)?;
    let (is, id, iw, isec, it, il, ic) = (
        f.col("sym")?,
        f.col("D")?,
        f.col("wend")?,
        f.col("sec")?,
        f.col("t_in")?,
        f.col("level")?,
        f.col("centre")?,
    );
    let mut rows = Vec::with_capacity(f.rows.len());
    for r in &f.rows {
        rows.push(FillRow {
            sym: r
                .get(is)
                .ok_or_else(|| anyhow!("fills row too short (sym)"))?
                .clone(),
            d: num(r, id, "D")?,
            wend: i64_from_f64(num(r, iw, "wend")?),
            sec: i64_from_f64(num(r, isec, "sec")?),
            t_in: i64_from_f64(num(r, it, "t_in")?),
            level: num(r, il, "level")?,
            centre: num(r, ic, "centre")?,
        });
    }
    Ok((rows, f.phase))
}

/// The plan of ONE chunk: the days before the first day after the coin's last missing day are skipped (unknown), the rest is one chunk; `last_missing` = the last day of `d_first ..= d_last` the tape lacks.
pub fn continuous_plan(d_first: i64, d_last: i64, last_missing: Option<i64>) -> Vec<Span> {
    let ds0 = last_missing.map_or(d_first, |d| d + 1);
    if ds0 > d_last {
        vec![Span {
            ds: d_first,
            de: d_last,
            skip: true,
        }]
    } else if ds0 > d_first {
        vec![
            Span {
                ds: d_first,
                de: ds0 - 1,
                skip: true,
            },
            Span {
                ds: ds0,
                de: d_last,
                skip: false,
            },
        ]
    } else {
        chunk_plan(d_first, d_last, d_last - d_first + 1)
    }
}

/// The first day of the continuous chunk of a plan, `None` when every day is skipped.
pub fn plan_start(plan: &[Span]) -> Option<i64> {
    plan.iter().find(|s| !s.skip).map(|s| s.ds)
}

/// The same bits, `NaN` equal to `NaN`.
fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits()
}

/// Every number of two records equal to the last bit.
pub fn rec_bits_eq(a: &GRec, b: &GRec) -> bool {
    a.t == b.t
        && a.cl.iter().zip(&b.cl).all(|(x, y)| same(*x, *y))
        && a.tr.iter().zip(&b.tr).all(|(x, y)| same(*x, *y))
        && a.kc.iter().zip(&b.kc).all(|(x, y)| same(*x, *y))
        && a.sd.iter().zip(&b.sd).all(|(x, y)| same(*x, *y))
        && a.kn == b.kn
}

/// What two sets of records differ in (the reference is the first of every pair).
#[derive(Clone, Debug, Default)]
pub struct Acc {
    /// record pairs
    pub recs: usize,
    /// centre pairs known on both sides
    pub kc_cmp: usize,
    pub kc_max_abs: f64,
    pub kc_max_rel: f64,
    /// centre pairs with `|dc| / c > REL_TOL`
    pub kc_over: usize,
    /// a centre finite on one side only
    pub kc_one_sided: usize,
    /// `sd` pairs known on both sides
    pub sd_cmp: usize,
    pub sd_max_abs: f64,
    /// `|d sd| > SD_TOL * n`
    pub sd_over: usize,
    /// windows whose count of valid seconds differs
    pub kn_diff: usize,
    /// records whose price part (`cl`, `tr`) differs in any bit
    pub price_diff: usize,
}

impl Acc {
    /// all windows of the record
    pub fn add(&mut self, a: &GRec, b: &GRec) {
        self.add_n(a, b, a.kc.len(), a.sd.len());
    }

    /// the first `nkc` centres (`kc[0]` = at the instant, `kc[j]` = `KWS[j - 1]` minutes back) and the first `nsd` windows of `KWS`: the FS cells read the windows up to 30 minutes (`nkc` 5, `nsd` 4)
    pub fn add_n(&mut self, a: &GRec, b: &GRec, nkc: usize, nsd: usize) {
        self.recs += 1;
        for (&x, &y) in a.kc.iter().zip(&b.kc).take(nkc) {
            match (x.is_finite(), y.is_finite()) {
                (true, true) => {
                    self.kc_cmp += 1;
                    let abs = (x - y).abs();
                    let rel = abs / x.abs().max(f64::MIN_POSITIVE);
                    self.kc_max_abs = self.kc_max_abs.max(abs);
                    self.kc_max_rel = self.kc_max_rel.max(rel);
                    self.kc_over += usize::from(rel > REL_TOL);
                }
                (false, false) => {}
                _ => self.kc_one_sided += 1,
            }
        }
        for ((&x, &y), (&n1, &n2)) in a.sd.iter().zip(&b.sd).zip(a.kn.iter().zip(&b.kn)).take(nsd) {
            self.kn_diff += usize::from(n1 != n2);
            if x.is_finite() && y.is_finite() {
                self.sd_cmp += 1;
                let abs = (x - y).abs();
                self.sd_max_abs = self.sd_max_abs.max(abs);
                self.sd_over += usize::from(
                    abs > SD_TOL * f64_from_usize(usize::try_from(n1.max(n2)).unwrap_or(0)),
                );
            }
        }
        let price_eq = a.cl.iter().zip(&b.cl).all(|(x, y)| same(*x, *y))
            && a.tr.iter().zip(&b.tr).all(|(x, y)| same(*x, *y));
        self.price_diff += usize::from(!price_eq);
    }

    pub fn merge(&mut self, o: &Acc) {
        self.recs += o.recs;
        self.kc_cmp += o.kc_cmp;
        self.kc_max_abs = self.kc_max_abs.max(o.kc_max_abs);
        self.kc_max_rel = self.kc_max_rel.max(o.kc_max_rel);
        self.kc_over += o.kc_over;
        self.kc_one_sided += o.kc_one_sided;
        self.sd_cmp += o.sd_cmp;
        self.sd_max_abs = self.sd_max_abs.max(o.sd_max_abs);
        self.sd_over += o.sd_over;
        self.kn_diff += o.kn_diff;
        self.price_diff += o.price_diff;
    }

    fn row(&self) -> String {
        format!(
            "{},{},{:.3e},{:.3e},{},{},{},{:.3e},{},{},{}",
            self.recs,
            self.kc_cmp,
            self.kc_max_abs,
            self.kc_max_rel,
            self.kc_over,
            self.kc_one_sided,
            self.sd_cmp,
            self.sd_max_abs,
            self.sd_over,
            self.kn_diff,
            self.price_diff
        )
    }

    const HEAD: &'static str = "recs,kc_cmp,kc_max_abs,kc_max_rel,kc_over,kc_one_sided,sd_cmp,sd_max_abs,sd_over,kn_diff,price_diff";
}

/// What two minute-bar series differ in (the reference is the first).
#[derive(Clone, Debug, Default)]
pub struct BarAcc {
    /// bars known on both sides
    pub cmp: usize,
    pub cb_max_abs: f64,
    pub cb_max_rel: f64,
    pub cb_over: usize,
    /// bars whose valid-second count `n` differs
    pub n_diff: usize,
    pub sd_max_abs: f64,
    pub sd_over: usize,
    /// a bar known on one side only
    pub one_sided: usize,
}

impl BarAcc {
    pub fn add(&mut self, a: &super::regimek::Bar, b: &super::regimek::Bar) {
        match (a.cb.is_finite(), b.cb.is_finite()) {
            (true, true) => {
                self.cmp += 1;
                let abs = (a.cb - b.cb).abs();
                let rel = abs / a.cb.abs().max(f64::MIN_POSITIVE);
                self.cb_max_abs = self.cb_max_abs.max(abs);
                self.cb_max_rel = self.cb_max_rel.max(rel);
                self.cb_over += usize::from(rel > REL_TOL);
                self.n_diff += usize::from(a.n != b.n);
                let dsd = (a.sd - b.sd).abs();
                self.sd_max_abs = self.sd_max_abs.max(dsd);
                self.sd_over += usize::from(dsd > SD_TOL * f64::from(a.n.max(b.n)));
            }
            (false, false) => {}
            _ => self.one_sided += 1,
        }
    }

    pub fn merge(&mut self, o: &BarAcc) {
        self.cmp += o.cmp;
        self.cb_max_abs = self.cb_max_abs.max(o.cb_max_abs);
        self.cb_max_rel = self.cb_max_rel.max(o.cb_max_rel);
        self.cb_over += o.cb_over;
        self.n_diff += o.n_diff;
        self.sd_max_abs = self.sd_max_abs.max(o.sd_max_abs);
        self.sd_over += o.sd_over;
        self.one_sided += o.one_sided;
    }

    fn row(&self) -> String {
        format!(
            "{},{:.3e},{:.3e},{},{},{:.3e},{},{}",
            self.cmp,
            self.cb_max_abs,
            self.cb_max_rel,
            self.cb_over,
            self.n_diff,
            self.sd_max_abs,
            self.sd_over,
            self.one_sided
        )
    }

    const HEAD: &'static str =
        "bars,cb_max_abs,cb_max_rel,cb_over,n_diff,sd_max_abs,sd_over,bars_one_sided";
}

/// The base's own window of one fill group: the grid of the walker's code from `w0` and the records at `instants`. Returns the records and the centre grid `c`.
pub fn window_recs(
    t: &[i64],
    p: &[f64],
    w0: i64,
    ns: usize,
    instants: &[i64],
) -> (Vec<GRec>, Vec<f64>) {
    let (y, c, sg) = base_filter(t, p, w0, ns);
    let recs = chunk_recs(t, p, w0, &y, &c, &sg, instants);
    (recs, c)
}

/// Whether a coin is checked as a position coin or as a control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Pos,
    Ctl,
}

impl Role {
    fn name(self) -> &'static str {
        match self {
            Role::Pos => "pos",
            Role::Ctl => "ctl",
        }
    }
}

/// One fill of EK4: the centre of the base's own window against the stored one.
#[derive(Clone, Debug)]
pub struct Ek4Row {
    pub sym: String,
    pub t_in: i64,
    pub level: f64,
    pub sec: i64,
    /// the `centre` column of the fills file
    pub c_fill: f64,
    /// the base window's centre at the decision second
    pub c_win: f64,
    /// the stored record's centre at the decision second / at the print's gate instant (`NaN` when no record)
    pub c_dec: f64,
    pub c_g: f64,
    /// the base window's record centre at the print's gate instant
    pub c_win_g: f64,
}

fn rel(a: f64, b: f64) -> f64 {
    if a.is_finite() && b.is_finite() {
        (a - b).abs() / a.abs().max(f64::MIN_POSITIVE)
    } else {
        f64::NAN
    }
}

impl Ek4Row {
    fn csv(&self) -> String {
        format!(
            "{},{},{},{},{:.17e},{:.17e},{:.17e},{:.17e},{:.17e},{:.3e},{:.3e},{:.3e}",
            self.sym,
            self.t_in,
            self.level,
            self.sec,
            self.c_fill,
            self.c_win,
            self.c_dec,
            self.c_g,
            self.c_win_g,
            rel(self.c_win, self.c_dec),
            rel(self.c_fill, self.c_dec),
            rel(self.c_win_g, self.c_g)
        )
    }

    const HEAD: &'static str = "sym,t_in,level,sec,c_fill,c_win,c_stored_dec,c_stored_g,c_win_g,rel_win_vs_stored_dec,rel_fill_vs_stored_dec,rel_win_vs_stored_g";
}

/// The result of one coin.
#[derive(Clone, Debug)]
pub struct CoinRep {
    pub sym: String,
    pub role: Role,
    pub instants: usize,
    pub chunked: BuildStats,
    pub cont: BuildStats,
    /// the first day of the continuous chunk
    pub cont_start: Option<i64>,
    /// the rebuilt chunked records against the stored ones (bit equality): pairs, differing
    pub rebuilt_recs: (usize, usize),
    /// the rebuilt chunked bars against the stored ones: bars, differing
    pub rebuilt_bars: (usize, usize),
    /// EK2 records / bars, all and after the first day of the continuous chunk
    pub ek2_recs: Acc,
    pub ek2_recs_late: Acc,
    pub ek2_bars: BarAcc,
    pub ek2_bars_late: BarAcc,
    /// instants with a chunked record only / a continuous record only / neither
    pub only_chunked: usize,
    pub only_cont: usize,
    pub neither: usize,
    /// EK4 records (base window against stored) at the two instants of every fill
    pub ek4: Acc,
    /// the same over every window of the records (the longer ones reach before the base window's start)
    pub ek4_all: Acc,
    pub ek4_rows: Vec<Ek4Row>,
    /// fills with no stored record at their decision instant, fills of a window the tape cannot rebuild
    pub ek4_no_stored: usize,
    pub ek4_no_window: usize,
    /// instants covered by two windows whose records differ
    pub ek4_dup_conflicts: usize,
    pub wall_s: f64,
}

/// The options of the run.
pub struct Opts {
    /// the base fills file of the part
    pub fills: PathBuf,
    /// the stored `k42` / `g42` directory
    pub stored: PathBuf,
    /// the tick store
    pub root: PathBuf,
    pub out: PathBuf,
    /// the position coins (named)
    pub syms: Vec<String>,
    /// the number of control coins drawn from the other coins of the part, and the seed of the draw
    pub controls: usize,
    pub seed: u64,
    /// the months of the stored build (the day range is the stored one)
    pub months: Vec<Month>,
    pub threads: usize,
}

fn stored_bars(dir: &Path, sym: &str) -> Result<Option<KData>> {
    read_k42(&dir.join(format!("{sym}.k42")))
}

fn stored_recs(dir: &Path, sym: &str) -> Result<Option<GStore>> {
    read_g42(&dir.join(format!("{sym}.g42")))
}

/// Checks of one coin: EK2 (the registered chunks, the stored files and one chunk) and EK4 (the base's windows), and the rebuilt files of `store-cont/` and `store-base/`.
fn check_coin(
    o: &Opts,
    sym: &str,
    role: Role,
    rows: &[&FillRow],
    phase: i64,
    d_first: i64,
    d_last: i64,
) -> Result<CoinRep> {
    let t0 = Instant::now();
    let mut tape = CoinTape::new(&o.root, sym);
    let mut ins: BTreeSet<i64> = BTreeSet::new();
    for r in rows {
        ins.insert(r.g_t());
        ins.insert(r.dec_t(phase));
    }
    let instants: Vec<i64> = ins.into_iter().collect();
    let st_k = stored_bars(&o.stored, sym)?;
    let st_g = stored_recs(&o.stored, sym)?;
    // 1. the registered chunks, rebuilt: must be the stored files
    let (kd_ch, recs_ch, bs_ch) = build_coin(&mut tape, d_first, d_last, &instants)?;
    let mut rebuilt_bars = (0usize, 0usize);
    if let Some(sk) = &st_k {
        for (a, b) in kd_ch.bars.iter().zip(&sk.bars) {
            rebuilt_bars.0 += 1;
            let eq = same(a.cb, b.cb) && a.n == b.n && same(a.sd, b.sd);
            rebuilt_bars.1 += usize::from(!eq);
        }
        if kd_ch.bars.len() != sk.bars.len() || kd_ch.p_lo != sk.p_lo {
            rebuilt_bars.1 += 1;
        }
    }
    let mut rebuilt_recs = (0usize, 0usize);
    if let Some(sg) = &st_g {
        for r in &recs_ch {
            if let Some(s) = sg.get(r.t) {
                rebuilt_recs.0 += 1;
                rebuilt_recs.1 += usize::from(!rec_bits_eq(r, s));
            }
        }
    }
    // 2. one chunk
    let mut last_missing = None;
    for d in d_first..=d_last {
        if !tape.slice(d * DAY_MS, (d + 1) * DAY_MS, d * DAY_MS).ok {
            last_missing = Some(d);
        }
    }
    let plan = continuous_plan(d_first, d_last, last_missing);
    let cont_start = plan_start(&plan);
    let (kd_ct, recs_ct, bs_ct) = build_coin_plan(&mut tape, d_first, d_last, &instants, &plan)?;
    let cont_dir = o.out.join("store-cont");
    fs::create_dir_all(&cont_dir)?;
    write_k42(&cont_dir.join(format!("{sym}.k42")), &kd_ct)?;
    write_g42(&cont_dir.join(format!("{sym}.g42")), &recs_ct)?;
    let late_ms = cont_start.map_or(i64::MAX, |d| (d + 1) * DAY_MS);
    let late_bar = cont_start.map_or(usize::MAX, |d| {
        usize::try_from(d + 1 - d_first).unwrap_or(0) * 1440
    });
    let (mut a_all, mut a_late) = (BarAcc::default(), BarAcc::default());
    for (j, (a, b)) in kd_ch.bars.iter().zip(&kd_ct.bars).enumerate() {
        a_all.add(a, b);
        if j >= late_bar {
            a_late.add(a, b);
        }
    }
    let ct_store = GStore::new(recs_ct.clone());
    let ch_store = GStore::new(recs_ch.clone());
    let (mut r_all, mut r_late) = (Acc::default(), Acc::default());
    let (mut only_chunked, mut only_cont, mut neither) = (0usize, 0usize, 0usize);
    for &g in &instants {
        match (ch_store.get(g), ct_store.get(g)) {
            (Some(a), Some(b)) => {
                r_all.add(a, b);
                if g >= late_ms {
                    r_late.add(a, b);
                }
            }
            (Some(_), None) => only_chunked += 1,
            (None, Some(_)) => only_cont += 1,
            (None, None) => neither += 1,
        }
    }
    // 3. the base's own windows
    let mut groups: Vec<(i64, i64)> = rows.iter().map(|r| (i64_from_f64(r.d), r.wend)).collect();
    groups.sort_unstable();
    groups.dedup();
    let mut base_recs: Vec<GRec> = Vec::new();
    let mut ek4_rows: Vec<Ek4Row> = Vec::new();
    let (mut ek4, mut ek4_all) = (Acc::default(), Acc::default());
    let (mut no_stored, mut no_window, mut dups) = (0usize, 0usize, 0usize);
    for (d, wend) in groups {
        let here: Vec<&&FillRow> = rows
            .iter()
            .filter(|r| i64_from_f64(r.d) == d && r.wend == wend)
            .collect();
        let a = d - WARM;
        let sl = tape.slice(a, wend + AFTER, d);
        if !sl.ok || sl.t.len() < 1000 {
            no_window += here.len();
            continue;
        }
        let w0 = a.div_euclid(STEP) * STEP + phase;
        let t_last = sl.t.last().copied().unwrap_or(w0);
        let ns = usize::try_from((t_last - w0).div_euclid(STEP) + 1)
            .with_context(|| format!("{sym} window D {d}: the grid has no seconds"))?;
        let p: Vec<f64> = sl.pe8.iter().map(|&v| f64_from_i64(v) / 1e8).collect();
        let mut wi: BTreeSet<i64> = BTreeSet::new();
        for r in &here {
            wi.insert(r.g_t());
            wi.insert(r.dec_t(phase));
        }
        let wi: Vec<i64> = wi.into_iter().collect();
        let (wrecs, c) = window_recs(&sl.t, &p, w0, ns, &wi);
        let wstore = GStore::new(wrecs.clone());
        for r in &here {
            let (dt, gt) = (r.dec_t(phase), r.g_t());
            let (rd, rg) = (wstore.get(dt), wstore.get(gt));
            let sd = st_g.as_ref().and_then(|s| s.get(dt));
            let sg = st_g.as_ref().and_then(|s| s.get(gt));
            if sd.is_none() {
                no_stored += 1;
            }
            for (w, s) in [(rd, sd), (rg, sg)] {
                if let (Some(w), Some(s)) = (w, s) {
                    ek4.add_n(s, w, 5, 4);
                    ek4_all.add(s, w);
                }
            }
            let at = |x: Option<&GRec>| {
                x.map_or(f64::NAN, |x| x.kc.first().copied().unwrap_or(f64::NAN))
            };
            let c_win = usize::try_from(r.sec)
                .ok()
                .and_then(|s| c.get(s.min(c.len().saturating_sub(1))))
                .copied()
                .unwrap_or(f64::NAN);
            ek4_rows.push(Ek4Row {
                sym: sym.to_string(),
                t_in: r.t_in,
                level: r.level,
                sec: r.sec,
                c_fill: r.centre,
                c_win,
                c_dec: at(sd),
                c_g: at(sg),
                c_win_g: at(rg),
            });
        }
        for r in wrecs {
            match base_recs.iter().find(|x| x.t == r.t) {
                Some(x) if !rec_bits_eq(x, &r) => dups += 1,
                Some(_) => {}
                None => base_recs.push(r),
            }
        }
    }
    let base_dir = o.out.join("store-base");
    fs::create_dir_all(&base_dir)?;
    write_g42(&base_dir.join(format!("{sym}.g42")), &base_recs)?;
    Ok(CoinRep {
        sym: sym.to_string(),
        role,
        instants: instants.len(),
        chunked: bs_ch,
        cont: bs_ct,
        cont_start,
        rebuilt_recs,
        rebuilt_bars,
        ek2_recs: r_all,
        ek2_recs_late: r_late,
        ek2_bars: a_all,
        ek2_bars_late: a_late,
        only_chunked,
        only_cont,
        neither,
        ek4,
        ek4_all,
        ek4_rows,
        ek4_no_stored: no_stored,
        ek4_no_window: no_window,
        ek4_dup_conflicts: dups,
        wall_s: t0.elapsed().as_secs_f64(),
    })
}

/// A seeded draw of `n` names from a sorted list (a linear congruential generator, the Fisher-Yates shuffle).
pub fn draw(mut v: Vec<String>, n: usize, seed: u64) -> Vec<String> {
    let mut s = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    for i in (1..v.len()).rev() {
        s = s
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let j = usize::try_from((s >> 33) % u64::try_from(i + 1).unwrap_or(1)).unwrap_or(0);
        v.swap(i, j);
    }
    v.truncate(n);
    v.sort();
    v
}

/// What `run` returns.
pub struct Summary {
    pub reps: Vec<CoinRep>,
    pub text: String,
    pub wall_s: f64,
}

fn total(reps: &[CoinRep], pick: impl Fn(&CoinRep) -> &Acc) -> Acc {
    let mut a = Acc::default();
    for r in reps {
        a.merge(pick(r));
    }
    a
}

fn total_bars(reps: &[CoinRep], pick: impl Fn(&CoinRep) -> &BarAcc) -> BarAcc {
    let mut a = BarAcc::default();
    for r in reps {
        a.merge(pick(r));
    }
    a
}

/// The text of the summary: the numbers of EK2 and EK4 per role and over all checked coins.
pub fn summary_text(reps: &[CoinRep]) -> String {
    let mut s = String::new();
    for (name, sel) in [
        ("all", None),
        ("pos", Some(Role::Pos)),
        ("ctl", Some(Role::Ctl)),
    ] {
        let v: Vec<CoinRep> = reps
            .iter()
            .filter(|r| match sel {
                Some(x) => x == r.role,
                None => true,
            })
            .cloned()
            .collect();
        let cont_ok = v.iter().filter(|r| r.cont_start.is_some()).count();
        let late = total(&v, |r| &r.ek2_recs_late);
        let all = total(&v, |r| &r.ek2_recs);
        let bl = total_bars(&v, |r| &r.ek2_bars_late);
        let ba = total_bars(&v, |r| &r.ek2_bars);
        let e4 = total(&v, |r| &r.ek4);
        let e4a = total(&v, |r| &r.ek4_all);
        let fills: usize = v.iter().map(|r| r.ek4_rows.len()).sum();
        let (mut m_fill, mut m_win, mut over_win, mut over_fill) = (0.0f64, 0.0f64, 0usize, 0usize);
        let (mut abs_win, mut abs_fill) = (0.0f64, 0.0f64);
        for r in v.iter().flat_map(|r| &r.ek4_rows) {
            let (a, b) = (rel(r.c_win, r.c_dec), rel(r.c_fill, r.c_dec));
            if a.is_finite() {
                m_win = m_win.max(a);
                over_win += usize::from(a > REL_TOL);
                abs_win = abs_win.max((r.c_win - r.c_dec).abs());
            }
            if b.is_finite() {
                m_fill = m_fill.max(b);
                over_fill += usize::from(b > REL_TOL);
                abs_fill = abs_fill.max((r.c_fill - r.c_dec).abs());
            }
        }
        let _ = writeln!(
            s,
            "[{name}] coins {}, continuous chunk built {cont_ok}, instants {}; rebuilt chunked = stored: records {} of {} differ, bars {} of {} differ",
            v.len(),
            v.iter().map(|r| r.instants).sum::<usize>(),
            v.iter().map(|r| r.rebuilt_recs.1).sum::<usize>(),
            v.iter().map(|r| r.rebuilt_recs.0).sum::<usize>(),
            v.iter().map(|r| r.rebuilt_bars.1).sum::<usize>(),
            v.iter().map(|r| r.rebuilt_bars.0).sum::<usize>(),
        );
        let _ = writeln!(
            s,
            "[{name}] EK2 records (after the first day of the continuous chunk): {} pairs, centre pairs {}, max |dc| {:.3e}, max |dc|/c {:.3e}, over {REL_TOL:.0e}: {}; sd pairs {}, max |d sd| {:.3e}, over {SD_TOL:.0e}·n: {}; windows with a different n: {}; price part differs: {}",
            late.recs, late.kc_cmp, late.kc_max_abs, late.kc_max_rel, late.kc_over, late.sd_cmp, late.sd_max_abs, late.sd_over, late.kn_diff, late.price_diff
        );
        let _ = writeln!(
            s,
            "[{name}] EK2 records (all): {} pairs, max |dc|/c {:.3e}, over: {}, sd over: {}, n differs: {}; only chunked {}, only continuous {}, neither {}",
            all.recs, all.kc_max_rel, all.kc_over, all.sd_over, all.kn_diff,
            v.iter().map(|r| r.only_chunked).sum::<usize>(),
            v.iter().map(|r| r.only_cont).sum::<usize>(),
            v.iter().map(|r| r.neither).sum::<usize>(),
        );
        let _ = writeln!(
            s,
            "[{name}] EK2 bars (after the first day): {} bars, max |dcb| {:.3e}, max |dcb|/cb {:.3e}, over: {}, n differs: {} ({:.4} %), max |d sd| {:.3e}, sd over: {}; all bars: {} compared, n differs {}, one-sided {}",
            bl.cmp, bl.cb_max_abs, bl.cb_max_rel, bl.cb_over, bl.n_diff,
            100.0 * f64_from_usize(bl.n_diff) / f64_from_usize(bl.cmp.max(1)),
            bl.sd_max_abs, bl.sd_over, ba.cmp, ba.n_diff, ba.one_sided
        );
        let _ = writeln!(
            s,
            "[{name}] EK4 fills {fills}, records compared {} (two instants a fill), windows up to 30 minutes (what the FS cells read): centre pairs {}, max |dc| {:.3e}, max |dc|/c {:.3e}, over {REL_TOL:.0e}: {}; one-sided centres {}; sd over: {}; n differs: {}; no stored record at the decision instant: {}, no window: {}, dup conflicts: {}",
            e4.recs, e4.kc_cmp, e4.kc_max_abs, e4.kc_max_rel, e4.kc_over, e4.kc_one_sided, e4.sd_over, e4.kn_diff,
            v.iter().map(|r| r.ek4_no_stored).sum::<usize>(),
            v.iter().map(|r| r.ek4_no_window).sum::<usize>(),
            v.iter().map(|r| r.ek4_dup_conflicts).sum::<usize>(),
        );
        let _ = writeln!(
            s,
            "[{name}] EK4 every window (the 60 / 120 / 240-minute ones reach back to the base window's first minutes, where its filter has not converged): centre pairs {}, max |dc|/c {:.3e}, over: {}; one-sided centres {}; sd over: {}; n differs: {}",
            e4a.kc_cmp, e4a.kc_max_rel, e4a.kc_over, e4a.kc_one_sided, e4a.sd_over, e4a.kn_diff
        );
        let _ = writeln!(
            s,
            "[{name}] EK4 decision second: base window vs stored max |dc| {abs_win:.3e} (rel {m_win:.3e}, over {over_win}); fills-file `centre` vs stored max |dc| {abs_fill:.3e} (rel {m_fill:.3e}, over {over_fill})"
        );
    }
    s
}

fn write_tables(o: &Opts, reps: &[CoinRep]) -> Result<()> {
    let mut a = format!(
        "sym,role,instants,chunks,chunks_unknown,cont_start_day,cont_unknown_chunks,rebuilt_recs_pairs,rebuilt_recs_differ,rebuilt_bars,rebuilt_bars_differ,only_chunked,only_cont,neither,late_{},late_{},wall_s\n",
        Acc::HEAD.replace(',', ",late_"),
        BarAcc::HEAD.replace(',', ",latebar_")
    );
    let mut b = format!("{}\n", Ek4Row::HEAD);
    for r in reps {
        let _ = writeln!(
            a,
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.1}",
            r.sym,
            r.role.name(),
            r.instants,
            r.chunked.chunks,
            r.chunked.chunks_unknown,
            r.cont_start.map_or(-1, |d| d),
            r.cont.chunks_unknown,
            r.rebuilt_recs.0,
            r.rebuilt_recs.1,
            r.rebuilt_bars.0,
            r.rebuilt_bars.1,
            r.only_chunked,
            r.only_cont,
            r.neither,
            r.ek2_recs_late.row(),
            r.ek2_bars_late.row(),
            r.wall_s
        );
        for x in &r.ek4_rows {
            let _ = writeln!(b, "{}", x.csv());
        }
    }
    fs::write(o.out.join("ek2.csv"), a)?;
    fs::write(o.out.join("ek4.csv"), b)?;
    Ok(())
}

/// Run both checks on the position coins and the drawn controls; write `ek2.csv`, `ek4.csv`, `summary.txt`, `coins.txt`, `store-cont/`, `store-base/`.
pub fn run(o: &Opts) -> Result<Summary> {
    let t0 = Instant::now();
    if o.months.is_empty() {
        bail!("no --month given: the day range must be the stored one");
    }
    let (d_first, d_last) = day_range(&o.months)?;
    if d_first < DAY0 || d_last > DAY1 {
        bail!("days {d_first} .. {d_last} are outside the tape window");
    }
    let (rows, phase) = read_rows(&o.fills)?;
    fs::create_dir_all(&o.out)?;
    let all: BTreeSet<String> = rows.iter().map(|r| r.sym.clone()).collect();
    for s in &o.syms {
        if !all.contains(s) {
            bail!("coin {s} has no fill in {}", o.fills.display());
        }
    }
    let pool: Vec<String> = all
        .iter()
        .filter(|s| !o.syms.contains(s) && o.stored.join(format!("{s}.g42")).exists())
        .cloned()
        .collect();
    let controls = draw(pool.clone(), o.controls, o.seed);
    let mut jobs: Vec<(String, Role)> = o.syms.iter().map(|s| (s.clone(), Role::Pos)).collect();
    jobs.extend(controls.iter().map(|s| (s.clone(), Role::Ctl)));
    let mut cl = String::new();
    for (s, r) in &jobs {
        let _ = writeln!(cl, "{s}\t{}", r.name());
    }
    let _ = writeln!(
        cl,
        "# pool of controls: {} coins of the part with a stored g42; draw of {} with seed {}",
        pool.len(),
        o.controls,
        o.seed
    );
    fs::write(o.out.join("coins.txt"), cl)?;
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, CoinRep)>> = Mutex::new(Vec::new());
    let err: Mutex<Option<anyhow::Error>> = Mutex::new(None);
    std::thread::scope(|sc| {
        for _ in 0..o.threads.max(1) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some((sym, role)) = jobs.get(i) else {
                    break;
                };
                let mine: Vec<&FillRow> = rows.iter().filter(|r| &r.sym == sym).collect();
                match check_coin(o, sym, *role, &mine, phase, d_first, d_last) {
                    Ok(r) => {
                        if let Ok(mut g) = done.lock() {
                            g.push((i, r));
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
    let reps: Vec<CoinRep> = v.into_iter().map(|x| x.1).collect();
    write_tables(o, &reps)?;
    let mut text = summary_text(&reps);
    let _ = writeln!(
        text,
        "windows of the centre in the stored records: {KWS:?} minutes; stored days {d_first} .. {d_last}; wall {:.1} s",
        t0.elapsed().as_secs_f64()
    );
    fs::write(o.out.join("summary.txt"), &text)?;
    Ok(Summary {
        reps,
        text,
        wall_s: t0.elapsed().as_secs_f64(),
    })
}
