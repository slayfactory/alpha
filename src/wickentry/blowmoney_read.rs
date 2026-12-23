//! PS-1511 part A with R joined: does the money of the blow (F) add to the book (D)? Lots of the base, our own side's price, R = 5 $,
//! 3-day blocks drawn with replacement. R is the one of `book recheck`; the gate is that D alone gives the stored row of `thin.tsv`.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use anyhow::{ensure, Context, Result};

use super::{lg, quantile, Args, Blow, Lot, BASE, DEEP, FINE, GRIDS};
use crate::wickentry::book::read::drawdown_of;
use crate::wickentry::book::tsv;
use crate::wickentry::retune::natr::Rng;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize};
use crate::wickwalk::tape::DAY_MS;

/// 1 Oct 2026 as an epoch day, the days and the 3-day blocks of the period
const FIRST_DAY: i64 = 20_727;
const DAYS: usize = 79;
const BLOCKS: usize = 27;
/// 1 Nov 2026, ms
const NOV_MS: i64 = 1_793_491_200_000;
const DEPOSIT: f64 = 500.0;
const R_USD: f64 = 5.0;
/// the day-$ borders of the bands a lot without a book is charged by
const BANDS: [f64; 4] = [5e6, 20e6, 70e6, 850e6];
const DRAWS: usize = 4_000;
const SEED: u64 = 1125;
/// over this share of lots without a mark the test is not read
const MAX_UNKNOWN: f64 = 0.15;

/// One row of `walk.tsv` of a lot of the base.
struct Part {
    lot: usize,
    pos: u32,
    p_in: f64,
    t_out: i64,
    size: f64,
    model: f64,
    walked: Option<f64>,
    real_px: Option<f64>,
    own_px: Option<f64>,
}

/// A position: its lot, its size, net in bps at our own side's price and at the model.
#[derive(Clone, Copy, Debug)]
struct Held {
    lot: usize,
    t_out: i64,
    size: f64,
    own_bps: f64,
    model_bps: f64,
}

#[derive(Clone, Debug)]
struct Row {
    coin: String,
    phase: u32,
    sd: i64,
    t_in: i64,
    t_out: i64,
    size: f64,
    usd: f64,
    r: f64,
    r_model: f64,
    block: usize,
    day: i64,
    blow: usize,
    f: f64,
    d: f64,
    d5: f64,
    w: f64,
    v: f64,
    one: f64,
    fine: bool,
    deep: bool,
    /// the filter of the stored row of `thin.tsv`: book, day $, step, listing date
    gate: bool,
}

fn read_walk(path: &Path, lots: &[Lot], drop: &str) -> Result<Vec<Part>> {
    let at_lot: HashMap<(u32, &str, &str, i64, i64), usize> = lots
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let k = (
                l.phase,
                l.job.as_str(),
                l.key.coin.as_str(),
                l.key.sd,
                l.t_gone,
            );
            (k, i)
        })
        .collect();
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "cell",
            "phase",
            "job",
            "coin",
            "sd",
            "t_in_ms",
            "p_in",
            "t_out_ms",
            "notional_usd",
            "status",
            "pos",
        ],
    )?;
    let px = tsv::places(&head, ["real_px", "real_net_bps", "net_bps", "own_px"])?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [cell, phase, job, coin, sd, t_in, p_in, t_out, size, status, pos] =
            tsv::fields(&line, &at)?;
        if tsv::parse::<u32>(cell)? != BASE || coin == drop {
            continue;
        }
        let k = (
            tsv::parse(phase)?,
            job,
            coin,
            tsv::parse(sd)?,
            tsv::parse(t_in)?,
        );
        let lot = *at_lot
            .get(&k)
            .with_context(|| format!("a walk row without a filled order: {line}"))?;
        let [real_px, real, model, own] = tsv::fields(&line, &px)?;
        let of = |s: &str| s.parse::<f64>().ok();
        let model: f64 = tsv::parse(model)?;
        let walked = match status {
            "walked" => of(real),
            // a resting exit: the model price is the price
            "maker" | "zero_leg" => Some(model),
            _ => None,
        };
        out.push(Part {
            lot,
            pos: tsv::parse(pos)?,
            p_in: tsv::parse(p_in)?,
            t_out: tsv::parse(t_out)?,
            size: tsv::parse(size)?,
            model,
            walked,
            real_px: of(real_px),
            own_px: of(own),
        });
    }
    Ok(out)
}

fn band_of(usd: f64) -> usize {
    if usd.is_nan() {
        BANDS.len() + 1
    } else {
        BANDS.iter().take_while(|&&hi| usd >= hi).count()
    }
}

fn worst_quarter(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len().div_ceil(4);
    mean(v.get(v.len() - n..).unwrap_or(&[]))
}

/// The positions: a part without a book is charged the worst quarter of model less walk of its day-$ band, the parts add up.
fn positions(parts: &[Part], lots: &[Lot], vol: &[f64]) -> Vec<Held> {
    let mut gaps: HashMap<usize, Vec<f64>> = HashMap::new();
    let mut every = Vec::new();
    for p in parts {
        if let Some(w) = p.walked {
            let v = vol.get(p.lot).copied().unwrap_or(f64::NAN);
            gaps.entry(band_of(v)).or_default().push(p.model - w);
            every.push(p.model - w);
        }
    }
    let any = worst_quarter(every);
    let gaps: HashMap<usize, f64> = gaps
        .into_iter()
        .map(|(b, v)| (b, worst_quarter(v)))
        .collect();
    let mut by: BTreeMap<(usize, u32), Held> = BTreeMap::new();
    for p in parts {
        let v = vol.get(p.lot).copied().unwrap_or(f64::NAN);
        let last = p
            .walked
            .unwrap_or_else(|| p.model - gaps.get(&band_of(v)).copied().unwrap_or(any));
        let sd = lots.get(p.lot).map_or(0, |l| l.key.sd);
        let shift = match (p.own_px, p.real_px, p.walked) {
            (Some(x), Some(used), Some(_)) => f64_from_i64(sd) * (x - used) / p.p_in * 1e4,
            _ => 0.0,
        };
        let new = Held {
            lot: p.lot,
            t_out: p.t_out,
            size: p.size,
            own_bps: last + shift,
            model_bps: p.model,
        };
        by.entry((p.lot, p.pos))
            .and_modify(|a| {
                let size = a.size + new.size;
                a.own_bps = (a.own_bps * a.size + new.own_bps * new.size) / size;
                a.model_bps = (a.model_bps * a.size + new.model_bps * new.size) / size;
                a.size = size;
                a.t_out = a.t_out.max(new.t_out);
            })
            .or_insert(new);
    }
    by.into_values().collect()
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / f64_from_usize(v.len())
}

/// (block, x with the constant first, y)
type Obs = (usize, Vec<f64>, f64);

/// Least squares with a weight a block (`xx b = xy` by elimination with pivots).
fn ols(obs: &[Obs], weight: &[f64]) -> Option<Vec<f64>> {
    let k = obs.first()?.1.len();
    let mut a = vec![vec![0.0; k + 1]; k];
    for (block, x, y) in obs {
        let w = weight.get(*block).copied().unwrap_or(0.0);
        for (row, &xi) in a.iter_mut().zip(x) {
            for (c, &xj) in row.iter_mut().zip(x.iter().chain([y])) {
                *c += w * xi * xj;
            }
        }
    }
    for col in 0..k {
        let pivot = (col..k).max_by(|&i, &j| {
            let at = |r: usize| a.get(r).and_then(|v| v.get(col)).map_or(0.0, |v| v.abs());
            at(i).total_cmp(&at(j))
        })?;
        a.swap(col, pivot);
        let row = a.get(col)?.clone();
        let lead = *row.get(col)?;
        if lead.abs() < 1e-12 {
            return None;
        }
        for (i, other) in a.iter_mut().enumerate() {
            if i == col {
                continue;
            }
            let times = other.get(col).copied().unwrap_or(0.0) / lead;
            for (c, &v) in other.iter_mut().zip(&row) {
                *c -= times * v;
            }
        }
    }
    a.iter()
        .enumerate()
        .map(|(i, row)| Some(row.get(k)? / row.get(i)?))
        .collect()
}

/// The blocks' weights of every draw, the same for every slope (as `book recheck` draws them).
fn draws() -> Vec<[f64; BLOCKS]> {
    let mut rng = Rng(SEED);
    (0..DRAWS)
        .map(|_| {
            let mut w = [0.0; BLOCKS];
            for _ in 0..BLOCKS {
                if let Some(x) = w.get_mut(rng.below(BLOCKS)) {
                    *x += 1.0;
                }
            }
            w
        })
        .collect()
}

/// A figure with its band.
#[derive(Clone, Copy, Debug)]
struct Fit {
    value: f64,
    lo: f64,
    hi: f64,
    se28: f64,
    lots: f64,
}

/// (2.5 %, 97.5 %, 2.8 SE) of the finite values.
fn spread(mut v: Vec<f64>) -> (f64, f64, f64) {
    v.retain(|x| x.is_finite());
    v.sort_by(f64::total_cmp);
    let m = mean(&v);
    let se = (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / f64_from_usize(v.len())).sqrt();
    (quantile(&v, 0.025), quantile(&v, 0.975), 2.8 * se)
}

type X<'a> = &'a dyn Fn(&Row) -> Vec<f64>;

fn obs_of(rows: &[&Row], x: X<'_>, y: &dyn Fn(&Row) -> f64) -> Vec<Obs> {
    rows.iter()
        .map(|r| {
            let mut v = vec![1.0];
            v.extend(x(r));
            (r.block, v, y(r))
        })
        .collect()
}

/// The coefficient `at` (1 = the first of `x`) at the point and in every draw.
fn coef(obs: &[Obs], at: usize, weights: &[[f64; BLOCKS]]) -> (f64, Vec<f64>) {
    let get = |w: &[f64]| {
        ols(obs, w)
            .and_then(|b| b.get(at).copied())
            .unwrap_or(f64::NAN)
    };
    (
        get(&[1.0; BLOCKS]),
        weights.iter().map(|w| get(w)).collect(),
    )
}

struct Read {
    weights: Vec<[f64; BLOCKS]>,
    out: String,
}

impl Read {
    fn put(&mut self, part: &str, f: Fit, note: &str) {
        let n = |x: f64| {
            if x.is_finite() {
                format!("{x:.4}")
            } else {
                "-".to_string()
            }
        };
        // writing to a String cannot fail
        let _ = writeln!(
            self.out,
            "{part}\t{}\t{}\t{}\t{}\t{}\t{note}",
            n(f.lots),
            n(f.value),
            n(f.lo),
            n(f.hi),
            n(f.se28)
        );
    }

    fn fit_y(&self, rows: &[&Row], at: usize, x: X<'_>, y: &dyn Fn(&Row) -> f64) -> Fit {
        let lots = f64_from_usize(rows.len()) / GRIDS;
        let (value, all) = coef(&obs_of(rows, x, y), at, &self.weights);
        let (lo, hi, se28) = spread(all);
        Fit {
            value,
            lo,
            hi,
            se28,
            lots,
        }
    }

    fn slope(&mut self, part: &str, rows: &[&Row], at: usize, x: X<'_>, note: &str) -> Fit {
        let f = self.fit_y(rows, at, x, &|r| r.r);
        self.put(part, f, note);
        f
    }

    /// The mean R of the rows with its band, $ and drawdown on one 500 $ deposit a grid.
    fn level(&mut self, part: &str, rows: &[&Row]) {
        let mut blocks = vec![(0.0, 0.0); BLOCKS];
        for r in rows {
            if let Some(b) = blocks.get_mut(r.block) {
                b.0 += r.r;
                b.1 += 1.0;
            }
        }
        let of = |w: &[f64; BLOCKS]| {
            let (s, n) = blocks
                .iter()
                .zip(w)
                .fold((0.0, 0.0), |a, (b, w)| (a.0 + w * b.0, a.1 + w * b.1));
            s / n
        };
        let (lo, hi, se28) = spread(self.weights.iter().map(of).collect());
        let f = Fit {
            value: of(&[1.0; BLOCKS]),
            lo,
            hi,
            se28,
            lots: f64_from_usize(rows.len()) / GRIDS,
        };
        let held = grant(rows);
        let usd = held.iter().map(|r| r.usd).sum::<f64>() / GRIDS;
        let mut by: BTreeMap<u32, Vec<(i64, f64)>> = BTreeMap::new();
        for r in &held {
            by.entry(r.phase).or_default().push((r.t_out, r.usd));
        }
        let dd: Vec<f64> = by.values_mut().map(|x| drawdown_of(x).0).collect();
        let note = format!(
            "mean R; on 500 $: {:.0} lots, {usd:.0} $, drawdown {:.0} $",
            f64_from_usize(held.len()) / GRIDS,
            mean(&dd)
        );
        self.put(part, f, &note);
    }
}

/// One 500 $ deposit a grid, first come first served.
fn grant<'a>(rows: &[&'a Row]) -> Vec<&'a Row> {
    let mut by: Vec<&Row> = rows.to_vec();
    by.sort_by(|a, b| (a.phase, a.t_in, &a.coin).cmp(&(b.phase, b.t_in, &b.coin)));
    let mut out = Vec::new();
    let mut held: Vec<(i64, f64)> = Vec::new();
    let mut phase = None;
    for r in by {
        if phase != Some(r.phase) {
            held.clear();
            phase = Some(r.phase);
        }
        held.retain(|h| h.0 > r.t_in);
        if held.iter().map(|h| h.1).sum::<f64>() + r.size <= DEPOSIT + 1e-9 {
            held.push((r.t_out, r.size));
            out.push(r);
        }
    }
    out
}

/// The values of the blows moved among the blows of the same day.
fn shuffled(days: &[i64], rng: &mut Rng) -> Vec<usize> {
    let mut by: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for (i, d) in days.iter().enumerate() {
        by.entry(*d).or_default().push(i);
    }
    let mut out: Vec<usize> = (0..days.len()).collect();
    for units in by.values() {
        let mut from = units.clone();
        for i in (1..from.len()).rev() {
            from.swap(i, rng.below(i + 1));
        }
        for (&to, &f) in units.iter().zip(&from) {
            if let Some(x) = out.get_mut(to) {
                *x = f;
            }
        }
    }
    out
}

/// The slope of F beside D with the marks of whole blows moved within the day: F alone, or F and D together (the same as R moved).
fn shuffles(rows: &[&Row], both: bool) -> Vec<f64> {
    let mut unit: BTreeMap<usize, usize> = BTreeMap::new();
    let (mut days, mut marks) = (Vec::new(), Vec::new());
    let of: Vec<usize> = rows
        .iter()
        .map(|r| {
            *unit.entry(r.blow).or_insert_with(|| {
                days.push(r.day);
                marks.push((r.f, r.d));
                days.len() - 1
            })
        })
        .collect();
    let mut obs = obs_of(rows, &|r| vec![r.f, r.d], &|r| r.r);
    let mut rng = Rng(SEED);
    (0..DRAWS)
        .filter_map(|_| {
            let from = shuffled(&days, &mut rng);
            for (o, &u) in obs.iter_mut().zip(&of) {
                let new = from.get(u).and_then(|&i| marks.get(i));
                if let (Some(&(f, d)), [_, x, y]) = (new, o.1.as_mut_slice()) {
                    *x = f;
                    if both {
                        *y = d;
                    }
                }
            }
            ols(&obs, &[1.0; BLOCKS]).and_then(|b| b.get(1).copied())
        })
        .collect()
}

/// The stored row of `thin.tsv`: the base's slope of R on D alone.
fn stored_gate(path: &Path) -> Result<[f64; 4]> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["part", "lots", "value", "lo", "hi"])?;
    for line in lines {
        let line = line?;
        let [part, lots, value, lo, hi] = tsv::fields(&line, &at)?;
        if part == "base: S without the volume anywhere: the $ alone" {
            return Ok([
                tsv::parse(lots)?,
                tsv::parse(value)?,
                tsv::parse(lo)?,
                tsv::parse(hi)?,
            ]);
        }
    }
    anyhow::bail!("no stored row in {}", path.display())
}

/// What the join needs beside the lots and blows.
pub(super) struct Inputs<'a> {
    pub lots: &'a [Lot],
    pub blows: &'a [Blow],
    /// the blow of every lot
    pub of: &'a [usize],
    /// D of the book 5 s before, by blow
    pub d5: &'a [f64],
    /// a step of the day before or of the day, by blow
    pub step_any: &'a [bool],
}

fn rows(args: &Args, inp: &Inputs<'_>) -> Result<Vec<Row>> {
    let walk = args.walk.as_ref().context("--walk")?;
    let ages = args.ages.as_ref().context("--ages")?;
    let ages: HashMap<String, i64> = serde_json::from_str(
        &std::fs::read_to_string(ages).with_context(|| ages.display().to_string())?,
    )?;
    let parts = read_walk(walk, inp.lots, &args.drop)?;
    let vol: Vec<f64> = inp
        .of
        .iter()
        .map(|&b| inp.blows.get(b).map_or(f64::NAN, |b| b.day_usd))
        .collect();
    let held = positions(&parts, inp.lots, &vol);
    let with: BTreeSet<usize> = held.iter().map(|h| h.lot).collect();
    ensure!(
        with.len() == inp.lots.len() && held.len() == inp.lots.len(),
        "{} filled orders, {} positions on {} of them",
        inp.lots.len(),
        held.len(),
        with.len()
    );
    held.iter()
        .map(|h| {
            let l = inp.lots.get(h.lot).context("no lot")?;
            let i = *inp.of.get(h.lot).context("no blow of a lot")?;
            let b = inp.blows.get(i).context("no blow")?;
            let day = l.t_gone.div_euclid(DAY_MS);
            let at = usize::try_from(day - FIRST_DAY).unwrap_or(0).min(DAYS - 1);
            let usd = h.own_bps * h.size * 1e-4;
            Ok(Row {
                coin: l.key.coin.clone(),
                phase: l.phase,
                sd: l.key.sd,
                t_in: l.t_gone,
                t_out: h.t_out,
                size: h.size,
                usd,
                r: usd / R_USD,
                r_model: h.model_bps * h.size * 1e-4 / R_USD,
                block: at / 3,
                day: l.key.t0.div_euclid(DAY_MS),
                blow: i,
                f: b.f(),
                d: b.d(),
                d5: inp.d5.get(i).map_or(f64::NAN, |&x| lg(x)),
                w: b.w(),
                v: b.v(),
                one: b.m.one,
                fine: b
                    .step_e8
                    .is_some_and(|s| f64_from_i64(s) / 1e8 / l.price < FINE),
                deep: b.book.near_usd >= DEEP,
                gate: b.d().is_finite()
                    && b.day_usd > 0.0
                    && inp.step_any.get(i).copied().unwrap_or(false)
                    && ages.contains_key(&l.key.coin),
            })
        })
        .collect()
}

/// R less the coin's mean R, F and D less theirs: the slope inside a coin.
fn inside(rows: &[&Row]) -> Vec<Row> {
    let mut by: BTreeMap<&str, Vec<&Row>> = BTreeMap::new();
    for &r in rows {
        by.entry(&r.coin).or_default().push(r);
    }
    by.values()
        .flat_map(|v| {
            let at = |of: fn(&Row) -> f64| mean(&v.iter().map(|r| of(r)).collect::<Vec<_>>());
            let (r0, f0, d0) = (at(|r| r.r), at(|r| r.f), at(|r| r.d));
            v.iter().map(move |&r| Row {
                r: r.r - r0,
                f: r.f - f0,
                d: r.d - d0,
                ..r.clone()
            })
        })
        .collect()
}

fn labels(read: &mut Read, main: &[&Row], median_f: f64) {
    let fd: X<'_> = &|r| vec![r.f, r.d];
    let part = |keep: &dyn Fn(&Row) -> bool| -> Vec<&Row> {
        main.iter().copied().filter(|r| keep(r)).collect()
    };
    let v = part(&|r| r.v.is_finite());
    read.slope("label: F beside V", &v, 1, &|r| vec![r.f, r.v], "");
    read.slope("label: V beside F", &v, 2, &|r| vec![r.f, r.v], "");
    read.slope(
        "label: F beside D and V",
        &v,
        1,
        &|r| vec![r.f, r.d, r.v],
        "",
    );
    let mut ds: Vec<f64> = main.iter().map(|r| r.d).collect();
    ds.sort_by(f64::total_cmp);
    let cut = |q: f64| quantile(&ds, q);
    let borders = [f64::NEG_INFINITY, cut(0.2), cut(0.4), cut(0.6), cut(0.8)];
    for (k, &lo) in borders.iter().enumerate() {
        let hi = borders.get(k + 1).copied().unwrap_or(f64::INFINITY);
        let class = part(&|r| r.d >= lo && r.d < hi);
        let note = format!("D from {lo:.3} to {hi:.3}");
        read.slope(
            &format!("label: F beside D, class {} of D", k + 1),
            &class,
            1,
            fd,
            &note,
        );
    }
    let w = part(&|r| r.w.is_finite());
    read.slope("label: F beside W", &w, 1, &|r| vec![r.f, r.w], "");
    read.slope("label: W beside F", &w, 2, &|r| vec![r.f, r.w], "");
    read.slope(
        "label: fine step (day before)",
        &part(&|r| r.fine),
        1,
        fd,
        "",
    );
    read.slope("label: long", &part(&|r| r.sd > 0), 1, fd, "");
    read.slope("label: short", &part(&|r| r.sd < 0), 1, fd, "");
    read.slope("label: October", &part(&|r| r.t_in < NOV_MS), 1, fd, "");
    read.slope(
        "label: November - December",
        &part(&|r| r.t_in >= NOV_MS),
        1,
        fd,
        "",
    );
    let within = inside(main);
    let within: Vec<&Row> = within.iter().collect();
    read.slope(
        "label: inside a coin",
        &within,
        1,
        fd,
        "R, F, D less the coin's means",
    );
    let one = part(&|r| r.one.is_finite());
    read.slope(
        "label: F beside D and one",
        &one,
        1,
        &|r| vec![r.f, r.d, r.one],
        "",
    );
    read.slope(
        "label: one beside F and D",
        &one,
        3,
        &|r| vec![r.f, r.d, r.one],
        "",
    );
    let model = read.fit_y(main, 1, fd, &|r| r.r_model);
    read.put("label: the model price", model, "");
    // without the coin whose removal takes the slope of F furthest towards zero
    let all = obs_of(main, fd, &|r| r.r);
    let sign = ols(&all, &[1.0; BLOCKS])
        .and_then(|b| b.get(1).copied())
        .map_or(1.0, f64::signum);
    let coins: BTreeSet<&str> = main.iter().map(|r| r.coin.as_str()).collect();
    let most = coins
        .iter()
        .filter_map(|&c| {
            let obs = obs_of(&part(&|r| r.coin != c), fd, &|r| r.r);
            let b = ols(&obs, &[1.0; BLOCKS])?.get(1).copied()?;
            Some((c, b * sign))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((coin, _)) = most {
        read.slope(
            "label: without the coin that adds most",
            &part(&|r| r.coin != coin),
            1,
            fd,
            coin,
        );
    }
    for (name, over) in [("F over its median", true), ("F under its median", false)] {
        let side = part(&|r| (r.f >= median_f) == over);
        read.level(&format!("level: {name}"), &side);
        for (book, deep) in [("deep", true), ("thin", false)] {
            let v: Vec<&Row> = side.iter().copied().filter(|r| r.deep == deep).collect();
            read.level(&format!("level: {name}, {book}"), &v);
        }
    }
    read.level("level: every lot with F and D", main);
}

/// `main.tsv`: the gate, the 2.8 SE, MAIN A, the labels and the attacks.
pub(super) fn table(args: &Args, inp: &Inputs<'_>) -> Result<String> {
    let every = rows(args, inp)?;
    let all: Vec<&Row> = every.iter().collect();
    let mut read = Read {
        weights: draws(),
        out: "part\tlots\tvalue\tlo\thi\tse28\tnote\n".to_string(),
    };
    // the gate: nothing else is read when D alone does not give the stored row
    let gate: Vec<&Row> = all.iter().copied().filter(|r| r.gate).collect();
    let d = read.fit_y(&gate, 1, &|r| vec![r.d], &|r| r.r);
    let stored = stored_gate(args.thin.as_ref().context("--thin")?)?;
    let got = [d.lots, d.value, d.lo, d.hi];
    ensure!(
        got.iter().zip(stored).all(|(a, b)| (a - b).abs() < 1e-4),
        "the gate: D alone gives {got:?}, stored {stored:?}"
    );
    read.put("gate: D alone, the stored row's lots", d, "equals thin.tsv");
    let main: Vec<&Row> = all
        .iter()
        .copied()
        .filter(|r| r.f.is_finite() && r.d.is_finite())
        .collect();
    let n = f64_from_usize(all.len());
    let flat = |value: f64| Fit {
        value,
        lo: f64::NAN,
        hi: f64::NAN,
        se28: f64::NAN,
        lots: n / GRIDS,
    };
    let mut unknown = 0.0f64;
    for (name, of) in [
        ("F", (|r| r.f) as fn(&Row) -> f64),
        ("D", |r| r.d),
        ("W", |r| r.w),
    ] {
        let share = f64_from_usize(all.iter().filter(|r| of(r).is_nan()).count()) / n;
        unknown = unknown.max(share);
        read.put(&format!("share of lots without {name}"), flat(share), "");
    }
    let fd: X<'_> = &|r| vec![r.f, r.d];
    // the 2.8 SE comes first: the marks of whole blows moved within the day
    let moved = spread(shuffles(&main, true));
    let se = Fit {
        value: moved.2,
        lots: f64_from_usize(main.len()) / GRIDS,
        ..flat(0.0)
    };
    read.put("2.8 SE of MAIN A, R moved within the day", se, "");
    let m = read.fit_y(&main, 1, fd, &|r| r.r);
    let word = if unknown > MAX_UNKNOWN {
        "not read: too many marks unknown"
    } else if m.lo > 0.0 {
        "The money adds to the book"
    } else if m.hi < 0.0 {
        "the other way"
    } else {
        "not told apart"
    };
    read.put("MAIN A: slope of R on F beside D", m, word);
    read.slope("F alone", &main, 1, &|r| vec![r.f], "no word");
    let alone = read.slope("D alone", &main, 1, &|r| vec![r.d], "no word");
    let beside = read.slope("D beside F", &main, 1, &|r| vec![r.d, r.f], "");
    let (_, a) = coef(
        &obs_of(&main, &|r| vec![r.d, r.f], &|r| r.r),
        1,
        &read.weights,
    );
    let (_, b) = coef(&obs_of(&main, &|r| vec![r.d], &|r| r.r), 1, &read.weights);
    let kept = spread(a.iter().zip(&b).map(|(a, b)| a / b).collect());
    let share = Fit {
        value: beside.value / alone.value,
        lo: kept.0,
        hi: kept.1,
        se28: kept.2,
        lots: beside.lots,
    };
    read.put("share of its slope D keeps beside F", share, "no sentence");
    let mut fs: Vec<f64> = main.iter().map(|r| r.f).collect();
    fs.sort_by(f64::total_cmp);
    let median = quantile(&fs, 0.5);
    read.put("median of F, every lot", flat(median), "");
    let mut fine: Vec<f64> = main.iter().filter(|r| r.fine).map(|r| r.f).collect();
    fine.sort_by(f64::total_cmp);
    read.put("median of F, fine step", flat(quantile(&fine, 0.5)), "");
    labels(&mut read, &main, median);
    // attacks: F alone moved within the day, the book 5 s before
    let mut z = shuffles(&main, false);
    z.sort_by(f64::total_cmp);
    let low = z.partition_point(|&v| v <= m.value);
    let note = format!(
        "share of shuffles at or below the real slope {:.4}",
        f64_from_usize(low) / f64_from_usize(z.len())
    );
    let z_fit = Fit {
        value: mean(&z),
        lo: quantile(&z, 0.025),
        hi: quantile(&z, 0.975),
        se28: f64::NAN,
        lots: m.lots,
    };
    read.put("attack: F shuffled within the day", z_fit, &note);
    let older: Vec<&Row> = all
        .iter()
        .copied()
        .filter(|r| r.f.is_finite() && r.d5.is_finite())
        .collect();
    let fd5: X<'_> = &|r| vec![r.f, r.d5];
    read.slope(
        "attack: F beside D of the book 5 s before",
        &older,
        1,
        fd5,
        "",
    );
    read.slope(
        "attack: D of the book 5 s before beside F",
        &older,
        2,
        fd5,
        "",
    );
    Ok(read.out)
}
