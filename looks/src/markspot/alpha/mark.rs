//! Our own mark with Alpha (open half only): the next row foretold as in `read.rs` (the sum of what is heard, the rest standing still), the same rows
//! with and without Alpha. Skill = 1 - errors / moves on rows that move 0.3 % and more. The difference of two skills on the same rows is
//! (errors without - errors with) / moves; its bands are drawn by coin-days and by blocks of 3 days, the wider one told.
//! Word, fixed before the answer: «Alpha adds» = the difference «spot sum with Alpha less without», index row, A = 950 ms, is above 0 with its band.

use super::{block_of, is_open, parts, plan, require_open, traded, Part, ALPHA};
use crate::markspot::read::{self, live, rows_of, Series, Src};
use crate::markspot::{mark_rows, Args, DAY_MS, FUT, HOUR_MS};
use anyhow::{anyhow, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// The moment of a row before its stamp, as `mark-spot` pass 1 fitted it.
const LAG: i64 = 1750;
const AGES: [i64; 3] = [950, 500, 0];
const FRESH_MS: i64 = 5_000;
const DRAWS: usize = 2000;
const TARGETS: [&str; 2] = ["the next index row", "the next mark row"];
const SUBSETS: [&str; 2] = [
    "all rows of 0.3 % +",
    "of them, Alpha traded in the last 5 s",
];
pub const SETS: [&str; 7] = [
    "spot sum without Alpha",
    "spot sum with Alpha",
    "spot sum with Alpha at any age (no 10 s silence)",
    "our futures alone",
    "our futures and Alpha",
    "spot without Alpha and our futures",
    "spot with Alpha and our futures",
];
/// (name, with, without).
const PAIRS: [(&str, usize, usize); 4] = [
    ("spot sum: with less without Alpha", 1, 0),
    ("the same, Alpha at any age", 2, 0),
    ("futures: with less without Alpha", 4, 3),
    ("spot and futures: with less without Alpha", 6, 5),
];
/// The sizes an answer is tried at, for «each at its own best size» (the verifier's form in `mark-spot`): 0.05 ..= 4.00.
const SIZES: usize = 80;
const CELLS: usize = TARGETS.len() * AGES.len() * SUBSETS.len() * SETS.len();

fn cell(target: usize, age: usize, subset: usize, set: usize) -> usize {
    ((target * AGES.len() + age) * SUBSETS.len() + subset) * SETS.len() + set
}

/// One coin-day: per cell the errors, the moves, the rows and the rows told the right way.
#[derive(Clone)]
struct Day {
    err: Vec<f64>,
    moves: Vec<f64>,
    n: Vec<u64>,
    right: Vec<u64>,
    /// errors of the answer at each size, `[cell * SIZES + size]`
    sized: Vec<f64>,
}

impl Default for Day {
    fn default() -> Self {
        Day {
            err: vec![0.0; CELLS],
            moves: vec![0.0; CELLS],
            n: vec![0; CELLS],
            right: vec![0; CELLS],
            sized: vec![0.0; CELLS * SIZES],
        }
    }
}

/// The `k`-th size.
fn size(k: usize) -> f64 {
    (k + 1) as f64 * 0.05
}

/// The counts that name what the rows are.
#[derive(Default)]
struct Counts {
    coins: BTreeSet<String>,
    hours: usize,
    hours_no_alpha: usize,
    rows: u64,
    rows_big: u64,
    rows_no_other_spot: u64,
    dropped: Vec<String>,
}

/// Alpha's tape in the index's unit; `None` when the unit cannot be told or is not the index's.
pub fn alpha_tape(
    a: &Args,
    part: &Part,
    rows: &[(i64, f64, f64)],
) -> (Option<Series>, BTreeSet<i64>) {
    let (mut px, had) = read::tape(a, ALPHA, &part.vsym);
    let mut ratio: Vec<f64> = rows
        .iter()
        .step_by(97)
        .filter_map(|r| {
            super::last_at(&px, r.0 - 300)
                .filter(|x| x.1 <= 600_000)
                .map(|x| x.0 * part.mult * 1e8 / r.2)
        })
        .collect();
    ratio.sort_by(f64::total_cmp);
    let ok = ratio
        .get(ratio.len() / 2)
        .is_some_and(|m| (m - 1.0).abs() < 0.2);
    if !ok {
        return (None, had);
    }
    for x in &mut px {
        x.1 *= part.mult * 1e8;
    }
    (Some(px), had)
}

/// The move of a source between the last row's moment and what is known: `None` = not heard at the row's moment (it stands still).
fn moved(px: &Series, base: i64, known: i64) -> Option<f64> {
    let p0 = live(px, base)?;
    let p1 = if known > base {
        live(px, known).unwrap_or(p0)
    } else {
        p0
    };
    Some(p1 / p0 - 1.0)
}

/// The same with a last trade of any age.
fn moved_any(px: &Series, base: i64, known: i64) -> Option<f64> {
    let p0 = super::last_at(px, base)?.0;
    let p1 = if known > base {
        super::last_at(px, known)?.0
    } else {
        p0
    };
    Some(p1 / p0 - 1.0)
}

#[allow(clippy::too_many_arguments)]
fn coin(
    coin: &str,
    src: &[Src],
    alpha_px: &Series,
    weight: f64,
    alpha_had: &BTreeSet<i64>,
    hours: &[i64],
    all: &[(i64, f64, f64)],
    days: &mut BTreeMap<(String, i64), Day>,
    counts: &mut Counts,
    hand: &mut Vec<String>,
) -> Result<()> {
    for &h in hours {
        if !is_open(h * HOUR_MS) {
            continue;
        }
        if !alpha_had.contains(&h) {
            counts.hours_no_alpha += 1;
            continue;
        }
        counts.hours += 1;
        counts.coins.insert(coin.to_string());
        let present: Vec<usize> = (0..src.len())
            .filter(|&k| src[k].had.contains(&h))
            .collect();
        for r in rows_of(all, h) {
            require_open(r.t)?;
            counts.rows += 1;
            let big = [
                (r.idx / r.pidx - 1.0).abs() >= 0.003,
                (r.mark / r.pmark - 1.0).abs() >= 0.003,
            ];
            if !big[0] && !big[1] {
                continue;
            }
            counts.rows_big += u64::from(big[0]);
            let base = r.pt - LAG;
            let day = days
                .entry((coin.to_string(), (r.t - super::OCT1_MS).div_euclid(DAY_MS)))
                .or_default();
            for (ak, &ahead) in AGES.iter().enumerate() {
                let known = (r.t - ahead).max(base);
                let (mut spot, mut fut, mut heard_spot) = (0.0, None, false);
                for &k in &present {
                    let x = &src[k];
                    let m = moved(&x.px, base, known);
                    if x.venue == FUT {
                        fut = m.map(|m| x.weight * m);
                    } else if let Some(m) = m {
                        spot += x.weight * m;
                        heard_spot = true;
                    }
                }
                counts.rows_no_other_spot += u64::from(ak == 0 && big[0] && !heard_spot);
                let al = weight * moved(alpha_px, base, known).unwrap_or(0.0);
                let any = weight * moved_any(alpha_px, base, known).unwrap_or(0.0);
                let fresh = traded(alpha_px, r.t - ahead - FRESH_MS, r.t - ahead);
                let sets = [
                    Some(spot),
                    Some(spot + al),
                    Some(spot + any),
                    fut,
                    fut.map(|f| f + al),
                    fut.map(|f| spot + f),
                    fut.map(|f| spot + f + al),
                ];
                for (target, (now, prev)) in
                    [(r.idx, r.pidx), (r.mark, r.pmark)].into_iter().enumerate()
                {
                    if !big[target] {
                        continue;
                    }
                    let a_move = now / prev - 1.0;
                    for (set, g) in sets.iter().enumerate() {
                        let Some(g) = *g else { continue };
                        for (subset, on) in [true, fresh].into_iter().enumerate() {
                            if !on {
                                continue;
                            }
                            let c = cell(target, ak, subset, set);
                            day.err[c] += (g - a_move).abs();
                            day.moves[c] += a_move.abs();
                            day.n[c] += 1;
                            day.right[c] += u64::from(g.abs() > 1e-9 && g * a_move > 0.0);
                            for (k, e) in
                                day.sized[c * SIZES..(c + 1) * SIZES].iter_mut().enumerate()
                            {
                                *e += (size(k) * g - a_move).abs();
                            }
                        }
                    }
                }
                // rows by hand: a fresh Alpha that changes the forecast on a moving index row
                if ak == 0 && big[0] && fresh && al.abs() > 0.002 && hand.len() < 3 {
                    hand.push(format!(
                        "{coin}\tstamp {}\tindex {:.8} -> {:.8}\tAlpha at base {:?}, at stamp - 950 {:?} (index units), weight {weight:.3}\tsum without {:.5}, with {:.5}\n",
                        r.t,
                        r.pidx / 1e8,
                        r.idx / 1e8,
                        live(alpha_px, base).map(|p| p / 1e8),
                        live(alpha_px, known).map(|p| p / 1e8),
                        spot,
                        spot + al,
                    ));
                }
            }
        }
    }
    Ok(())
}

/// xorshift: the draws are the same at every run.
struct Draw(u64);

impl Draw {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// The 2.5 % and 97.5 % of sum(diff) / sum(moves) over draws of the clusters.
fn band(clusters: &[(f64, f64)]) -> (f64, f64) {
    let mut draw = Draw(0x9E37_79B9_7F4A_7C15);
    let n = clusters.len();
    if n == 0 {
        return (f64::NAN, f64::NAN);
    }
    let mut v: Vec<f64> = (0..DRAWS)
        .map(|_| {
            let (mut d, mut m) = (0.0, 0.0);
            for _ in 0..n {
                let c = clusters[draw.next(n)];
                d += c.0;
                m += c.1;
            }
            d / m
        })
        .collect();
    v.sort_by(f64::total_cmp);
    (v[DRAWS / 40], v[DRAWS - 1 - DRAWS / 40])
}

/// A difference of skill on the same rows and its two bands.
struct Difference {
    d: f64,
    days: (f64, f64),
    blocks: (f64, f64),
}

impl Difference {
    fn wider(&self) -> f64 {
        (self.days.1 - self.days.0).max(self.blocks.1 - self.blocks.0) / 2.0
    }
}

/// `part` of a coin-day = (errors without less errors with, moves); drawn by coin-days and by blocks of 3 days.
fn differences(
    days: &BTreeMap<(String, i64), Day>,
    part: impl Fn(&Day) -> (f64, f64),
    on: impl Fn(&Day) -> bool,
) -> Difference {
    let mut by_day = Vec::new();
    let mut by_block: BTreeMap<i64, (f64, f64)> = Default::default();
    for (key, d) in days.iter().filter(|d| on(d.1)) {
        let x = part(d);
        by_day.push(x);
        let e = by_block
            .entry(block_of(super::OCT1_MS + key.1 * DAY_MS))
            .or_default();
        e.0 += x.0;
        e.1 += x.1;
    }
    let (d, m) = by_day
        .iter()
        .fold((0.0, 0.0), |a, x| (a.0 + x.0, a.1 + x.1));
    Difference {
        d: d / m,
        days: band(&by_day),
        blocks: band(&by_block.values().copied().collect::<Vec<_>>()),
    }
}

pub fn run(a: &Args, open: bool) -> Result<()> {
    let coins = parts(a)?;
    let plan = plan(a)?;
    let mine: Vec<&Part> = coins
        .values()
        .filter(|p| plan.hours.contains_key(&p.coin))
        .collect();
    let next = AtomicUsize::new(0);
    type All = (BTreeMap<(String, i64), Day>, Counts, Vec<String>);
    let all: Mutex<All> = Default::default();
    let notes: Mutex<Vec<String>> = Default::default();
    std::thread::scope(|sc| -> Result<()> {
        let hs: Vec<_> = (0..a.threads)
            .map(|_| {
                sc.spawn(|| -> Result<()> {
                    while let Some(part) = mine.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let c = part.coin.as_str();
                        let rows = mark_rows(a, c);
                        let hours: Vec<i64> = plan.hours[c]
                            .iter()
                            .copied()
                            .filter(|&h| is_open(h * HOUR_MS))
                            .collect();
                        if hours.is_empty() {
                            continue;
                        }
                        let src = read::load(a, c, &plan.sources[c], &hours, &rows, &notes);
                        let (px, had) = alpha_tape(a, part, &rows);
                        let mut days = BTreeMap::new();
                        let mut counts = Counts::default();
                        let mut hand = Vec::new();
                        if let Some(px) = px {
                            self::coin(
                                c,
                                &src,
                                &px,
                                part.weight,
                                &had,
                                &hours,
                                &rows,
                                &mut days,
                                &mut counts,
                                &mut hand,
                            )?;
                        } else {
                            counts.dropped.push(c.to_string());
                        }
                        let mut all = all.lock().map_err(|_| anyhow!("lock"))?;
                        all.0.append(&mut days);
                        all.1.coins.append(&mut counts.coins);
                        all.1.hours += counts.hours;
                        all.1.hours_no_alpha += counts.hours_no_alpha;
                        all.1.rows += counts.rows;
                        all.1.rows_big += counts.rows_big;
                        all.1.rows_no_other_spot += counts.rows_no_other_spot;
                        all.1.dropped.append(&mut counts.dropped);
                        all.2.append(&mut hand);
                    }
                    Ok(())
                })
            })
            .collect();
        for h in hs {
            h.join().map_err(|_| anyhow!("a thread died"))??;
        }
        Ok(())
    })?;
    let (days, mut counts, mut hand) = all.into_inner().map_err(|_| anyhow!("lock"))?;
    counts.dropped.sort();
    let blocks: BTreeSet<i64> = days
        .keys()
        .map(|k| block_of(super::OCT1_MS + k.1 * DAY_MS))
        .collect();
    let mut s = format!(
        "open half: coins {}, coin-hours {} (without an Alpha answer {}), rows {}, index rows of 0.3 % + {}, of them with no other spot heard {}, coin-days {}, blocks {}; dropped by the unit check: {:?}\n",
        counts.coins.len(),
        counts.hours,
        counts.hours_no_alpha,
        counts.rows,
        counts.rows_big,
        counts.rows_no_other_spot,
        days.len(),
        blocks.len(),
        counts.dropped
    );
    let sum = |c: usize| {
        days.values().fold((0.0, 0.0, 0u64, 0u64), |a, d| {
            (
                a.0 + d.err[c],
                a.1 + d.moves[c],
                a.2 + d.n[c],
                a.3 + d.right[c],
            )
        })
    };
    if open {
        s.push_str("target\tA ms\trows\tforecast\trows\tskill\tright way of 100\n");
        for (t, target) in TARGETS.iter().enumerate() {
            for (k, age) in AGES.iter().enumerate() {
                for (u, subset) in SUBSETS.iter().enumerate() {
                    for (m, set) in SETS.iter().enumerate() {
                        let x = sum(cell(t, k, u, m));
                        s.push_str(&format!(
                            "{target}\t{age}\t{subset}\t{set}\t{}\t{:.4}\t{:.1}\n",
                            x.2,
                            1.0 - x.0 / x.1,
                            100.0 * x.3 as f64 / x.2.max(1) as f64
                        ));
                    }
                }
            }
        }
    }
    s.push_str(if open {
        "target\tA ms\trows\tpair\trows\tdifference of skill\tband, coin-days\tband, 3-day blocks\thalf-width, wider\n"
    } else {
        "what it can see, the answer not printed:\ntarget\tA ms\trows\tpair\trows\thalf-width, coin-days\t3-day blocks\twider\n"
    });
    for (t, target) in TARGETS.iter().enumerate() {
        for (k, age) in AGES.iter().enumerate() {
            for (u, subset) in SUBSETS.iter().enumerate() {
                for (name, with, without) in PAIRS {
                    let (cw, co) = (cell(t, k, u, with), cell(t, k, u, without));
                    let x = differences(
                        &days,
                        |d| (d.err[co] - d.err[cw], d.moves[cw]),
                        |d| d.n[cw] > 0,
                    );
                    let (cd, bl, wider) = (x.days, x.blocks, x.wider());
                    let half = |b: (f64, f64)| (b.1 - b.0) / 2.0;
                    let rows = sum(cw).2;
                    if open {
                        s.push_str(&format!(
                            "{target}\t{age}\t{subset}\t{name}\t{rows}\t{:+.4}\t[{:+.4}; {:+.4}]\t[{:+.4}; {:+.4}]\t{wider:.4}\n",
                            x.d,
                            cd.0,
                            cd.1,
                            bl.0,
                            bl.1
                        ));
                    } else {
                        s.push_str(&format!(
                            "{target}\t{age}\t{subset}\t{name}\t{rows}\t{:.4}\t{:.4}\t{wider:.4}\n",
                            half(cd),
                            half(bl)
                        ));
                    }
                }
            }
        }
    }
    if open {
        s.push_str("each answer at its own best size (chosen on the same rows, both sides alike):\ntarget\tA ms\trows\tpair\tsize without\tskill without\tsize with\tskill with\tdifference\tband, coin-days\tband, 3-day blocks\thalf-width, wider\n");
        for (t, target) in TARGETS.iter().enumerate() {
            for (k, age) in AGES.iter().enumerate() {
                for (u, subset) in SUBSETS.iter().enumerate() {
                    for (name, with, without) in PAIRS {
                        let (cw, co) = (cell(t, k, u, with), cell(t, k, u, without));
                        let total = |c: usize, z: usize| {
                            days.values().map(|d| d.sized[c * SIZES + z]).sum::<f64>()
                        };
                        let best = |c: usize| {
                            (0..SIZES)
                                .min_by(|&x, &y| total(c, x).total_cmp(&total(c, y)))
                                .unwrap_or(SIZES - 1)
                        };
                        let (zw, zo) = (best(cw), best(co));
                        let x = differences(
                            &days,
                            |d| {
                                (
                                    d.sized[co * SIZES + zo] - d.sized[cw * SIZES + zw],
                                    d.moves[cw],
                                )
                            },
                            |d| d.n[cw] > 0,
                        );
                        let moves = sum(cw).1;
                        s.push_str(&format!(
                            "{target}\t{age}\t{subset}\t{name}\t{:.2}\t{:.4}\t{:.2}\t{:.4}\t{:+.4}\t[{:+.4}; {:+.4}]\t[{:+.4}; {:+.4}]\t{:.4}\n",
                            size(zo),
                            1.0 - total(co, zo) / moves,
                            size(zw),
                            1.0 - total(cw, zw) / moves,
                            x.d,
                            x.days.0,
                            x.days.1,
                            x.blocks.0,
                            x.blocks.1,
                            x.wider()
                        ));
                    }
                }
            }
        }
        hand.sort();
        s.push_str("rows by hand:\n");
        for h in hand.iter().take(3) {
            s.push_str(h);
        }
    }
    super::write(
        a,
        if open {
            "mark-open.txt"
        } else {
            "mark-see.txt"
        },
        &s,
    )
}
