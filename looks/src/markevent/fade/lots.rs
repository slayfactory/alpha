//! The lots of the two rules and their zero.

use super::super::{DAY_MS, FIRST_DAY};
use super::day::side;
use super::rec::{way, Rec, BIG_AT, FIRST_AT};
use super::stats::Val;
use super::{block, half};

pub const FEE: f64 = 0.07;

/// How a lot gets in and out: by the first print of our side, by the mean of 500 $, or by the mean of a larger size (index of
/// `rec::SIZES`, in at + 250 ms and out at + 10 000 ms).
#[derive(Clone, Copy, Debug)]
pub enum Fill {
    First(i64, i64),
    Big(i64, i64),
    Size(usize),
}

fn at(list: &[[f64; 2]], offsets: &[i64], ms: i64, buy: bool) -> f64 {
    offsets
        .iter()
        .position(|&x| x == ms)
        .and_then(|i| list.get(i))
        .and_then(|v| v.get(side(buy)))
        .copied()
        .unwrap_or(f64::NAN)
}

/// The price of the way in (`out` = the way out) of a lot against a row of way `w`, % of the last price before the stamp.
pub fn price(r: &Rec, fill: Fill, w: f64, out: bool) -> f64 {
    let s = -w;
    let buy = if out { s < 0.0 } else { s > 0.0 };
    match fill {
        Fill::First(i, o) => at(&r.first, &FIRST_AT, if out { o } else { i }, buy),
        Fill::Big(i, o) => at(&r.big, &BIG_AT, if out { o } else { i }, buy),
        Fill::Size(k) => r
            .sized
            .get(k)
            .and_then(|x| x.get(usize::from(out)))
            .and_then(|x| x.get(side(buy)))
            .copied()
            .unwrap_or(f64::NAN),
    }
}

/// What the lot against a row of way `w` makes before fees, %.
pub fn lot(r: &Rec, fill: Fill, w: f64) -> f64 {
    let s = -w;
    let (i, o) = (price(r, fill, w, false), price(r, fill, w, true));
    s * ((1.0 + o / 100.0) / (1.0 + i / 100.0) - 1.0) * 100.0
}

pub fn day_of(r: &Rec) -> i64 {
    r.s.div_euclid(DAY_MS)
}

pub fn val(r: &Rec, x: f64) -> Val {
    let d = day_of(r);
    (x, i64::from(r.coin) * 100_000 + d, (d - FIRST_DAY) / 3)
}

/// The block of a record (1-based).
pub fn block_of(r: &Rec) -> i64 {
    block(day_of(r))
}

/// The row's way went on: the futures 1 % and more that way in 10 s.
fn with_futures(r: &Rec) -> bool {
    !r.closing && r.moved.abs() >= 1.0 && r.mv10 * way(r.moved) >= 1.0
}

/// Rule 2's rows.
pub fn rule2(r: &Rec) -> bool {
    with_futures(r)
}

/// Rule 1's rows: and 0.3 % further at + 200 ms.
pub fn rule1(r: &Rec) -> bool {
    with_futures(r) && way(r.moved) * r.push >= 0.3
}

/// One lot a coin at a time: the rows of the half that pass, a row within `hold` of the lot's own stamp is skipped.
pub fn one(recs: &[Rec], which: usize, pass: fn(&Rec) -> bool, hold: i64) -> Vec<usize> {
    let mut rows: Vec<usize> = recs
        .iter()
        .enumerate()
        .filter(|(_, r)| half(day_of(r)) == which && pass(r))
        .map(|(i, _)| i)
        .collect();
    rows.sort_by_key(|&i| recs.get(i).map(|r| (r.coin, r.s)));
    let mut last: Option<(u32, i64)> = None;
    rows.retain(|&i| {
        let Some(r) = recs.get(i) else { return false };
        if last.is_some_and(|(c, free)| c == r.coin && r.s < free) {
            return false;
        }
        last = Some((r.coin, r.s + hold));
        true
    });
    rows
}

/// The numbers matched by default, and the push as the sixth of a harder control.
const NF: usize = 6;
const PLAIN: usize = 5;

fn features(r: &Rec, w: f64) -> [f64; NF] {
    [
        w * -r.sp1,
        w * -r.sp250,
        w * r.mv10,
        w * r.idx,
        (r.usd1 + 100.0).ln(),
        w * r.push,
    ]
}

/// The five quiet seconds (record, way) nearest to each lot.
pub type Twins = Vec<Vec<(usize, f64)>>;

/// The zero of a set of lots: rows under 0.05 % of the same half with the same conditions on the price (`push` = rule 1's), the five
/// nearest by speed 1 s and 250 ms, 10 s, gap, $ of the last second.
pub fn twins(recs: &[Rec], rows: &[usize], which: usize, push: bool, threads: usize) -> Twins {
    twins_by(recs, rows, which, push, threads, &|_| true, false)
}

/// `twins` from a narrower pool (`keep` of a record), with the push matched when `match_push`.
pub fn twins_by(
    recs: &[Rec],
    rows: &[usize],
    which: usize,
    push: bool,
    threads: usize,
    keep: &(dyn Fn(&Rec) -> bool + Sync),
    match_push: bool,
) -> Twins {
    let dims = if match_push { NF } else { PLAIN };
    let treated: Vec<[f64; NF]> = rows
        .iter()
        .filter_map(|&i| recs.get(i))
        .map(|r| features(r, way(r.moved)))
        .collect();
    let count = super::super::n(treated.len());
    let mut sd = [0.0; NF];
    for (k, s) in sd.iter_mut().enumerate() {
        let get = |x: &[f64; NF]| x.get(k).copied().unwrap_or(f64::NAN);
        let m = treated.iter().map(get).sum::<f64>() / count;
        *s = (treated.iter().map(|x| (get(x) - m).powi(2)).sum::<f64>() / count).sqrt();
    }
    let pool: Vec<([f64; NF], usize, f64)> = recs
        .iter()
        .enumerate()
        .filter(|(_, r)| half(day_of(r)) == which && r.moved.abs() < 0.05 && keep(r))
        .flat_map(|(i, r)| [(i, r, 1.0), (i, r, -1.0)])
        .map(|(i, r, w)| (features(r, w), i, w, r))
        .filter(|(f, _, w, r)| {
            f.iter().take(dims).all(|y| y.is_finite())
                && f[2] >= 1.0
                && (!push || w * r.push >= 0.3)
        })
        .map(|(f, i, w, _)| (f, i, w))
        .collect();
    if pool.len() < 5 || treated.is_empty() {
        return vec![Vec::new(); treated.len()];
    }
    let chunk = treated.len().div_ceil(threads.max(1));
    std::thread::scope(|scope| {
        let handles: Vec<_> = treated
            .chunks(chunk)
            .map(|c| {
                let (pool, sd) = (&pool, &sd);
                scope.spawn(move || {
                    c.iter()
                        .map(|a| {
                            let mut d: Vec<(f64, usize)> = pool
                                .iter()
                                .enumerate()
                                .map(|(i, y)| {
                                    let far = a
                                        .iter()
                                        .zip(&y.0)
                                        .zip(sd)
                                        .take(dims)
                                        .map(|((x, y), s)| ((x - y) / s).powi(2))
                                        .sum::<f64>();
                                    (far, i)
                                })
                                .collect();
                            d.select_nth_unstable_by(4, |a, b| a.0.total_cmp(&b.0));
                            d.iter()
                                .take(5)
                                .filter_map(|x| pool.get(x.1).map(|p| (p.1, p.2)))
                                .collect::<Vec<_>>()
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap_or_default())
            .collect()
    })
}

/// The mean of the five quiet seconds' lots with this fill, before fees.
pub fn zero(recs: &[Rec], twins: &[(usize, f64)], fill: Fill) -> f64 {
    super::stats::mean(
        twins
            .iter()
            .filter_map(|&(i, w)| recs.get(i).map(|r| lot(r, fill, w))),
    )
}
