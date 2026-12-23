//! Our own lots of cell 1504 beside their sticks: the farthest price against (МПУ), and by the age of the stick when it made the extreme our order rests at. `R` = the lot's net over its stop distance; a count
//! "a grid" is the sum over the grids / their number. Rows, no word.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

use anyhow::Result;

use super::ceiling::q;
use super::read::{block, pct, share, One, ReadArgs, DAY_MS};
use super::store::LOTS;
use crate::wickentry::newhighs::stats::{quantile, ranks, Rng};
use crate::wickentry::newhighs::tsv;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, i64_from_f64, usize_from_f64};

/// The exit code of a stop.
const HOW_STOP: i64 = 4;
/// A lot «filled at once»: within the flight of its arrival, ms.
const AT_ONCE_MS: i64 = 4;
const DRAWS: usize = 4_000;

struct Order {
    t_blow: i64,
    t_order: i64,
    price: f64,
}

struct Lot<'a> {
    stick: &'a One,
    t_in: i64,
    r: f64,
    held_ms: i64,
    stopped: bool,
    at_once: bool,
    /// the order's price, x1e8
    price: i64,
    /// the farthest price against, bps of the entry
    mae_bps: f64,
}

impl Lot<'_> {
    /// From the start of the stick to the first print that reached the order's price.
    fn age(&self) -> Option<i64> {
        let s = self.stick;
        s.records
            .iter()
            .find(|x| s.d * (x.1 - self.price) >= 0)
            .map(|x| x.0 - s.stick.t0)
    }

    /// The way of the order's price, a share.
    fn way(&self) -> f64 {
        f64_from_i64(self.stick.d * (self.price - self.stick.ref_p))
            / f64_from_i64(self.stick.ref_p)
    }
}

fn joined<'a>(all: &'a [One], a: &ReadArgs) -> Result<(Vec<Lot<'a>>, usize)> {
    let mut orders: HashMap<(String, String, i64), Vec<Order>> = HashMap::new();
    for path in &a.orders {
        let phase = path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|p| p.to_str())
            .unwrap_or("")
            .trim_start_matches('p')
            .to_string();
        for r in tsv::read(path)?.rows() {
            orders
                .entry((phase.clone(), r.str("coin").to_string(), r.i("sd")))
                .or_default()
                .push(Order {
                    t_blow: r.i("t_blow_ms"),
                    t_order: r.i("t_order_ms"),
                    price: r.f("price").unwrap_or(0.0),
                });
        }
    }
    let stick: BTreeMap<(&str, i64, i64), &One> = all
        .iter()
        .filter(|s| s.list == LOTS)
        .map(|s| ((s.sym.as_str(), s.t_blow, -s.d), s))
        .collect();
    let (mut out, mut unmatched) = (Vec::new(), 0usize);
    for r in tsv::read(&a.lots)?.rows() {
        if r.str("coin") == "LYNUSDT" {
            continue;
        }
        let order_px = r.f("order_px").unwrap_or(0.0);
        let risk = (order_px - r.f("stop_px").unwrap_or(0.0)).abs() / order_px;
        let t_in = r.i("t_in_ms");
        let found = orders
            .get(&(
                r.str("phase").to_string(),
                r.str("coin").to_string(),
                r.i("sd"),
            ))
            .and_then(|v| {
                v.iter()
                    .filter(|o| {
                        o.t_order <= t_in
                            && t_in - o.t_blow < 600_000
                            && (o.price - order_px).abs() <= 1e-9 * order_px
                    })
                    .max_by_key(|o| o.t_order)
            })
            .and_then(|o| stick.get(&(r.str("coin"), o.t_blow, r.i("sd"))).copied());
        let Some(s) = found else {
            unmatched += 1;
            continue;
        };
        out.push(Lot {
            stick: s,
            t_in,
            r: r.f("net_real").unwrap_or(0.0) / risk,
            held_ms: r.i("t_out_ms") - t_in,
            stopped: r.i("how") == HOW_STOP,
            at_once: t_in - r.i("t_arrive_ms") <= AT_ONCE_MS,
            price: i64_from_f64((order_px * 1e8).round()),
            mae_bps: r.f("mae_bps").unwrap_or(0.0).abs(),
        });
    }
    Ok((out, unmatched))
}

fn bin(stops: f64) -> &'static str {
    if stops < 0.25 {
        "1 under 0.25"
    } else if stops < 1.0 {
        "2 0.25-1"
    } else {
        "3 1 and more"
    }
}

/// R a lot and its 95 % band over 3-day blocks (seed 1).
fn band(lots: &[&Lot]) -> (f64, f64, f64) {
    let mut by_block: BTreeMap<i64, (f64, usize)> = BTreeMap::new();
    for l in lots {
        let c = by_block
            .entry(block(l.t_in.div_euclid(DAY_MS)))
            .or_default();
        c.0 += l.r;
        c.1 += 1;
    }
    let blocks: Vec<(f64, usize)> = by_block.into_values().collect();
    let mean = |v: (f64, usize)| v.0 / f64_from_usize(v.1.max(1));
    let total = blocks.iter().fold((0.0, 0), |a, c| (a.0 + c.0, a.1 + c.1));
    let mut rng = Rng(1);
    let mut draws = Vec::with_capacity(DRAWS);
    if !blocks.is_empty() {
        for _ in 0..DRAWS {
            let mut t = (0.0, 0);
            for _ in 0..blocks.len() {
                if let Some(c) = blocks.get(rng.below(blocks.len())) {
                    t = (t.0 + c.0, t.1 + c.1);
                }
            }
            draws.push(mean(t));
        }
    }
    draws.sort_by(f64::total_cmp);
    (
        mean(total),
        quantile(&draws, 0.025).unwrap_or(f64::NAN),
        quantile(&draws, 0.975).unwrap_or(f64::NAN),
    )
}

/// The lots by the fifth of the stick's age at the order's extreme (ranks over all lots), by side and by how soon they filled.
fn by_age(lots: &[Lot], grids: f64) -> String {
    let aged: Vec<(&Lot, i64)> = lots.iter().filter_map(|l| Some((l, l.age()?))).collect();
    let r = ranks(&aged.iter().map(|x| f64_from_i64(x.1)).collect::<Vec<_>>());
    let fifth: Vec<usize> = r
        .iter()
        .map(|r| {
            usize_from_f64((5.0 * (r + 0.5) / f64_from_usize(aged.len().max(1))).floor()).min(4)
        })
        .collect();
    let mut out = String::from("fifth\tage_ms_from\tage_ms_to\tside\tfill\tlots_a_grid\tstopped_within_1s_pct\tstopped_pct\tR_a_lot\tlo\thi\tR_a_grid\n");
    for f in [None, Some(0), Some(1), Some(2), Some(3), Some(4)] {
        for (side, want) in [("both", None), ("long", Some(-1)), ("short", Some(1))] {
            for (fill, once) in [
                ("all", None),
                ("at_once", Some(true)),
                ("later", Some(false)),
            ] {
                let got: Vec<(&Lot, i64)> = aged
                    .iter()
                    .zip(&fifth)
                    .filter(|((l, _), &k)| {
                        f.is_none_or(|f| f == k)
                            && want.is_none_or(|d| l.stick.d == d)
                            && once.is_none_or(|o| l.at_once == o)
                    })
                    .map(|(x, _)| *x)
                    .collect();
                if got.is_empty() {
                    continue;
                }
                let n = got.len();
                let these: Vec<&Lot> = got.iter().map(|x| x.0).collect();
                let fast = these
                    .iter()
                    .filter(|l| l.stopped && l.held_ms <= 1_000)
                    .count();
                let stopped = these.iter().filter(|l| l.stopped).count();
                let (mean, lo, hi) = band(&these);
                let _ = writeln!(
                    out,
                    "{}\t{}\t{}\t{side}\t{fill}\t{:.2}\t{}\t{}\t{mean:.3}\t{lo:.3}\t{hi:.3}\t{:.1}",
                    f.map_or_else(|| "all".to_string(), |f| (f + 1).to_string()),
                    got.iter().map(|x| x.1).min().unwrap_or(0),
                    got.iter().map(|x| x.1).max().unwrap_or(0),
                    f64_from_usize(n) / grids,
                    pct(share(fast, n)),
                    pct(share(stopped, n)),
                    these.iter().map(|l| l.r).sum::<f64>() / grids
                );
            }
        }
    }
    let _ = writeln!(out, "# lots {} with an age of {}", aged.len(), lots.len());
    out
}

/// `(МПУ and where the fill stood, the lots by the age of the stick)`.
pub fn tables(all: &[One], a: &ReadArgs) -> Result<String> {
    let (lots, unmatched) = joined(all, a)?;
    let grids = f64_from_usize(a.orders.len().max(1));
    // (group, bin, side) -> (lots, R, won)
    let mut t: BTreeMap<(&str, &str, &str), (usize, f64, usize)> = BTreeMap::new();
    let (mut fast, mut fast_r) = (0usize, 0.0f64);
    let mut shares: Vec<f64> = Vec::new();
    for l in &lots {
        let against = l.mae_bps / 1e4 / l.way();
        shares.push(against);
        if l.stopped && l.held_ms <= 1_000 {
            fast += 1;
            fast_r += l.r;
        }
        // none against before the exit: the order's extreme was the last one for this lot
        let mpu = if against <= 0.0 {
            "0 never beyond"
        } else {
            bin(against * 4.0)
        };
        // a stick is over half way back: a fill after that is a later move to the same price
        let when = if l.t_in > l.stick.stick.t_end {
            "after the stick's end"
        } else {
            "inside the stick"
        };
        let side = if l.stick.rise() { "short" } else { "long" };
        for side in ["both", side] {
            for (group, key) in [("mpu_stops", mpu), ("filled", when), ("all", "all")] {
                let c = t.entry((group, key, side)).or_default();
                c.0 += 1;
                c.1 += l.r;
                c.2 += usize::from(l.r > 0.0);
            }
        }
    }
    let mut out = String::from("group\tbin\tside\tlots_a_grid\tR_a_grid\tR_a_lot\twon_pct\n");
    for ((group, key, side), (n, sum, won)) in &t {
        let _ = writeln!(
            out,
            "{group}\t{key}\t{side}\t{:.2}\t{:.1}\t{:.3}\t{}",
            f64_from_usize(*n) / grids,
            sum / grids,
            sum / f64_from_usize(*n),
            pct(share(*won, *n))
        );
    }
    let _ = writeln!(out, "# lots {} in {grids} grids, without a stick {unmatched}; stopped within 1 s: {:.1} a grid, {:.1} R; MPU in shares of the way median {:.3}, p75 {:.3}, p90 {:.3}",
        lots.len() + unmatched, f64_from_usize(fast) / grids, fast_r / grids, q(&mut shares, 0.5), q(&mut shares, 0.75), q(&mut shares, 0.9));
    out.push('\n');
    out.push_str(&by_age(&lots, grids));
    Ok(out)
}
