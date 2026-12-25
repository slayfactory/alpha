//! B, why 5 (H-552). One event = coin, side, start of the blow over the four grids, R (5 $) the mean of the grids that hold it. The gap
//! is the order's price over the index of the last row at or before the send, the stick's way as plus. First word: do the ends of all
//! blows of 2.5 % and more crowd at a gap of 5 with our weight. Second: does R step at a gap of 5.

use super::draws::{boot, Est, Item};
use super::{
    by_key, clusters, f, marks, n, quantile, row_at, write, Args, Mark, DAY_MS, DROPPED, LAST_DAY,
};
use alpha::wickentry::book::tsv;
use alpha::wickentry::tape::CoinTape;
use anyhow::{ensure, Result};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

const CELLS: [(u32, usize); 2] = [(1700, 1_344), (1701, 2_836)];
const LIVE: u32 = 1700;
const WIDE: u32 = 1701;
const GRIDS: [&str; 4] = ["0", "250", "500", "750"];
const RISK: f64 = 5.0;
const INDEX_MS: i64 = 2_000;
const WIDE_STEP: f64 = 0.0001;
const AFTER_MS: i64 = 10_000;
const WEIGHTS: [&str; 4] = ["0", "<0.25", "0.25+", "unknown"];
const GAPS: [&str; 6] = ["<3", "3-4", "4-5", "5-6", "6-8", "8+"];
const HALF_R: f64 = 0.5;
const ENDS: usize = 20_417;

#[derive(Clone, Debug)]
pub(crate) struct Lot {
    pub grid: usize,
    pub t_in: i64,
    pub p_in: f64,
    pub usd: f64,
    pub mae: f64,
    /// the furthest print beyond the entry within 10 s after the fill, %
    pub beyond: f64,
}

#[derive(Clone, Debug)]
pub(crate) struct Order {
    pub grid: usize,
    pub coin: String,
    pub sd: i8,
    pub t_blow: i64,
    pub send: i64,
    pub t_order: i64,
    pub price: f64,
    pub reference: f64,
    pub blow: f64,
}

#[derive(Clone, Debug)]
pub(crate) struct Event {
    pub order: Order,
    pub lots: Vec<Lot>,
    /// `None`: no index row under 2 s old at the send
    pub gap: Option<f64>,
    pub gap_before: Option<f64>,
    pub weight: usize,
    pub fine: bool,
}

impl Event {
    /// R: the mean over the grids that hold the event of the sum of their lots.
    pub fn r(&self) -> f64 {
        let mut grid = [None::<f64>; 4];
        for l in &self.lots {
            if let Some(g) = grid.get_mut(l.grid) {
                *g = Some(g.unwrap_or(0.0) + l.usd);
            }
        }
        let held: Vec<f64> = grid.iter().flatten().copied().collect();
        held.iter().sum::<f64>() / n(held.len()) / RISK
    }
}

/// The gap of `price` to the index, %, the stick's way as plus (a fall: under the index).
pub(crate) fn gap(price: f64, index: f64, sd: i8) -> f64 {
    -f64::from(sd) * (price / index - 1.0) * 100.0
}

/// The index of the last row at or before `t`, under 2 s old.
fn index_at(rows: &[Mark], t: i64) -> Option<f64> {
    let r = rows.get(row_at(rows, t)?)?;
    (t - r.t < INDEX_MS).then_some(r.index)
}

/// The borders the gap's step is moved to: 3.0 - 4.25 and 5.75 - 8.0 by 0.25 (the ones next to 5 hold a part of its step).
pub(crate) fn borders() -> Vec<f64> {
    (12..=17)
        .chain(23..=32)
        .map(|q: i32| f64::from(q) / 4.0)
        .collect()
}

/// One event a (coin, side, start of the blow): the order of the first grid that holds it, the lots of all.
pub(crate) fn events(filled: Vec<(Order, Lot)>) -> Vec<(Order, Vec<Lot>)> {
    let mut out: BTreeMap<(String, i8, i64), (Order, Vec<Lot>)> = BTreeMap::new();
    for (order, lot) in filled {
        let e = out
            .entry((order.coin.clone(), order.sd, order.t_blow))
            .or_insert_with(|| (order.clone(), Vec::new()));
        if order.grid < e.0.grid {
            e.0 = order;
        }
        e.1.push(lot);
    }
    out.into_values().collect()
}

/// The filled lots of one cell with their orders.
fn filled(a: &Args, cell: u32) -> Result<(Vec<(Order, Lot)>, usize)> {
    let cell = cell.to_string();
    let mut out = Vec::new();
    let mut lost = 0;
    for (grid, dir) in a.run.iter().enumerate() {
        ensure!(
            dir.ends_with(format!("p{}", GRIDS.get(grid).copied().unwrap_or("?"))),
            "the run directories are p0 p250 p500 p750 in that order"
        );
        let mut orders: HashMap<(String, i8), Vec<Order>> = HashMap::new();
        let (head, lines) = tsv::open(&dir.join("blow-orders.tsv"))?;
        let at = tsv::places(
            &head,
            [
                "cell",
                "coin",
                "sd",
                "t_blow_ms",
                "t_bounce_ms",
                "t_order_ms",
                "price",
                "ref_price",
                "blow_pct",
            ],
        )?;
        for line in lines {
            let line = line?;
            let [c, coin, sd, t_blow, send, t_order, price, reference, blow] =
                tsv::fields(&line, &at)?;
            if c != cell || coin == DROPPED {
                continue;
            }
            let o = Order {
                grid,
                coin: coin.to_string(),
                sd: tsv::parse(sd)?,
                t_blow: tsv::parse(t_blow)?,
                send: tsv::parse(send)?,
                t_order: tsv::parse(t_order)?,
                price: tsv::parse(price)?,
                reference: tsv::parse(reference)?,
                blow: tsv::parse(blow)?,
            };
            orders.entry((o.coin.clone(), o.sd)).or_default().push(o);
        }
        let (head, lines) = tsv::open(&dir.join("fills.tsv"))?;
        let at = tsv::places(
            &head,
            [
                "cell", "coin", "sd", "t_in_ms", "level", "net_usd", "p_in", "mae_bps",
            ],
        )?;
        for line in lines {
            let line = line?;
            let [c, coin, sd, t_in, level, usd, p_in, mae] = tsv::fields(&line, &at)?;
            if c != cell || coin == DROPPED {
                continue;
            }
            let t_in: i64 = tsv::parse(t_in)?;
            let level: f64 = tsv::parse(level)?;
            let order = orders
                .get(&(coin.to_string(), tsv::parse(sd)?))
                .and_then(|v| {
                    v.iter()
                        .filter(|o| o.t_order <= t_in && (o.price / level - 1.0).abs() < 1e-6)
                        .max_by_key(|o| o.t_order)
                });
            let Some(order) = order else {
                lost += 1;
                continue;
            };
            out.push((
                order.clone(),
                Lot {
                    grid,
                    t_in,
                    p_in: tsv::parse(p_in)?,
                    usd: tsv::parse(usd)?,
                    mae: tsv::parse::<f64>(mae)? / 100.0,
                    beyond: f64::NAN,
                },
            ));
        }
    }
    Ok((out, lost))
}

/// 0, under 0.25, 0.25 and more; 3 = not known
fn weights(a: &Args) -> Result<HashMap<String, usize>> {
    let (head, lines) = tsv::open(&a.weights)?;
    let at = tsv::places(&head, ["sym", "weight"])?;
    let mut out = HashMap::new();
    for line in lines {
        let line = line?;
        let [sym, w] = tsv::fields(&line, &at)?;
        let group = w.parse::<f64>().map_or(3, |w| {
            if w <= 0.0 {
                0
            } else if w < 0.25 {
                1
            } else {
                2
            }
        });
        out.insert(sym.to_string(), group);
    }
    Ok(out)
}

fn read(
    a: &Args,
    weights: &HashMap<String, usize>,
    coin: &str,
    list: &[(Order, Vec<Lot>)],
) -> Vec<Event> {
    let rows = marks(&a.marks, coin);
    let mut tape = CoinTape::with_last_day(a.tape.clone(), coin, LAST_DAY);
    let mut out = Vec::new();
    for (order, lots) in list {
        let before = tape.day_tick(order.t_order.div_euclid(DAY_MS) - 1);
        let mut lots = lots.clone();
        for l in &mut lots {
            let (s, _, bm) = tape.slice_usd_bm(l.t_in + 1, l.t_in + AFTER_MS + 1, l.t_in);
            l.beyond = s
                .pe8
                .iter()
                .zip(&bm)
                .filter(|(_, &bm)| bm == (order.sd > 0))
                .map(|(&p, _)| gap(f(p) / 1e8, l.p_in, order.sd))
                .fold(f64::NAN, f64::max);
        }
        out.push(Event {
            order: order.clone(),
            lots,
            gap: index_at(&rows, order.send).map(|i| gap(order.price, i, order.sd)),
            gap_before: index_at(&rows, order.t_blow).map(|i| gap(order.reference, i, order.sd)),
            weight: weights.get(coin).copied().unwrap_or(3),
            fine: before.is_some_and(|step| step / order.price < WIDE_STEP),
        });
    }
    out
}

/// The coefficient of the last column of the least-squares fit from `X'X` (rows of `k`) and `X'y`; a column that the ones before it
/// already hold is dropped, `NaN` when that is the last one.
pub(crate) fn last_coef(xtx: &[Vec<f64>], xty: &[f64]) -> f64 {
    let mut a: Vec<Vec<f64>> = xtx
        .iter()
        .zip(xty)
        .map(|(row, y)| row.iter().copied().chain([*y]).collect())
        .collect();
    let k = a.len();
    let mut last = f64::NAN;
    for i in 0..k {
        let Some(pivot) = a.get(i).cloned() else {
            break;
        };
        let d = pivot.get(i).copied().unwrap_or(0.0);
        let scale = xtx.get(i).and_then(|r| r.get(i)).copied().unwrap_or(0.0);
        if d.is_nan() || d <= 1e-9 * scale.max(1.0) {
            continue;
        }
        if i + 1 == k {
            last = pivot.get(k).copied().unwrap_or(f64::NAN) / d;
        }
        for row in a.iter_mut().skip(i + 1) {
            let m = row.get(i).copied().unwrap_or(0.0) / d;
            for (v, p) in row.iter_mut().zip(&pivot) {
                *v -= m * p;
            }
        }
    }
    last
}

/// Columns: 1, the blow, a step at a blow of 5, the gap, a step at the border.
const K: usize = 5;
const BLOCK: usize = K * K + K;

fn block(out: &mut [f64], blow: f64, gap: f64, border: f64, r: f64) {
    let x = [
        1.0,
        blow,
        f64::from(blow >= 5.0),
        gap,
        f64::from(gap >= border),
    ];
    let row = x
        .iter()
        .flat_map(|a| x.iter().map(move |b| a * b))
        .chain(x.iter().map(|a| a * r));
    for (o, v) in out.iter_mut().zip(row) {
        *o = v;
    }
}

fn coef(s: &[f64]) -> f64 {
    let (Some(xtx), Some(xty)) = (s.get(..K * K), s.get(K * K..BLOCK)) else {
        return f64::NAN;
    };
    let xtx: Vec<Vec<f64>> = xtx.chunks_exact(K).map(<[f64]>::to_vec).collect();
    last_coef(&xtx, xty)
}

/// Does the event enter the fit: a gap and a blow both between 0 and 10 %, the weight known.
fn fitted(e: &Event) -> Option<f64> {
    e.gap
        .filter(|g| *g > 0.0 && *g < 10.0 && e.order.blow < 10.0 && e.weight < 3)
}

/// The numbers of the second word: the step at 5 with weight 0.25+, at every other border, at weight 0, under 0.25, and the first less
/// the one at weight 0.
fn steps(set: &[&Event]) -> Vec<Est> {
    let other = borders();
    let many = other.len() + 1;
    let items: Vec<Item> = set
        .iter()
        .filter_map(|e| {
            let g = fitted(e)?;
            let (day, block_id) = clusters(&e.order.coin, e.order.send);
            let mut sums = vec![0.0; (many + 2) * BLOCK];
            let r = e.r();
            // blocks: weight 0.25+ at 5 and at the other borders, then weight 0, then under 0.25
            let at: Vec<(usize, f64)> = match e.weight {
                2 => std::iter::once(5.0)
                    .chain(other.iter().copied())
                    .enumerate()
                    .collect(),
                0 => vec![(many, 5.0)],
                _ => vec![(many + 1, 5.0)],
            };
            for (i, border) in at {
                if let Some(out) = sums.get_mut(i * BLOCK..(i + 1) * BLOCK) {
                    block(out, e.order.blow, g, border, r);
                }
            }
            Some(Item {
                day,
                block: block_id,
                sums,
            })
        })
        .collect();
    boot(&items, |s| {
        let mut c: Vec<f64> = s.chunks_exact(BLOCK).map(coef).collect();
        let diff =
            c.first().copied().unwrap_or(f64::NAN) - c.get(many).copied().unwrap_or(f64::NAN);
        c.push(diff);
        c
    })
}

struct Second {
    /// every border with its step, weight 0.25+
    others: Vec<(f64, Est)>,
    step: Est,
    zero: Est,
    small: Est,
    diff: Est,
    /// the step's ratio to its error beats every other border's
    largest: bool,
    best_other: (f64, f64),
    fitted: [usize; 3],
}

fn second(set: &[&Event]) -> Second {
    let e = steps(set);
    let other = borders();
    let get = |i: usize| e.get(i).cloned().unwrap_or_default();
    let ratio = |x: &Est| (x.point / x.se()).abs();
    let step = get(0);
    let best_other = other
        .iter()
        .enumerate()
        .map(|(i, &b)| (b, ratio(&get(i + 1))))
        .filter(|x| x.1.is_finite())
        .fold((f64::NAN, 0.0), |a, b| if b.1 > a.1 { b } else { a });
    let count = |w: usize| {
        set.iter()
            .filter(|x| x.weight == w && fitted(x).is_some())
            .count()
    };
    Second {
        others: other.iter().copied().zip((1..).map(get)).collect(),
        largest: ratio(&step) > best_other.1,
        best_other,
        zero: get(other.len() + 1),
        small: get(other.len() + 2),
        diff: get(other.len() + 3),
        step,
        fitted: [count(0), count(1), count(2)],
    }
}

fn second_text(out: &mut String, name: &str, s: &Second) {
    let _ = writeln!(
        out,
        "{name}: events in the fit by weight {:?}; step of R at a gap of 5, weight 0.25+ {} (se {:.3}, ratio {:.2}; best other border {} ratio {:.2}); weight 0 {}; under 0.25 {}; 0.25+ less 0 {}",
        s.fitted,
        s.step.text(),
        s.step.se(),
        (s.step.point / s.step.se()).abs(),
        s.best_other.0,
        s.best_other.1,
        s.zero.text(),
        s.small.text(),
        s.diff.text(),
    );
}

/// The gap's step at 5 and at every other border, weight 0.25+.
fn border_table(s: &Second) -> String {
    let mut t = String::from("border\tstep_R\tlo95\thi95\tse\tratio\n");
    let five = std::iter::once((5.0, &s.step));
    for (b, e) in five.chain(s.others.iter().map(|x| (x.0, &x.1))) {
        let (lo, hi) = e.band(0.05);
        let _ = writeln!(
            t,
            "{b}\t{:.4}\t{lo:.4}\t{hi:.4}\t{:.4}\t{:.3}",
            e.point,
            e.se(),
            (e.point / e.se()).abs()
        );
    }
    t
}

/// Holm over two: the level of each of the two p.
pub(crate) fn holm(a: f64, b: f64) -> (f64, f64) {
    let (first, then) = (0.025, 0.05);
    if a <= b {
        (first, if a <= first { then } else { first })
    } else {
        (if b <= first { then } else { first }, first)
    }
}

/// The bins of an end's gap: beside 5 and beside 3.25 - 3.5, as (left, middle, right).
const NEAR: [(f64, f64); 6] = [
    (4.25, 4.75),
    (4.75, 5.25),
    (5.25, 5.75),
    (3.0, 3.25),
    (3.25, 3.5),
    (3.5, 3.75),
];

struct End {
    coin: String,
    t: i64,
    gap: f64,
    weight: usize,
}

fn ends(a: &Args, weights: &HashMap<String, usize>) -> Result<(Vec<End>, usize)> {
    let (head, lines) = tsv::open(&a.ends)?;
    let at = tsv::places(&head, ["coin", "sd", "ext", "status", "t_e"])?;
    let mut jobs: BTreeMap<String, Vec<(i8, f64, i64)>> = BTreeMap::new();
    let mut all = 0;
    for line in lines {
        let line = line?;
        let [sym, sd, ext, status, t] = tsv::fields(&line, &at)?;
        if sym == DROPPED || status != "ok" {
            continue;
        }
        all += 1;
        jobs.entry(sym.to_string()).or_default().push((
            tsv::parse(sd)?,
            tsv::parse(ext)?,
            tsv::parse(t)?,
        ));
    }
    ensure!(all == ENDS, "{all} blows in the list against {ENDS}");
    let jobs: Vec<_> = jobs.into_iter().collect();
    let read = by_key(&jobs, a.threads, |coin, list| {
        let rows = marks(&a.marks, coin);
        list.iter()
            .filter_map(|&(sd, ext, t)| {
                Some(End {
                    coin: coin.clone(),
                    t,
                    gap: gap(ext, index_at(&rows, t)?, sd),
                    weight: weights.get(coin).copied().unwrap_or(3),
                })
            })
            .collect::<Vec<_>>()
    });
    let out: Vec<End> = read.into_iter().flatten().collect();
    let none = all - out.len();
    Ok((out, none))
}

/// Per row (at 5, at 3.25): the ratio of the middle bin to the mean of its two sides at weight 0, under 0.25, 0.25+, and the last over
/// the first.
fn crowd(set: &[&End]) -> Vec<Est> {
    let items: Vec<Item> = set
        .iter()
        .filter(|e| e.weight < 3)
        .map(|e| {
            let (day, block) = clusters(&e.coin, e.t);
            let mut sums = vec![0.0; 3 * NEAR.len()];
            for (i, (lo, hi)) in NEAR.iter().enumerate() {
                if e.gap >= *lo && e.gap < *hi {
                    if let Some(x) = sums.get_mut(e.weight * NEAR.len() + i) {
                        *x = 1.0;
                    }
                }
            }
            Item { day, block, sums }
        })
        .collect();
    boot(&items, |s| {
        let mut out = Vec::new();
        for row in 0..2 {
            let ratios: Vec<f64> = s
                .chunks_exact(NEAR.len())
                .map(|w| match w.get(3 * row..3 * row + 3) {
                    Some([l, m, r]) => 2.0 * m / (l + r),
                    _ => f64::NAN,
                })
                .collect();
            let of = |i: usize| ratios.get(i).copied().unwrap_or(f64::NAN);
            out.extend([of(0), of(1), of(2), of(2) / of(0)]);
        }
        out
    })
}

fn crowd_text(out: &mut String, name: &str, set: &[&End], e: &[Est]) {
    for (row, at, first) in [("4.75-5.25", 0, 0), ("3.25-3.5", 4, 3)] {
        let counts: Vec<Vec<usize>> = (0..3)
            .map(|w| {
                NEAR.iter()
                    .skip(first)
                    .take(3)
                    .map(|(lo, hi)| {
                        set.iter()
                            .filter(|x| x.weight == w && x.gap >= *lo && x.gap < *hi)
                            .count()
                    })
                    .collect()
            })
            .collect();
        let get = |i: usize| e.get(at + i).map_or_else(String::new, Est::text);
        let _ = writeln!(
            out,
            "{name} ends at {row}: counts left/middle/right by weight 0 {:?}, <0.25 {:?}, 0.25+ {:?}; ratio at weight 0 {}, <0.25 {}, 0.25+ {}; 0.25+ over 0 {}",
            counts.first().unwrap_or(&Vec::new()),
            counts.get(1).unwrap_or(&Vec::new()),
            counts.get(2).unwrap_or(&Vec::new()),
            get(0),
            get(1),
            get(2),
            get(3),
        );
    }
}

fn largest<T>(set: &[&T], key: impl Fn(&T) -> String) -> (String, usize) {
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    for x in set {
        *count.entry(key(x)).or_default() += 1;
    }
    count
        .into_iter()
        .max_by_key(|x| x.1)
        .unwrap_or((String::new(), 0))
}

fn gap_bin(g: f64) -> usize {
    [3.0, 4.0, 5.0, 6.0, 8.0]
        .iter()
        .filter(|&&x| g >= x)
        .count()
}

fn cells(out: &mut String, name: &str, set: &[&Event]) {
    let _ = writeln!(
        out,
        "{name}: weight\tgap\tevents\tR an event\tlots\twon of 100\tmed MPU %\tfurthest beyond the entry in 10 s, % 50/90"
    );
    for (w, weight) in WEIGHTS.iter().enumerate() {
        for (g, label) in GAPS.iter().enumerate() {
            let v: Vec<&&Event> = set
                .iter()
                .filter(|e| e.weight == w && e.gap.is_some_and(|x| gap_bin(x) == g))
                .collect();
            let lots: Vec<&Lot> = v.iter().flat_map(|e| &e.lots).collect();
            let mae: Vec<f64> = lots.iter().map(|l| l.mae).collect();
            let beyond: Vec<f64> = lots.iter().map(|l| l.beyond).collect();
            let _ = writeln!(
                out,
                "  {weight}\t{label}\t{}\t{:+.3}\t{}\t{:.1}\t{:.2}\t{:.2}/{:.2}",
                v.len(),
                v.iter().map(|e| e.r()).sum::<f64>() / n(v.len()),
                lots.len(),
                100.0 * n(lots.iter().filter(|l| l.usd > 0.0).count()) / n(lots.len()),
                quantile(&mae, 0.5),
                quantile(&beyond, 0.5),
                quantile(&beyond, 0.9),
            );
        }
    }
}

/// The live events of coins that stood off their index before the blow (a gap under 5) against the rest.
fn stood_off(out: &mut String, live: &[&Event]) {
    let items: Vec<Item> = live
        .iter()
        .filter_map(|e| {
            let under = e.gap? < 5.0;
            let (day, block) = clusters(&e.order.coin, e.order.send);
            let mut sums = vec![0.0; 4];
            if let Some([count, r]) = sums.get_mut(if under { 0..2 } else { 2..4 }) {
                *count = 1.0;
                *r = e.r();
            }
            Some(Item { day, block, sums })
        })
        .collect();
    let under = live
        .iter()
        .filter(|e| e.gap.is_some_and(|g| g < 5.0))
        .count();
    let e = boot(&items, |s| match s {
        [a, ra, b, rb] => vec![ra / a, rb / b, ra / a - rb / b],
        _ => vec![],
    });
    let get = |i: usize| e.get(i).map_or_else(String::new, Est::text);
    let _ = writeln!(
        out,
        "live events under a gap of 5: {under} of {}; R an event {} against {} for the rest; difference {}",
        items.len(),
        get(0),
        get(1),
        get(2)
    );
}

fn table(all: &[(u32, Vec<Event>)]) -> String {
    let mut t = String::from(
        "cell\tcoin\tsd\tt_blow\tsend\tprice\tref_price\tblow\tgap\tgap_before\tweight\tfine\tr\tlots\n",
    );
    let text = |x: Option<f64>| x.map_or_else(|| "-".into(), |x| format!("{x:.4}"));
    for (cell, events) in all {
        for e in events {
            let o = &e.order;
            let _ = writeln!(
                t,
                "{cell}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.4}\t{}",
                o.coin,
                o.sd,
                o.t_blow,
                o.send,
                o.price,
                o.reference,
                o.blow,
                text(e.gap),
                text(e.gap_before),
                WEIGHTS.get(e.weight).copied().unwrap_or("?"),
                u8::from(e.fine),
                e.r(),
                e.lots.len(),
            );
        }
    }
    t
}

pub(super) fn run(a: &Args) -> Result<String> {
    let weights = weights(a)?;
    let mut all = Vec::new();
    for (cell, want) in CELLS {
        let (lots, lost) = filled(a, cell)?;
        let list = events(lots);
        ensure!(
            list.len() == want && lost == 0,
            "the gate of B: cell {cell} gives {} events ({lost} fills with no order) against {want}",
            list.len()
        );
        let mut jobs: BTreeMap<String, Vec<(Order, Vec<Lot>)>> = BTreeMap::new();
        for x in list {
            jobs.entry(x.0.coin.clone()).or_default().push(x);
        }
        let jobs: Vec<_> = jobs.into_iter().collect();
        let events: Vec<Event> =
            by_key(&jobs, a.threads, |coin, list| read(a, &weights, coin, list))
                .into_iter()
                .flatten()
                .collect();
        all.push((cell, events));
    }
    let of = |cell: u32| -> Vec<&Event> {
        all.iter()
            .filter(|x| x.0 == cell)
            .flat_map(|x| &x.1)
            .collect()
    };
    let (live, wide) = (of(LIVE), of(WIDE));
    let fine: Vec<&Event> = wide.iter().copied().filter(|e| e.fine).collect();
    let (ends, no_row) = ends(a, &weights)?;
    let ends: Vec<&End> = ends.iter().collect();

    let mut out = String::from("B. gate: cell 1700 1 344 events, cell 1701 2 836\n");
    for (name, set) in [("live 1700", &live), ("1701", &wide)] {
        let count = |w: usize| set.iter().filter(|e| e.weight == w).count();
        let _ = writeln!(
            out,
            "{name}: no index row under 2 s at the send {}; weight not known {}; events by weight 0 {}, <0.25 {}, 0.25+ {}; fine step {}",
            set.iter().filter(|e| e.gap.is_none()).count(),
            count(3),
            count(0),
            count(1),
            count(2),
            set.iter().filter(|e| e.fine).count()
        );
    }

    let first = crowd(&ends);
    let _ = writeln!(out, "ends: blows {ENDS}, no index row under 2 s {no_row}");
    crowd_text(&mut out, "all", &ends, &first);
    let main = second(&wide);
    second_text(&mut out, "1701 every contract", &main);
    write(&a.out, "b-borders.tsv", &border_table(&main))?;

    let ratio = first.get(3).cloned().unwrap_or_default();
    let p_ends = ratio.p(1.0);
    let p_r = main.step.p(0.0).max(main.diff.p(0.0));
    let (level_ends, level_r) = holm(p_ends, p_r);
    let (lo, hi) = ratio.band(level_ends);
    let ends_word = if lo > 1.0 || hi < 1.0 {
        "a border"
    } else if lo >= 0.75 && hi <= 1.33 {
        "none"
    } else {
        "not decidable"
    };
    let _ = writeln!(
        out,
        "WORD B1 (ends): {ends_word}; 0.25+ over 0 {:.2}, at Holm level {level_ends} [{lo:.2}; {hi:.2}], p {p_ends:.4}",
        ratio.point
    );
    let (lo, hi) = main.step.band(level_r);
    let r_word = if main.largest && p_r <= level_r {
        "the exchange's rule"
    } else if lo >= -HALF_R && hi <= HALF_R {
        "our grid's number"
    } else {
        "not decidable"
    };
    let _ = writeln!(
        out,
        "WORD B2 (R): {r_word}; step {:+.3} at Holm level {level_r} [{lo:+.3}; {hi:+.3}], p step {:.4}, p less weight 0 {:.4}; sees {:.2} R, the difference {:.2} R (2.8 se)",
        main.step.point,
        main.step.p(0.0),
        main.diff.p(0.0),
        2.8 * main.step.se(),
        2.8 * main.diff.se()
    );

    let live_fit = second(&live);
    second_text(&mut out, "row: live 1700", &live_fit);
    write(&a.out, "b-borders-live.tsv", &border_table(&live_fit))?;
    second_text(&mut out, "row: 1701 fine step", &second(&fine));
    let inside: Vec<&Event> = wide
        .iter()
        .copied()
        .filter(|e| fitted(e).is_some())
        .collect();
    type Key = fn(&Event) -> String;
    let keys: [(&str, Key); 2] = [
        ("coin", |e| e.order.coin.clone()),
        ("day", |e| e.order.send.div_euclid(DAY_MS).to_string()),
    ];
    for (what, key) in keys {
        let (top, k) = largest(&inside, key);
        let rest: Vec<&Event> = wide.iter().copied().filter(|e| key(e) != top).collect();
        second_text(
            &mut out,
            &format!("1701 without the largest {what} ({top}, {k} events)"),
            &second(&rest),
        );
    }
    let near: Vec<&End> = ends
        .iter()
        .copied()
        .filter(|e| e.weight < 3 && e.gap >= 4.25 && e.gap < 5.75)
        .collect();
    type EndKey = fn(&End) -> String;
    let keys: [(&str, EndKey); 2] = [
        ("coin", |e| e.coin.clone()),
        ("day", |e| e.t.div_euclid(DAY_MS).to_string()),
    ];
    for (what, key) in keys {
        let (top, k) = largest(&near, key);
        let rest: Vec<&End> = ends.iter().copied().filter(|e| key(e) != top).collect();
        crowd_text(
            &mut out,
            &format!("without the largest {what} ({top}, {k} ends at 4.25-5.75)"),
            &rest,
            &crowd(&rest),
        );
    }
    stood_off(&mut out, &live);
    for (name, set) in [("1701", &wide), ("live 1700", &live)] {
        cells(&mut out, &format!("{name} all"), set);
        for (side, sd) in [("buys", 1i8), ("sells", -1)] {
            let s: Vec<&Event> = set.iter().copied().filter(|e| e.order.sd == sd).collect();
            cells(&mut out, &format!("{name} {side}"), &s);
        }
        let before: Vec<f64> = set.iter().filter_map(|e| e.gap_before).collect();
        let _ = writeln!(
            out,
            "{name}: the gap at the reference price before the blow 10/50/90: {:.2}/{:.2}/{:.2}",
            quantile(&before, 0.1),
            quantile(&before, 0.5),
            quantile(&before, 0.9)
        );
    }
    write(&a.out, "b-events.tsv", &table(&all))?;
    Ok(out)
}
