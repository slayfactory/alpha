//! The reading. Pass 1 (rows where 0.95 and more of today's weight is on tape): the index rebuilt from the trades up to stamp - L, the L that fits.
//! Pass 2: the next row foretold from the venues' trades known at stamp - A (less the way of the news D), each venue alone, the sum, the median, the
//! 5 % rule; the clock of each venue; the cap's catch-up beside; who leads (`leaders.rs`). "The last row's moment" = its stamp - L of pass 1.

use super::leaders::{self, Lead};
use super::{Args, Source, FUT, GATE, HOUR_MS, KUCOIN};
use alpha::wickentry::tape::{CoinTape, ROOT};
use anyhow::{anyhow, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const LS: [i64; 20] = [
    -200, -100, 0, 100, 200, 300, 500, 750, 1000, 1250, 1500, 1750, 2000, 2250, 2500, 2750, 3000,
    3500, 4000, 5000,
];
/// ms before the stamp of the newest trade used. A row matches trades of 1.75 s before its stamp (pass 1), so the values above it are "the row's own data".
const AS: [i64; 11] = [2250, 2000, 1750, 1500, 1250, 950, 500, 250, 100, 50, 0];
const DS: [i64; 4] = [0, 5, 50, 100];
const METHODS: [&str; 5] = [
    "sum of the covered, the rest stands",
    "sum of the covered, renormed",
    "median of the covered",
    "5 % rule on the covered",
    "the same renormed with our futures",
];
const VENUES: [&str; 8] = [
    "binance_spot",
    "okx_spot",
    "bybit_spot",
    "bitget_spot",
    "kraken_spot",
    GATE,
    KUCOIN,
    FUT,
];
const MOMENTUM: usize = 13;
/// The spot sum (the rest stands) on the rows where our futures are heard too, beside them alone; and every tape, the rest standing.
const SAME: usize = 14;
const ALL_TAPES: usize = 15;
const NM: usize = 16;
const COHORTS: [&str; 5] = [
    "all rows",
    "spot share under 0.3",
    "spot share 0.3 - 0.6",
    "spot share over 0.6",
    "after a quiet row (last move under 0.1 %)",
];
const REBUILD: [&str; 7] = [
    "weighted sum",
    "plain median",
    "5 % rule, held at 1.05 / 0.95",
    "5 % rule, weight zero",
    "weighted sum of 1-s time means",
    "weighted sum of 2-s time means",
    "weighted sum of 3-s time means",
];
const NR: usize = REBUILD.len();
const SILENT_MS: i64 = 10_000;
/// Today's weight on tape from which a row is rebuilt.
const WHOLE: f64 = 0.95;
/// The series of one source: (venue's trade ms, price in the index's unit).
pub(crate) type Series = Vec<(i64, f64)>;

pub(crate) struct Src {
    pub(crate) venue: String,
    pub(crate) weight: f64,
    pub(crate) px: Series,
    pub(crate) had: BTreeSet<i64>,
    /// a cross pair: a second tape of its venue
    pub(crate) cross: bool,
}

/// (coin, coin-hours, with 0.95 on tape, sum of spot shares, sum of shares with our futures).
type Share = (String, usize, usize, f64, f64);
/// What a pass does with one coin: its tapes and its rows.
type Each<'a> = dyn Fn(&str, &[Src], &[(i64, f64, f64)]) -> Result<()> + Sync + 'a;

fn at(px: &Series, t: i64) -> Option<(f64, i64)> {
    let k = px.partition_point(|x| x.0 <= t);
    k.checked_sub(1).map(|k| (px[k].1, t - px[k].0))
}

/// The last price at `t` of a source heard in the last 10 s.
pub(crate) fn live(px: &Series, t: i64) -> Option<f64> {
    at(px, t).filter(|x| x.1 <= SILENT_MS).map(|x| x.0)
}

/// The mean price of the `ms` before `t`, by time.
fn twap(px: &Series, t: i64, ms: i64) -> Option<f64> {
    live(px, t)?;
    let from = t - ms;
    let mut k = px.partition_point(|x| x.0 <= from);
    let mut last = if k > 0 { px[k - 1].1 } else { px.first()?.1 };
    let (mut tl, mut sum) = (from, 0.0);
    while k < px.len() && px[k].0 <= t {
        sum += last * (px[k].0 - tl) as f64;
        tl = px[k].0;
        last = px[k].1;
        k += 1;
    }
    Some((sum + last * (t - tl) as f64) / ms as f64)
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

fn wsum(q: &[(usize, f64, f64)]) -> f64 {
    let (s, w) = q
        .iter()
        .fold((0.0, 0.0), |a, x| (a.0 + x.1 * x.2, a.1 + x.1));
    s / w
}

/// The exchange's rule as written, on (source, weight, price): more than one source over 5 % from the median of all = the median; else a source over
/// 5 % is held at 5 % (or has no weight, `zero`) until it is back within 3 %. `held` is the state between rows.
fn rule(q: &[(usize, f64, f64)], held: &mut u32, zero: bool) -> f64 {
    let m = median(&mut q.iter().map(|x| x.2).collect::<Vec<_>>());
    if q.iter().filter(|x| (x.2 / m - 1.0).abs() > 0.05).count() > 1 {
        return m;
    }
    let (mut s, mut w) = (0.0, 0.0);
    for &(k, weight, p) in q {
        let dev = p / m - 1.0;
        let bit = 1u32 << (k.min(31));
        if dev.abs() > 0.05 {
            *held |= bit;
        } else if dev.abs() <= 0.03 {
            *held &= !bit;
        }
        let (p, weight) = if *held & bit == 0 {
            (p, weight)
        } else if zero {
            (p, 0.0)
        } else {
            (m * (1.0 + 0.05 * dev.signum()), weight)
        };
        s += weight * p;
        w += weight;
    }
    if w > 0.0 {
        s / w
    } else {
        m
    }
}

#[derive(Clone, Copy)]
struct Hist {
    n: u64,
    sum: f64,
    /// errors under 0.001 % / 0.01 %
    exact: [u64; 2],
    bin: [u32; 140],
}

impl Default for Hist {
    fn default() -> Self {
        Hist {
            n: 0,
            sum: 0.0,
            exact: [0; 2],
            bin: [0; 140],
        }
    }
}

impl Hist {
    /// `e` in %; bins of 1/20 of a decade from 1e-5 %.
    fn add(&mut self, e: f64) {
        self.n += 1;
        self.sum += e.min(100.0);
        self.exact[0] += u64::from(e < 0.001);
        self.exact[1] += u64::from(e < 0.01);
        let b = ((e.max(1e-5).log10() + 5.0) * 20.0) as usize;
        self.bin[b.min(139)] += 1;
    }

    fn join(&mut self, o: &Hist) {
        self.n += o.n;
        self.sum += o.sum;
        self.exact[0] += o.exact[0];
        self.exact[1] += o.exact[1];
        for (a, b) in self.bin.iter_mut().zip(o.bin) {
            *a += b;
        }
    }

    fn q(&self, p: f64) -> f64 {
        let want = (self.n as f64 * p) as u64;
        let mut seen = 0;
        for (k, &c) in self.bin.iter().enumerate() {
            seen += u64::from(c);
            if seen > want {
                return 10f64.powf((k as f64 + 0.5) / 20.0 - 5.0);
            }
        }
        f64::NAN
    }
}

/// (sum of errors, sum of the rows' moves).
#[derive(Clone, Copy, Default)]
struct Skill(f64, f64);

impl Skill {
    fn add(&mut self, f: f64, idx: f64, prev: f64) {
        self.0 += (f - idx).abs() / prev;
        self.1 += (idx - prev).abs() / prev;
    }

    fn join(&mut self, o: Skill) {
        self.0 += o.0;
        self.1 += o.1;
    }

    fn get(self) -> f64 {
        1.0 - self.0 / self.1
    }
}

/// The rows that moved 0.3 % (or 1 %) and more.
#[derive(Clone, Copy, Default)]
struct Big {
    n: u64,
    right: u64,
    silent: u64,
    skill: Skill,
}

#[derive(Clone, Copy, Default)]
struct Told {
    n: u64,
    skill: Skill,
    big: [Big; 2],
    /// forecasts of 0.3 % and more; the row moved 0.3 % and more that way; the row moved that way at all
    said: u64,
    said_hit: u64,
    said_way: u64,
}

impl Told {
    fn add(&mut self, f: f64, idx: f64, prev: f64) {
        self.n += 1;
        self.skill.add(f, idx, prev);
        let (a, g) = (idx / prev - 1.0, f / prev - 1.0);
        for (k, least) in [0.003, 0.01].into_iter().enumerate() {
            if a.abs() >= least {
                let b = &mut self.big[k];
                b.n += 1;
                b.right += u64::from(g.abs() > 1e-9 && g * a > 0.0);
                b.silent += u64::from(g.abs() <= 1e-9);
                b.skill.add(f, idx, prev);
            }
        }
        if g.abs() >= 0.003 {
            self.said += 1;
            self.said_hit += u64::from(g * a > 0.0 && a.abs() >= 0.003);
            self.said_way += u64::from(g * a > 0.0);
        }
    }

    fn join(&mut self, o: &Told) {
        self.n += o.n;
        self.skill.join(o.skill);
        for (a, b) in self.big.iter_mut().zip(o.big) {
            a.n += b.n;
            a.right += b.right;
            a.silent += b.silent;
            a.skill.join(b.skill);
        }
        self.said += o.said;
        self.said_hit += o.said_hit;
        self.said_way += o.said_way;
    }
}

/// Pass 1.
#[derive(Default)]
struct Fit {
    /// [method][L][all, moving, calm] level errors
    level: Vec<Hist>,
    /// [method][L][all, moving] skill of the step
    step: Vec<Skill>,
    /// (month, L) of the weighted sum and of the rule: level errors and the step
    month: BTreeMap<(String, usize, usize), (Hist, Skill)>,
    /// (coin, L) of the weighted sum
    coin: BTreeMap<(String, usize), (Hist, Skill, Skill)>,
}

impl Fit {
    fn new() -> Fit {
        Fit {
            level: vec![Hist::default(); NR * LS.len() * 4],
            step: vec![Skill::default(); NR * LS.len() * 3],
            ..Default::default()
        }
    }

    fn join(&mut self, o: Fit) {
        for (a, b) in self.level.iter_mut().zip(&o.level) {
            a.join(b);
        }
        for (a, b) in self.step.iter_mut().zip(&o.step) {
            a.join(*b);
        }
        for (k, v) in o.month {
            let e = self.month.entry(k).or_default();
            e.0.join(&v.0);
            e.1.join(v.1);
        }
        for (k, v) in o.coin {
            let e = self.coin.entry(k).or_default();
            e.0.join(&v.0);
            e.1.join(v.1);
            e.2.join(v.2);
        }
    }
}

/// Pass 2.
struct Fore {
    /// [method][A][D][cohort]
    told: Vec<Told>,
    /// (venue, L): the venue alone moved to the moment stamp - L: all rows, rows of 0.3 % and more
    alone: BTreeMap<(usize, usize), (Skill, Skill)>,
    /// (venue, L): the whole sum with this venue alone at stamp - L, the others at the fitted L
    shift: BTreeMap<(usize, usize), (Skill, Skill)>,
    leads: Vec<Lead>,
    /// the cap's catch-up: rows foretold, the mark went that way, the index 0.3 % and more that way, the index that way; per A the sum at D = 0
    cap: [u64; 4],
    cap_spot: [[u64; 4]; AS.len()],
    /// scored rows with an index move of 0.3 % and more; of them foretold by the cap the right way
    cover: [u64; 2],
    /// rows of 1 % and more with the most weight on tape, by hand
    hand: Vec<(f64, String, String)>,
    scored: u64,
}

impl Fore {
    fn new() -> Fore {
        Fore {
            told: vec![Told::default(); NM * AS.len() * DS.len() * COHORTS.len()],
            alone: Default::default(),
            shift: Default::default(),
            leads: Vec::new(),
            cap: [0; 4],
            cap_spot: [[0; 4]; AS.len()],
            cover: [0; 2],
            hand: Vec::new(),
            scored: 0,
        }
    }

    fn join(&mut self, o: Fore) {
        for (a, b) in self.told.iter_mut().zip(&o.told) {
            a.join(b);
        }
        for (k, v) in o.alone {
            let e = self.alone.entry(k).or_default();
            e.0.join(v.0);
            e.1.join(v.1);
        }
        for (k, v) in o.shift {
            let e = self.shift.entry(k).or_default();
            e.0.join(v.0);
            e.1.join(v.1);
        }
        self.leads.extend(o.leads);
        for k in 0..4 {
            self.cap[k] += o.cap[k];
            for a in 0..AS.len() {
                self.cap_spot[a][k] += o.cap_spot[a][k];
            }
        }
        self.cover[0] += o.cover[0];
        self.cover[1] += o.cover[1];
        self.hand.extend(o.hand);
        self.scored += o.scored;
    }
}

fn key(m: usize, a: usize, d: usize, c: usize) -> usize {
    ((m * AS.len() + a) * DS.len() + d) * COHORTS.len() + c
}

pub(crate) fn tape(a: &Args, venue: &str, vsym: &str) -> (Series, BTreeSet<i64>) {
    let dir = a.tape.join(venue);
    let had = std::fs::read_to_string(dir.join(format!("{vsym}.hours")))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.parse().ok())
        .collect();
    let px = std::fs::read(dir.join(format!("{vsym}.bin")))
        .unwrap_or_default()
        .chunks_exact(16)
        .map(|r| {
            let b = |k: usize| r[k..k + 8].try_into().unwrap_or_default();
            (i64::from_le_bytes(b(0)), f64::from_le_bytes(b(8)))
        })
        .collect();
    (px, had)
}

/// A cross source: the main pair times (or over) the leg's last price, at every change of either while the main pair is heard.
fn cross(main: &Series, leg: &Series, op: char) -> Series {
    let (mut i, mut j) = (0, 0);
    let mut out = Series::new();
    while i < main.len() || j < leg.len() {
        let t = if j >= leg.len() || (i < main.len() && main[i].0 <= leg[j].0) {
            i += 1;
            main[i - 1].0
        } else {
            j += 1;
            leg[j - 1].0
        };
        if i > 0 && j > 0 && t - main[i - 1].0 <= SILENT_MS && t - leg[j - 1].0 <= HOUR_MS {
            let (pa, pb) = (main[i - 1].1, leg[j - 1].1);
            out.push((t, if op == '*' { pa * pb } else { pa / pb }));
        }
    }
    out
}

/// The sources of a coin with their tapes in the index's unit. A source whose price is not the index's is dropped and named.
pub(crate) fn load(
    a: &Args,
    coin: &str,
    list: &[Source],
    hours: &[i64],
    rows: &[(i64, f64, f64)],
    notes: &Mutex<Vec<String>>,
) -> Vec<Src> {
    let mut out = Vec::new();
    for s in list {
        if s.venue == "-" {
            continue;
        }
        let (mut px, had) = if s.venue == FUT {
            let mut tape = CoinTape::with_last_day(ROOT, &s.vsym, 20_815);
            let (mut px, mut had) = (Series::new(), BTreeSet::new());
            for &h in hours {
                let slice = tape.slice(h * HOUR_MS - 60_000, (h + 1) * HOUR_MS, h * HOUR_MS);
                if slice.ok && !slice.t.is_empty() {
                    had.insert(h);
                    for (t, p) in slice.t.iter().zip(&slice.pe8) {
                        let p = *p as f64 / 1e8;
                        if px.last().is_none_or(|&(lt, lp)| {
                            *t >= lt && (lp.to_bits() != p.to_bits() || *t - lt >= 100)
                        }) {
                            px.push((*t, p));
                        }
                    }
                }
            }
            (px, had)
        } else {
            let (mut px, mut had) = tape(a, &s.venue, &s.vsym);
            if let Some((op, leg)) = &s.leg {
                let (other, h2) = tape(a, &s.venue, leg);
                px = cross(&px, &other, *op);
                had = had.intersection(&h2).copied().collect();
            }
            (px, had)
        };
        // the unit: the median of venue price x mult against the index at every 97th row
        let mut ratio: Vec<f64> = rows
            .iter()
            .step_by(97)
            .filter_map(|r| live(&px, r.0 - 300).map(|p| p * s.mult * 1e8 / r.2))
            .collect();
        if ratio.len() < 3 {
            continue;
        }
        let m = median(&mut ratio);
        let ten = 10f64.powf(m.log10().round());
        let unit = if (m - 1.0).abs() < 0.2 {
            1.0
        } else if (m / ten - 1.0).abs() < 0.05 {
            ten
        } else {
            if let Ok(mut n) = notes.lock() {
                n.push(format!(
                    "dropped {coin} {} {}: price / index {m:.3}",
                    s.venue, s.vsym
                ));
            }
            continue;
        };
        if (unit - 1.0).abs() > f64::EPSILON {
            if let Ok(mut n) = notes.lock() {
                n.push(format!("unit {coin} {} {}: / {unit}", s.venue, s.vsym));
            }
        }
        for x in &mut px {
            x.1 *= s.mult * 1e8 / unit;
        }
        out.push(Src {
            venue: s.venue.clone(),
            weight: s.weight,
            px,
            had,
            cross: s.leg.is_some(),
        });
    }
    out
}

/// A scored row: the printed row and the one before (its stamp, mark, index) and the index before that.
pub(crate) struct Row {
    pub(crate) t: i64,
    pub(crate) mark: f64,
    pub(crate) idx: f64,
    pub(crate) pt: i64,
    pub(crate) pmark: f64,
    pub(crate) pidx: f64,
    ppidx: f64,
    /// the cap's catch-up foretells this mark row by 0.3 % and more the way of the capped row
    cap: f64,
}

/// The rows of one hour from its 60th second, each with its neighbour before; the catch-up as `told.rs` of the critic has it.
pub(crate) fn rows_of(all: &[(i64, f64, f64)], h: i64) -> Vec<Row> {
    let from = all.partition_point(|x| x.0 < h * HOUR_MS);
    let to = all.partition_point(|x| x.0 < (h + 1) * HOUR_MS);
    let mut out = Vec::new();
    let mut ratio = 0.0;
    for j in from.max(2)..to {
        let (pp, p, x) = (all[j - 2], all[j - 1], all[j]);
        let moved = x.1 / p.1 - 1.0;
        let capped = (moved.abs() * 100.0 - 3.0).abs() < 0.005;
        if x.0 - p.0 > 1500 || ((x.1 / x.2 - 1.0).abs() > 0.15 && !capped) {
            ratio = x.1 / x.2;
            continue;
        }
        let f = if ratio > 0.0 {
            (p.2 * ratio).max(p.1 * 0.97).min(p.1 * 1.03) / p.1 - 1.0
        } else {
            0.0
        };
        if !capped {
            ratio = x.1 / x.2;
        }
        let before = p.1 / pp.1 - 1.0;
        let on = (before.abs() * 100.0 - 3.0).abs() < 0.005 && f * before > 0.0 && f.abs() >= 0.003;
        if x.0 >= h * HOUR_MS + 60_000 && x.0 - p.0 >= 500 && p.0 - pp.0 <= 1500 {
            out.push(Row {
                t: x.0,
                mark: x.1,
                idx: x.2,
                pt: p.0,
                pmark: p.1,
                pidx: p.2,
                ppidx: pp.2,
                cap: if on { f } else { 0.0 },
            });
        }
    }
    out
}

/// (source, weight, price) of the sources heard at `t`.
fn heard(src: &[Src], present: &[usize], t: i64, q: &mut Vec<(usize, f64, f64)>) {
    q.clear();
    q.extend(
        present
            .iter()
            .filter_map(|&k| live(&src[k].px, t).map(|p| (k, src[k].weight, p))),
    );
}

fn pass1(coin: &str, src: &[Src], hours: &[i64], all: &[(i64, f64, f64)], fit: &mut Fit) {
    let mut q = Vec::new();
    for &h in hours {
        let present: Vec<usize> = (0..src.len())
            .filter(|&k| src[k].had.contains(&h))
            .collect();
        if present.iter().map(|&k| src[k].weight).sum::<f64>() < WHOLE {
            continue;
        }
        let month = chrono::DateTime::from_timestamp_millis(h * HOUR_MS)
            .map(|d| d.format("%Y-%m").to_string())
            .unwrap_or_default();
        let mut held = [[0u32; 2]; LS.len()];
        let mut prev = [(0i64, [f64::NAN; NR]); LS.len()];
        for r in rows_of(all, h) {
            let move_abs = (r.idx / r.pidx - 1.0).abs();
            for (l, &lag) in LS.iter().enumerate() {
                let value = |t: i64, held: &mut [u32; 2], q: &mut Vec<(usize, f64, f64)>| {
                    heard(src, &present, t, q);
                    if q.is_empty() {
                        return [f64::NAN; NR];
                    }
                    let tw = [1000, 2000, 3000].map(|ms| {
                        let x: Vec<(usize, f64, f64)> = q
                            .iter()
                            .filter_map(|x| twap(&src[x.0].px, t, ms).map(|p| (x.0, x.1, p)))
                            .collect();
                        wsum(&x)
                    });
                    [
                        wsum(q),
                        median(&mut q.iter().map(|x| x.2).collect::<Vec<_>>()),
                        rule(q, &mut held[0], false),
                        rule(q, &mut held[1], true),
                        tw[0],
                        tw[1],
                        tw[2],
                    ]
                };
                let before = if prev[l].0 == r.pt {
                    prev[l].1
                } else {
                    value(r.pt - lag, &mut held[l].clone(), &mut q)
                };
                let now = value(r.t - lag, &mut held[l], &mut q);
                prev[l] = (r.t, now);
                for m in 0..NR {
                    if !now[m].is_finite() {
                        continue;
                    }
                    let e = (now[m] / r.idx - 1.0).abs() * 100.0;
                    let base = (m * LS.len() + l) * 4;
                    fit.level[base].add(e);
                    if move_abs >= 0.003 {
                        fit.level[base + 1].add(e);
                    } else if move_abs < 0.0005 {
                        fit.level[base + 2].add(e);
                    }
                    let f = if before[m].is_finite() {
                        r.pidx * now[m] / before[m]
                    } else {
                        r.pidx
                    };
                    if move_abs >= 0.01 {
                        fit.level[base + 3].add(e);
                    }
                    let s = (m * LS.len() + l) * 3;
                    fit.step[s].add(f, r.idx, r.pidx);
                    if move_abs >= 0.003 {
                        fit.step[s + 1].add(f, r.idx, r.pidx);
                    }
                    if move_abs >= 0.01 {
                        fit.step[s + 2].add(f, r.idx, r.pidx);
                    }
                    if m == 0 || m == 2 || m == 4 {
                        let e2 = fit.month.entry((month.clone(), m, l)).or_default();
                        e2.0.add(e);
                        e2.1.add(f, r.idx, r.pidx);
                    }
                    if m == 0 {
                        let c = fit.coin.entry((coin.to_string(), l)).or_default();
                        c.0.add(e);
                        c.1.add(f, r.idx, r.pidx);
                        if move_abs >= 0.003 {
                            c.2.add(f, r.idx, r.pidx);
                        }
                    }
                }
            }
        }
    }
}

fn venue_no(v: &str) -> Option<usize> {
    VENUES.iter().position(|x| *x == v)
}

/// The sources of a hand row, one line each.
fn hand(coin: &str, src: &[Src], present: &[usize], list: &[Source], r: &Row, l: i64) -> String {
    let t = chrono::DateTime::from_timestamp_millis(r.t)
        .map(|d| d.format("%Y-%m-%d %H:%M:%S UTC").to_string())
        .unwrap_or_default();
    let mut s = format!("### {coin}, row {t} (stamp {})\n\nindex {} -> {} ({:+.2} %); mark {} -> {} ({:+.2} %); moment of a row = stamp - {l} ms\n\n| source | weight today | price at the last row's moment | at this row's moment | move % | its last trade, ms before | price at stamp - 1000 |\n|---|---|---|---|---|---|---|\n", r.t, r.pidx / 1e8, r.idx / 1e8, (r.idx / r.pidx - 1.0) * 100.0, r.pmark / 1e8, r.mark / 1e8, (r.mark / r.pmark - 1.0) * 100.0);
    for &k in present {
        let x = &src[k];
        let (Some(a), Some(b)) = (at(&x.px, r.pt - l), at(&x.px, r.t - l)) else {
            continue;
        };
        let half = at(&x.px, r.t - 1000).map_or(f64::NAN, |v| v.0 / 1e8);
        s.push_str(&format!(
            "| {} | {:.3} | {:.8} | {:.8} | {:+.2} | {} | {half:.8} |\n",
            x.venue,
            x.weight,
            a.0 / 1e8,
            b.0 / 1e8,
            (b.0 / a.0 - 1.0) * 100.0,
            b.1
        ));
    }
    s.push_str(&format!(
        "\nindex {:.8}; weighted sum of the last prices at stamp -",
        r.idx / 1e8
    ));
    for ms in [3000, 2500, 2000, 1750, 1500, 1250, 1000, 750, 500, 0] {
        let q: Vec<(usize, f64, f64)> = present
            .iter()
            .filter_map(|&k| live(&src[k].px, r.t - ms).map(|p| (k, src[k].weight, p)))
            .collect();
        if !q.is_empty() {
            s.push_str(&format!(" {ms}: {:.8} |", wsum(&q) / 1e8));
        }
    }
    s.push_str(&format!(
        "\nno tape: {}\n",
        list.iter()
            .filter(|x| x.venue == "-")
            .map(|x| format!("{} {:.3}", x.name, x.weight))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    s
}

#[allow(
    clippy::too_many_arguments,
    reason = "one coin of the second pass: its tapes, hours and rows, the fitted lag and the table it fills, each from another place of the one caller"
)]
fn pass2(
    coin: &str,
    src: &[Src],
    list: &[Source],
    hours: &[i64],
    all: &[(i64, f64, f64)],
    lag: i64,
    turn: &leaders::Turnover,
    out: &mut Fore,
) {
    let (mut q, mut qb) = (Vec::new(), Vec::new());
    let spot_of = |present: &[usize]| {
        present
            .iter()
            .copied()
            .filter(|&k| src[k].venue != FUT)
            .collect::<Vec<_>>()
    };
    // who leads: the spot venues of this coin had in half of its hours and more
    let core: Vec<usize> = (0..src.len())
        .filter(|&k| {
            src[k].venue != FUT
                && hours.iter().filter(|h| src[k].had.contains(h)).count() * 2 >= hours.len()
        })
        .collect();
    let mut lead = Lead::new(
        coin,
        core.iter()
            .map(|&k| (src[k].venue.clone(), src[k].cross))
            .collect(),
        lag,
    );
    let mut best_hand: Option<(f64, String)> = None;
    for &h in hours {
        let present: Vec<usize> = (0..src.len())
            .filter(|&k| src[k].had.contains(&h))
            .collect();
        let spot = spot_of(&present);
        if spot.is_empty() {
            continue;
        }
        let share: f64 = spot.iter().map(|&k| src[k].weight).sum();
        let whole: f64 = present.iter().map(|&k| src[k].weight).sum();
        let by_share = if share < 0.3 {
            1
        } else if share <= 0.6 {
            2
        } else {
            3
        };
        let core_here = core.len() >= 2 && core.iter().all(|k| present.contains(k));
        for r in rows_of(all, h) {
            out.scored += 1;
            let a_idx = r.idx / r.pidx - 1.0;
            let quiet = (r.pidx / r.ppidx - 1.0).abs() < 0.001;
            let big = a_idx.abs() >= 0.003;
            let cohorts = [Some(0), Some(by_share), quiet.then_some(4)];
            let note = |out: &mut Fore, m: usize, ak: usize, dk: usize, f: f64| {
                for c in cohorts.into_iter().flatten() {
                    out.told[key(m, ak, dk, c)].add(f, r.idx, r.pidx);
                }
            };
            let momentum = r.pidx + (r.pidx - r.ppidx);
            let base = r.pt - lag;
            if r.cap != 0.0 {
                out.cap[0] += 1;
                out.cap[1] += u64::from((r.mark / r.pmark - 1.0) * r.cap > 0.0);
                out.cap[2] += u64::from(a_idx * r.cap > 0.0 && big);
                out.cap[3] += u64::from(a_idx * r.cap > 0.0);
            }
            if big {
                out.cover[0] += 1;
                out.cover[1] += u64::from(a_idx * r.cap > 0.0);
            }
            for (ak, &ahead) in AS.iter().enumerate() {
                for (dk, &late) in DS.iter().enumerate() {
                    note(out, MOMENTUM, ak, dk, momentum);
                    let known = (r.t - ahead - late).max(base);
                    heard(src, &present, base, &mut qb);
                    // (source, weight, move since the last row's moment, price then, price now)
                    q.clear();
                    for &(k, w, p0) in &qb {
                        let p1 = if known > base {
                            live(&src[k].px, known).unwrap_or(p0)
                        } else {
                            p0
                        };
                        q.push((k, w, p1 / p0 - 1.0, p0, p1));
                    }
                    let only: Vec<_> = q
                        .iter()
                        .filter(|x| src[x.0].venue != FUT)
                        .copied()
                        .collect();
                    if only.is_empty() {
                        continue;
                    }
                    let (mut sum, mut weight) = (0.0, 0.0);
                    for x in &only {
                        sum += x.1 * x.2;
                        weight += x.1;
                    }
                    note(out, 0, ak, dk, r.pidx * (1.0 + sum));
                    note(out, 1, ak, dk, r.pidx * (1.0 + sum / weight));
                    note(
                        out,
                        2,
                        ak,
                        dk,
                        r.pidx * (1.0 + median(&mut only.iter().map(|x| x.2).collect::<Vec<_>>())),
                    );
                    let p0: Vec<_> = only.iter().map(|x| (x.0, x.1, x.3)).collect();
                    let p1: Vec<_> = only.iter().map(|x| (x.0, x.1, x.4)).collect();
                    note(
                        out,
                        3,
                        ak,
                        dk,
                        r.pidx * rule(&p1, &mut 0, false) / rule(&p0, &mut 0, false),
                    );
                    let (s2, w2) = q
                        .iter()
                        .fold((0.0, 0.0), |a, x| (a.0 + x.1 * x.2, a.1 + x.1));
                    note(out, 4, ak, dk, r.pidx * (1.0 + s2 / w2));
                    note(out, ALL_TAPES, ak, dk, r.pidx * (1.0 + s2));
                    if q.len() > only.len() {
                        note(out, SAME, ak, dk, r.pidx * (1.0 + sum));
                    }
                    for x in &q {
                        if let Some(v) = venue_no(&src[x.0].venue) {
                            note(out, 5 + v, ak, dk, r.pidx * (1.0 + x.2));
                        }
                    }
                    if r.cap != 0.0 && dk == 0 {
                        let g = sum / weight;
                        let c = &mut out.cap_spot[ak];
                        c[0] += 1;
                        c[1] += u64::from((r.mark / r.pmark - 1.0) * g > 0.0);
                        c[2] += u64::from(a_idx * g > 0.0 && big);
                        c[3] += u64::from(a_idx * g > 0.0);
                    }
                }
            }
            // each venue alone by the moment of its price: its clock against the index's
            for (l, &at_l) in LS.iter().enumerate() {
                for &k in &present {
                    let (Some(v), Some(p0), Some(p1)) = (
                        venue_no(&src[k].venue),
                        live(&src[k].px, r.pt - at_l),
                        live(&src[k].px, r.t - at_l),
                    ) else {
                        continue;
                    };
                    let e = out.alone.entry((v, l)).or_default();
                    e.0.add(r.pidx * p1 / p0, r.idx, r.pidx);
                    if big {
                        e.1.add(r.pidx * p1 / p0, r.idx, r.pidx);
                    }
                }
            }
            if whole >= WHOLE {
                heard(src, &present, r.pt - lag, &mut qb);
                let now: Vec<(usize, f64, f64)> = present
                    .iter()
                    .filter_map(|&k| live(&src[k].px, r.t - lag).map(|p| (k, src[k].weight, p)))
                    .collect();
                for &k in &present {
                    let v = venue_no(&src[k].venue).unwrap_or(VENUES.len());
                    for (l, &at_l) in LS.iter().enumerate() {
                        let moved = |base: &[(usize, f64, f64)], t: i64| {
                            let mut x = base.to_vec();
                            for e in &mut x {
                                if e.0 == k {
                                    e.2 = live(&src[k].px, t).unwrap_or(e.2);
                                }
                            }
                            x
                        };
                        if qb.is_empty() || now.is_empty() {
                            continue;
                        }
                        let f = r.pidx * wsum(&moved(&now, r.t - at_l))
                            / wsum(&moved(&qb, r.pt - at_l));
                        let e = out.shift.entry((v, l)).or_default();
                        e.0.add(f, r.idx, r.pidx);
                        if big {
                            e.1.add(f, r.idx, r.pidx);
                        }
                    }
                }
            }
            if core_here {
                lead.row(
                    &src.iter().map(|s| &s.px).collect::<Vec<_>>(),
                    &core,
                    &core.iter().map(|&k| src[k].weight).collect::<Vec<_>>(),
                    r.t,
                    base,
                    r.idx,
                    r.pidx,
                );
            }
            if a_idx.abs() >= 0.01 && best_hand.as_ref().is_none_or(|b| whole > b.0) {
                best_hand = Some((whole, hand(coin, src, &present, list, &r, lag)));
            }
        }
    }
    if let Some((w, text)) = best_hand {
        out.hand.push((w, coin.to_string(), text));
    }
    if lead.n > 0 {
        lead.turnover(turn, list, hours);
        out.leads.push(lead);
    }
}

fn told_line(t: &Told) -> String {
    let p = |a: u64, b: u64| {
        if b == 0 {
            "-".to_string()
        } else {
            format!("{:.0}", 100.0 * a as f64 / b as f64)
        }
    };
    format!(
        "{}\t{:.3}\t{}\t{:.3}\t{}\t{}\t{}\t{:.3}\t{}\t{}\t{}\t{}",
        t.n,
        t.skill.get(),
        t.big[0].n,
        t.big[0].skill.get(),
        p(t.big[0].right, t.big[0].n),
        p(t.big[0].silent, t.big[0].n),
        t.big[1].n,
        t.big[1].skill.get(),
        p(t.big[1].right, t.big[1].n),
        t.said,
        p(t.said_hit, t.said),
        p(t.said_way, t.said),
    )
}

pub fn run(a: &Args) -> Result<()> {
    let start = std::time::Instant::now();
    let sources = super::sources(a)?;
    let hours = super::hours(a)?;
    let turn = leaders::turnover(a)?;
    let coins: Vec<&String> = hours.keys().collect();
    let notes: Mutex<Vec<String>> = Default::default();
    let fit: Mutex<Fit> = Mutex::new(Fit::new());
    let share: Mutex<Vec<Share>> = Default::default();
    let each = |f: &Each<'_>| -> Result<()> {
        let next = AtomicUsize::new(0);
        std::thread::scope(|sc| {
            let hs: Vec<_> = (0..a.threads)
                .map(|_| {
                    sc.spawn(|| -> Result<()> {
                        while let Some(coin) = coins.get(next.fetch_add(1, Ordering::Relaxed)) {
                            let all = super::mark_rows(a, coin);
                            let src = load(
                                a,
                                coin,
                                &sources[coin.as_str()],
                                &hours[coin.as_str()],
                                &all,
                                &notes,
                            );
                            f(coin, &src, &all)?;
                        }
                        Ok(())
                    })
                })
                .collect();
            hs.into_iter()
                .try_for_each(|h| h.join().map_err(|_| anyhow!("a thread died"))?)
        })
    };
    each(&|coin, src, all| {
        let mut mine = Fit::new();
        pass1(coin, src, &hours[coin], all, &mut mine);
        let (mut n, mut whole, mut s, mut sf) = (0usize, 0usize, 0.0, 0.0);
        for &h in &hours[coin] {
            let w: f64 = src
                .iter()
                .filter(|x| x.had.contains(&h))
                .map(|x| x.weight)
                .sum();
            s += src
                .iter()
                .filter(|x| x.venue != FUT && x.had.contains(&h))
                .map(|x| x.weight)
                .sum::<f64>();
            sf += w;
            n += 1;
            whole += usize::from(w >= WHOLE);
        }
        share
            .lock()
            .map_err(|_| anyhow!("lock"))?
            .push((coin.into(), n, whole, s, sf));
        fit.lock().map_err(|_| anyhow!("lock"))?.join(mine);
        Ok(())
    })?;
    let fit = fit.into_inner().map_err(|_| anyhow!("lock"))?;
    let out = a
        .work
        .join(a.lag.map_or_else(|| "out".into(), |l| format!("out-{l}")));
    std::fs::create_dir_all(&out)?;

    // step 2
    let mut t = String::from("method\tL ms\trows\terror % p50\tp90\tmean\texact <0.001 %, share\t<0.01 %\tmoving rows: p50\tp90\tcalm rows: p50\tp90\tstep skill\tstep skill, moving rows\trows 1 %+\terror % p50 there\tstep skill there\n");
    let mut best = (f64::MIN, 0usize, 0usize);
    for (m, name) in REBUILD.iter().enumerate() {
        for (l, lag) in LS.iter().enumerate() {
            let b = (m * LS.len() + l) * 4;
            let s = (m * LS.len() + l) * 3;
            let (all, mv, calm) = (&fit.level[b], &fit.level[b + 1], &fit.level[b + 2]);
            let skill = fit.step[s].get();
            // the forecasts read last prices: their moment is the one of the weighted sum of last prices
            if m == 0 && skill > best.0 {
                best = (skill, m, l);
            }
            t.push_str(&format!("{name}\t{lag}\t{}\t{:.4}\t{:.4}\t{:.4}\t{:.3}\t{:.3}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{skill:.3}\t{:.3}\t{}\t{:.4}\t{:.3}\n", all.n, all.q(0.5), all.q(0.9), all.sum / all.n as f64, all.exact[0] as f64 / all.n as f64, all.exact[1] as f64 / all.n as f64, mv.q(0.5), mv.q(0.9), calm.q(0.5), calm.q(0.9), fit.step[s + 1].get(), fit.level[b + 3].n, fit.level[b + 3].q(0.5), fit.step[s + 2].get()));
        }
    }
    std::fs::write(out.join("rebuild.tsv"), t)?;
    let lag = a.lag.unwrap_or(LS[best.2]);
    let mut t = String::from("month\tmethod\tL ms\trows\terror % p50\tp90\tstep skill\n");
    for ((month, m, l), v) in &fit.month {
        t.push_str(&format!(
            "{month}\t{}\t{}\t{}\t{:.4}\t{:.4}\t{:.3}\n",
            REBUILD[*m],
            LS[*l],
            v.0.n,
            v.0.q(0.5),
            v.0.q(0.9),
            v.1.get()
        ));
    }
    std::fs::write(out.join("rebuild-month.tsv"), t)?;
    let mut t = String::from("coin\trows\terror % p50 at the fitted L\tp90\tstep skill\tmoving rows\tbest L of the coin\tits skill\n");
    let names: BTreeSet<&String> = fit.coin.keys().map(|k| &k.0).collect();
    for c in &names {
        let v = &fit.coin[&((*c).clone(), best.2)];
        let own = (0..LS.len())
            .filter_map(|l| fit.coin.get(&((*c).clone(), l)).map(|v| (v.1.get(), LS[l])))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap_or((f64::NAN, 0));
        t.push_str(&format!(
            "{c}\t{}\t{:.4}\t{:.4}\t{:.3}\t{:.3}\t{}\t{:.3}\n",
            v.0.n,
            v.0.q(0.5),
            v.0.q(0.9),
            v.1.get(),
            v.2.get(),
            own.1,
            own.0
        ));
    }
    std::fs::write(out.join("rebuild-coins.tsv"), t)?;
    eprintln!(
        "pass 1: {} s; fitted L {lag} ms ({}, step skill {:.3})",
        start.elapsed().as_secs(),
        REBUILD[best.1],
        best.0
    );

    // steps 3, 4, 6
    let fore: Mutex<Fore> = Mutex::new(Fore::new());
    notes.lock().map_err(|_| anyhow!("lock"))?.clear();
    each(&|coin, src, all| {
        let mut mine = Fore::new();
        pass2(
            coin,
            src,
            &sources[coin],
            &hours[coin],
            all,
            lag,
            &turn,
            &mut mine,
        );
        fore.lock().map_err(|_| anyhow!("lock"))?.join(mine);
        Ok(())
    })?;
    let mut fore = fore.into_inner().map_err(|_| anyhow!("lock"))?;
    let mut t = String::from("method\tahead ms\tlate ms\tcohort\trows\tskill\trows 0.3 %+\tskill there\tright way of 100\tsilent of 100\trows 1 %+\tskill there\tright way of 100\tsaid 0.3 %+\tof them the row 0.3 %+ that way, of 100\tthat way at all, of 100\n");
    let name = |m: usize| {
        if m < 5 {
            METHODS[m].to_string()
        } else if m == SAME {
            "spot sum, the rest stands, rows with our futures heard".into()
        } else if m == ALL_TAPES {
            "every tape with our futures, the rest stands".into()
        } else if m == MOMENTUM {
            "control: the last index move repeated".into()
        } else {
            format!("alone {}", VENUES[m - 5])
        }
    };
    for m in 0..NM {
        for (ak, ahead) in AS.iter().enumerate() {
            for (dk, late) in DS.iter().enumerate() {
                for (c, cohort) in COHORTS.iter().enumerate() {
                    let v = &fore.told[key(m, ak, dk, c)];
                    if v.n > 0 {
                        t.push_str(&format!(
                            "{}\t{ahead}\t{late}\t{cohort}\t{}\n",
                            name(m),
                            told_line(v)
                        ));
                    }
                }
            }
        }
    }
    std::fs::write(out.join("foretell.tsv"), t)?;
    let vn = |v: usize| VENUES.get(v).copied().unwrap_or("-");
    let mut t = String::from("what\tvenue\tL ms\tstep skill\tstep skill, rows 0.3 %+\n");
    for (what, map) in [
        ("venue alone", &fore.alone),
        ("sum, this venue's clock moved", &fore.shift),
    ] {
        for ((v, l), s) in map {
            t.push_str(&format!(
                "{what}\t{}\t{}\t{:.4}\t{:.4}\n",
                vn(*v),
                LS[*l],
                s.0.get(),
                s.1.get()
            ));
        }
    }
    std::fs::write(out.join("clock.tsv"), t)?;
    let mut t = format!("rows scored {}\nrows with an index move of 0.3 % and more {}; foretold by the cap's catch-up the right way {}\nthe catch-up's rows (0.3 % and more, on) {}: mark that way {}, index 0.3 %+ that way {}, index that way {}\nthe spot sum (renormed) on the same rows, by ms ahead: rows, mark that way, index 0.3 %+ that way, index that way\n", fore.scored, fore.cover[0], fore.cover[1], fore.cap[0], fore.cap[1], fore.cap[2], fore.cap[3]);
    for (ak, c) in fore.cap_spot.iter().enumerate() {
        t.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\n",
            AS[ak], c[0], c[1], c[2], c[3]
        ));
    }
    std::fs::write(out.join("cap.txt"), t)?;
    leaders::write(&out, &mut fore.leads)?;
    fore.hand
        .sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let text: String = fore
        .hand
        .iter()
        .take(3)
        .map(|h| format!("{}\n", h.2))
        .collect();
    std::fs::write(out.join("hand.md"), text)?;
    let mut sh = share.into_inner().map_err(|_| anyhow!("lock"))?;
    sh.sort_by(|a, b| a.0.cmp(&b.0));
    let mut t = String::from("coin\tcoin-hours\twith 0.95 of weight on tape\tmean spot share\tmean share with our futures\n");
    for (c, n, w, s, sf) in &sh {
        t.push_str(&format!(
            "{c}\t{n}\t{w}\t{:.3}\t{:.3}\n",
            s / *n as f64,
            sf / *n as f64
        ));
    }
    std::fs::write(out.join("share.tsv"), t)?;
    let mut n = notes.into_inner().map_err(|_| anyhow!("lock"))?;
    n.sort();
    std::fs::write(out.join("notes.txt"), n.join("\n") + "\n")?;
    let total: usize = sh.iter().map(|x| x.1).sum();
    let summary = format!(
        "read: {} s\ncoins {}, coin-hours {total}, with 0.95+ on tape {} ({} coins: {:?})\nmean spot share {:.3}, with our futures {:.3}\nfitted L {lag} ms: {}, step skill {:.3}\nrows scored {}\n",
        start.elapsed().as_secs(),
        sh.len(),
        sh.iter().map(|x| x.2).sum::<usize>(),
        sh.iter().filter(|x| x.2 > 0).count(),
        sh.iter().filter(|x| x.2 > 0).map(|x| x.0.as_str()).collect::<Vec<_>>(),
        sh.iter().map(|x| x.3).sum::<f64>() / total as f64,
        sh.iter().map(|x| x.4).sum::<f64>() / total as f64,
        REBUILD[best.1],
        best.0,
        fore.scored,
    );
    std::fs::write(out.join("summary.txt"), &summary)?;
    print!("{summary}");
    Ok(())
}
