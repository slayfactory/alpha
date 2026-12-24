//! The blind tables of step 0: counts by wall, place and side, the orders resting at once over all coins, and the rows of the fills and touches. No R and no $.

use super::machine::{End, Order, FLIGHT_MS};
use super::{split, wall_name, PLACES, VARIANTS, WALLS};
use crate::wickentry::newhighs::bound::num;
use crate::wickentry::newhighs::event::DAY_MS;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, usize_from_f64};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

/// A lot of the live rule is remembered this long after it left.
const LIVE_AFTER_MS: i64 = 60_000;
const BOUND_GROUPS: [&str; 3] = ["10", "15", "other"];
const SIDE_NAMES: [(i8, &str); 3] = [(0, "both"), (1, "fall"), (-1, "rise")];

/// The live rule's lots by (coin, side): (fill, exit + 60 s, grid).
pub type LiveLots = HashMap<(String, i8), Vec<(i64, i64, i64)>>;

/// Was the live rule in this coin and side at `t`: (on the first grid, on any grid).
pub fn live_at(lots: &LiveLots, sym: &str, sd: i8, t: i64) -> (bool, bool) {
    let mut out = (false, false);
    for &(a, b, grid) in lots.get(&(sym.to_string(), sd)).into_iter().flatten() {
        if t >= a && t <= b + LIVE_AFTER_MS {
            out.1 = true;
            out.0 |= grid == 0;
        }
    }
    out
}

/// How far the mark walked the blow's way between the arming and the fill, %.
pub fn walk(o: &Order) -> Option<f64> {
    (o.arm_mark > 0 && o.fill_mark > 0).then(|| {
        -f64::from(o.sd) * (f64_from_i64(o.fill_mark) - f64_from_i64(o.arm_mark))
            / f64_from_i64(o.arm_mark)
            * 100.0
    })
}

/// An order with whose it is.
#[derive(Clone, Debug)]
pub struct Held {
    pub coin: usize,
    pub order: Order,
}

/// What the workers keep of their coins.
#[derive(Default)]
pub struct Tally {
    pub coin: usize,
    pub bound: f64,
    /// by variant and side (0 fall, 1 rise)
    pub cells: Vec<[Cell; 2]>,
    /// the fills and the touches at the price
    pub rows: Vec<Held>,
    /// the orders refused at their arrival
    pub refused: Vec<Held>,
    pub signals: [u64; 2],
    pub missing_days: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Cell {
    pub sent: u64,
    pub priced: u64,
    pub refused: u64,
    pub moved: u64,
    pub moves: u64,
    pub moves_refused: u64,
    pub filled: u64,
    pub at_price_only: u64,
    pub at_price_any: u64,
    /// (armed there, gone there), ms; an order refused never rested
    pub resting: Vec<(i64, i64)>,
}

impl Tally {
    pub fn new(coin: usize, bound: f64) -> Tally {
        Tally {
            coin,
            bound,
            cells: (0..VARIANTS).map(|_| Default::default()).collect(),
            ..Tally::default()
        }
    }

    pub fn take(&mut self, done: &[Order]) {
        for o in done {
            let side = usize::from(o.sd < 0);
            let Some(c) = self.cells.get_mut(o.variant).and_then(|x| x.get_mut(side)) else {
                continue;
            };
            c.sent += 1;
            c.priced += u64::from(o.priced);
            c.refused += u64::from(o.end == End::Refused);
            c.moved += u64::from(o.moves > 0);
            c.moves += u64::from(o.moves);
            c.moves_refused += u64::from(o.moves_refused);
            let filled = o.end == End::Filled;
            c.filled += u64::from(filled);
            c.at_price_any += u64::from(o.at_price);
            c.at_price_only += u64::from(o.at_price && !filled);
            if o.end != End::Refused && o.end_t > o.arm_t + FLIGHT_MS {
                c.resting.push((o.arm_t + FLIGHT_MS, o.end_t));
            }
            if o.end == End::Refused {
                self.refused.push(Held {
                    coin: self.coin,
                    order: *o,
                });
            }
            if filled || o.at_price {
                self.rows.push(Held {
                    coin: self.coin,
                    order: *o,
                });
            }
        }
    }
}

/// How many orders rest at once: the ms with any, the share of them with more than two, the 95th of 100 and the most.
pub fn at_once(spans: &[(i64, i64)]) -> (i64, Option<f64>, usize, usize) {
    let mut edges: Vec<(i64, i64)> = Vec::with_capacity(spans.len() * 2);
    for &(a, b) in spans {
        edges.push((a, 1));
        edges.push((b, -1));
    }
    // an end before a start of the same ms
    edges.sort_unstable();
    let mut by_count: Vec<i64> = Vec::new();
    let (mut n, mut from) = (0i64, 0i64);
    for (t, step) in edges {
        let k = usize::try_from(n).unwrap_or(0);
        if k > 0 && t > from {
            if by_count.len() <= k {
                by_count.resize(k + 1, 0);
            }
            if let Some(x) = by_count.get_mut(k) {
                *x += t - from;
            }
        }
        n += step;
        from = t;
    }
    let total: i64 = by_count.iter().sum();
    let over: i64 = by_count.iter().skip(3).sum();
    let share = (total > 0).then(|| f64_from_i64(over) / f64_from_i64(total));
    let mut seen = 0;
    let mut p95 = 0;
    for (k, &ms) in by_count.iter().enumerate() {
        seen += ms;
        if f64_from_i64(seen) >= 0.95 * f64_from_i64(total) && total > 0 {
            p95 = k;
            break;
        }
    }
    (total, share, p95, by_count.len().saturating_sub(1))
}

fn at_share(v: &mut [f64], q: f64) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    let last = v.len().checked_sub(1)?;
    v.get(usize_from_f64((q * f64_from_usize(last)).round()))
        .copied()
}

fn group(bound: f64) -> usize {
    if (bound - 0.10).abs() < 1e-9 {
        0
    } else if (bound - 0.15).abs() < 1e-9 {
        1
    } else {
        2
    }
}

/// The name of the largest key and its count.
fn top<K: std::fmt::Display + Ord>(by: &BTreeMap<K, u64>) -> (String, u64) {
    by.iter()
        .max_by_key(|x| *x.1)
        .map_or((String::new(), 0), |(k, n)| (k.to_string(), *n))
}

pub struct Tables {
    pub counts: String,
    pub by_bound: String,
    pub at_once: String,
    pub rows: String,
    pub refused: String,
}

pub fn tables(tallies: &[Tally], names: &[String], live: &LiveLots) -> Tables {
    let mut counts = String::from(
        "wall\tplace_pct\tside\tarming_prints\tsent\tpriced\trefused\tmoved_orders\tmoves\tmoves_refused\ttouched\tfilled\tat_price_only\tat_price_any\tfill_ms_p10\tfill_ms_med\tfill_ms_p90\tmark_walk_med_pct\tmark_walk_p90_pct\tcoins\tdays\tcoin_days\ttop_coin\ttop_coin_fills\ttop_day\ttop_day_fills\tlive_first_grid\tlive_any_grid\n",
    );
    let mut by_bound = String::from("wall\tplace_pct\tbounds\tsent\tfilled\n");
    let mut once =
        String::from("wall\tplace_pct\torders\tms_with_any\tshare_over_two\tp95\tmost\n");
    let mut rows = String::from(
        "coin\twall\tplace_pct\tsd\tarm_ms\tend_ms\tend\tprice\tarm_mark\trow_stamp\tfill_mark\twall_px\tfill_px\tstop\tmoves\tat_price\tmark_walk_pct\tlive_first_grid\tlive_any_grid\tout_ms\tmoves_refused\tat_ms\n",
    );
    for v in 0..VARIANTS {
        let (w, q) = split(v);
        let (name, place) = (wall_name(w), PLACES.get(q).copied().unwrap_or(0.0) * 100.0);
        let on: Vec<&Tally> = tallies
            .iter()
            .filter(|x| super::wall_bound(w, x.bound).is_some())
            .collect();
        for (sd, label) in SIDE_NAMES {
            let sides: &[usize] = match sd {
                1 => &[0],
                -1 => &[1],
                _ => &[0, 1],
            };
            let cells: Vec<&Cell> = on
                .iter()
                .flat_map(|x| sides.iter().filter_map(|&s| x.cells.get(v)?.get(s)))
                .collect();
            let sum = |f: &dyn Fn(&Cell) -> u64| cells.iter().map(|c| f(c)).sum::<u64>();
            let signals: u64 = on
                .iter()
                .flat_map(|x| sides.iter().filter_map(|&s| x.signals.get(s)))
                .sum();
            let held: Vec<&Held> = on
                .iter()
                .flat_map(|x| &x.rows)
                .filter(|h| h.order.variant == v && (sd == 0 || h.order.sd == sd))
                .collect();
            let fills: Vec<&&Held> = held.iter().filter(|h| h.order.end == End::Filled).collect();
            let mut ms: Vec<f64> = fills
                .iter()
                .map(|h| f64_from_i64(h.order.end_t - h.order.arm_t))
                .collect();
            let mut walked: Vec<f64> = fills.iter().filter_map(|h| walk(&h.order)).collect();
            let (mut coins, mut days, mut coin_days) =
                (BTreeMap::new(), BTreeMap::new(), BTreeSet::new());
            let (mut live0, mut live1) = (0u64, 0u64);
            for h in &fills {
                let sym = names.get(h.coin).map_or("", String::as_str);
                let day = h.order.end_t.div_euclid(DAY_MS);
                *coins.entry(sym).or_insert(0u64) += 1;
                *days.entry(day).or_insert(0u64) += 1;
                coin_days.insert((h.coin, day));
                let got = live_at(live, sym, h.order.sd, h.order.end_t);
                live0 += u64::from(got.0);
                live1 += u64::from(got.1);
            }
            let (coin, coin_n) = top(&coins);
            let (day, day_n) = top(&days);
            let (filled, at_only) = (sum(&|c| c.filled), sum(&|c| c.at_price_only));
            let _ = writeln!(
                counts,
                "{name}\t{place}\t{label}\t{signals}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{filled}\t{at_only}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{coin}\t{coin_n}\t{day}\t{day_n}\t{live0}\t{live1}",
                sum(&|c| c.sent),
                sum(&|c| c.priced),
                sum(&|c| c.refused),
                sum(&|c| c.moved),
                sum(&|c| c.moves),
                sum(&|c| c.moves_refused),
                filled + at_only,
                sum(&|c| c.at_price_any),
                num(at_share(&mut ms, 0.1)),
                num(at_share(&mut ms, 0.5)),
                num(at_share(&mut ms, 0.9)),
                num(at_share(&mut walked, 0.5)),
                num(at_share(&mut walked, 0.9)),
                coins.len(),
                days.len(),
                coin_days.len(),
            );
        }
        for (g, label) in BOUND_GROUPS.iter().enumerate() {
            let cells: Vec<&Cell> = on
                .iter()
                .filter(|x| group(x.bound) == g)
                .flat_map(|x| x.cells.get(v).into_iter().flatten())
                .collect();
            let _ = writeln!(
                by_bound,
                "{name}\t{place}\t{label}\t{}\t{}",
                cells.iter().map(|c| c.sent).sum::<u64>(),
                cells.iter().map(|c| c.filled).sum::<u64>()
            );
        }
        let spans: Vec<(i64, i64)> = on
            .iter()
            .flat_map(|x| x.cells.get(v).into_iter().flatten())
            .flat_map(|c| c.resting.iter().copied())
            .collect();
        let (ms, share, p95, most) = at_once(&spans);
        let _ = writeln!(
            once,
            "{name}\t{place}\t{}\t{ms}\t{}\t{p95}\t{most}",
            spans.len(),
            num(share)
        );
    }
    for t in tallies {
        for h in &t.rows {
            let o = &h.order;
            let (w, q) = split(o.variant);
            let sym = names.get(h.coin).map_or("", String::as_str);
            let got = live_at(live, sym, o.sd, o.end_t);
            let end = match o.end {
                End::Filled => "filled",
                End::Refused => "refused",
                End::Wave => "wave",
                End::Resting => "resting",
            };
            let _ = writeln!(
                rows,
                "{sym}\t{}\t{}\t{}\t{}\t{}\t{end}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                wall_name(w.min(WALLS.len() - 1)),
                PLACES.get(q).copied().unwrap_or(0.0) * 100.0,
                o.sd,
                o.arm_t,
                o.end_t,
                o.price,
                o.arm_mark,
                o.stamp,
                o.fill_mark,
                o.wall,
                o.fill_px,
                o.stop,
                o.moves,
                u8::from(o.at_price),
                num(walk(o)),
                u8::from(got.0),
                u8::from(got.1),
                o.out_t,
                o.moves_refused,
                o.at_t
            );
        }
    }
    let refused = refused_rows(tallies, names);
    Tables {
        refused,
        counts,
        by_bound,
        at_once: once,
        rows,
    }
}

fn refused_rows(tallies: &[Tally], names: &[String]) -> String {
    let mut out = String::from("coin\twall\tplace_pct\tsd\tarm_ms\tend_ms\tprice\n");
    for h in tallies.iter().flat_map(|t| &t.refused) {
        let o = &h.order;
        let (w, q) = split(o.variant);
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}",
            names.get(h.coin).map_or("", String::as_str),
            wall_name(w),
            PLACES.get(q).copied().unwrap_or(0.0) * 100.0,
            o.sd,
            o.arm_t,
            o.end_t,
            o.price
        );
    }
    out
}
