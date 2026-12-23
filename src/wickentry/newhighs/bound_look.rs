//! `new-highs bound`, step 2 of PS-1532 (built because step 1 passed its gate): a look, no word, no money beyond the lots already counted.
//! (a) the live rule's own lots (`lots.tsv` of `book flight --lots`) by the distance of their blow's extreme from the bound: within 0.5 % of it against the rest — lots, R a lot, won, stops.
//! (b) a limit resting 0.1 % before the bound: how many blows touch it, and how far the price came back within 1 and 10 s against how far it went on; the same at the placebo bound of 12.5 %.

use super::bound::{bound_price, centre_bound, num, Blow};
use super::event::DAY_MS;
use super::stats::{Rng, SEED};
use super::tsv;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, usize_from_f64};
use crate::wickwalk::tape::CoinTape;
use anyhow::Result;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// A lot's blow is at the bound when its `d` is within this of it, % of the bound's price.
const AT_PCT: f64 = 0.5;
/// The limit of (b) rests this far before the bound.
const BEFORE: f64 = 0.001;
const HORIZONS_MS: [i64; 2] = [1_000, 10_000];
const WINDOW_MS: i64 = 1_000;
/// The exit code of a stop.
const HOW_STOP: i64 = 4;
/// The round trip's fees of the engine's sizing, a fraction: a lot's risk is its stop's distance and these.
const FEES: f64 = 0.000_49;
/// The order of a lot and the blow of the list are one when their blows start this close, ms.
const SAME_MS: i64 = 2_000;
const DRAWS: usize = 5_000;

/// R of a lot: its net over the distance of its stop with the fees.
pub fn r_of(net: f64, p_in: f64, stop: f64) -> Option<f64> {
    let risk = (p_in - stop).abs() / p_in + FEES;
    (p_in > 0.0 && stop > 0.0).then(|| net / risk)
}

struct LotRow {
    phase: i64,
    day: i64,
    sd: i8,
    r: f64,
    won: bool,
    stop: bool,
    /// `d` of the lot's blow from the coin's bound; `None` = no blow of the counted list is the lot's
    d: Option<f64>,
}

fn lot_rows(lots: &Path, orders: &[PathBuf], blows: &[Blow]) -> Result<Vec<LotRow>> {
    let mut blow_of: HashMap<(i64, String, i64, i64, i64), i64> = HashMap::new();
    for path in orders {
        let t = tsv::read(path)?;
        t.require(&["cell", "phase", "coin", "sd", "t_blow_ms", "t_gone_ms"])?;
        for r in t.rows() {
            let key = (
                r.i("cell"),
                r.str("coin").to_string(),
                r.i("phase"),
                r.i("sd"),
                r.i("t_gone_ms"),
            );
            blow_of.insert(key, r.i("t_blow_ms"));
        }
    }
    let mut by_sym: HashMap<(&str, i8), Vec<&Blow>> = HashMap::new();
    for b in blows {
        by_sym.entry((b.sym.as_str(), b.sd)).or_default().push(b);
    }
    let t = tsv::read(lots)?;
    t.require(&[
        "cell", "phase", "coin", "sd", "t_in_ms", "how", "p_in", "stop_px", "net_real",
    ])?;
    let mut out = Vec::new();
    for r in t.rows() {
        let (sym, sd) = (r.str("coin"), if r.i("sd") > 0 { 1i8 } else { -1 });
        let (Some(net), Some(p_in), Some(stop)) = (r.f("net_real"), r.f("p_in"), r.f("stop_px"))
        else {
            continue;
        };
        let Some(rr) = r_of(net, p_in, stop) else {
            continue;
        };
        let key = (
            r.i("cell"),
            sym.to_string(),
            r.i("phase"),
            r.i("sd"),
            r.i("t_in_ms"),
        );
        let t_blow = blow_of.get(&key).copied();
        let d = t_blow.and_then(|t| {
            by_sym
                .get(&(sym, sd))?
                .iter()
                .filter(|b| (b.t_blow - t).abs() <= SAME_MS)
                .min_by_key(|b| (b.t_blow - t).abs())
                .and_then(|b| b.d(0, b.bound))
        });
        out.push(LotRow {
            phase: r.i("phase"),
            day: r.i("t_in_ms").div_euclid(DAY_MS),
            sd,
            r: rr,
            won: net > 0.0,
            stop: r.i("how") == HOW_STOP,
            d,
        });
    }
    Ok(out)
}

/// The 2.5 % and 97.5 % of the mean over draws of the 3-day blocks.
fn interval(rows: &[&LotRow]) -> (Option<f64>, Option<f64>) {
    let mut blocks: BTreeMap<i64, (f64, f64)> = BTreeMap::new();
    for l in rows {
        let slot = blocks.entry(l.day.div_euclid(3)).or_default();
        slot.0 += l.r;
        slot.1 += 1.0;
    }
    let blocks: Vec<(f64, f64)> = blocks.into_values().collect();
    if blocks.len() < 2 {
        return (None, None);
    }
    let mut rng = Rng(SEED);
    let mut draws: Vec<f64> = (0..DRAWS)
        .map(|_| {
            let (mut s, mut n) = (0.0, 0.0);
            for _ in 0..blocks.len() {
                if let Some(&(x, y)) = blocks.get(rng.below(blocks.len())) {
                    s += x;
                    n += y;
                }
            }
            s / n
        })
        .collect();
    draws.sort_by(f64::total_cmp);
    let at = |q: f64| {
        draws
            .get(usize_from_f64((q * f64_from_usize(DRAWS - 1)).round()))
            .copied()
    };
    (at(0.025), at(0.975))
}

fn lots_table(rows: &[LotRow]) -> String {
    let mut s = String::from(
        "side\tpart\tlots_a_grid\tlots_all_grids\tr_a_lot\tr_lo\tr_hi\twon_share\tstop_share\n",
    );
    let grids = f64_from_usize(
        rows.iter()
            .map(|l| l.phase)
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            .max(1),
    );
    for side in ["both", "long", "short"] {
        for part in ["at_bound", "rest", "rest_far", "rest_no_blow", "all"] {
            let set: Vec<&LotRow> = rows
                .iter()
                .filter(|l| side == "both" || (side == "long") == (l.sd > 0))
                .filter(|l| {
                    let at = l.d.is_some_and(|d| d.abs() <= AT_PCT);
                    match part {
                        "at_bound" => at,
                        "rest" => !at,
                        "rest_far" => !at && l.d.is_some(),
                        "rest_no_blow" => l.d.is_none(),
                        _ => true,
                    }
                })
                .collect();
            let n = f64_from_usize(set.len());
            let share = |k: usize| num((n > 0.0).then(|| f64_from_usize(k) / n));
            let (lo, hi) = interval(&set);
            let _ = writeln!(
                s,
                "{side}\t{part}\t{:.2}\t{}\t{}\t{}\t{}\t{}\t{}",
                n / grids,
                set.len(),
                num((n > 0.0).then(|| set.iter().map(|l| l.r).sum::<f64>() / n)),
                num(lo),
                num(hi),
                share(set.iter().filter(|l| l.won).count()),
                share(set.iter().filter(|l| l.stop).count()),
            );
        }
    }
    s
}

/// What a limit at `level` met: whether a print went strictly through it, and by horizon how far the price came back and went on, % of the level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    pub at_ms: i64,
    pub through: bool,
    pub back: [f64; 2],
    pub on: [f64; 2],
    pub last: [f64; 2],
}

/// The first print at or beyond `level` in `[from, till]`, and the prints after it. `sd` = +1 a fall (a buy limit), -1 a rise.
pub fn touch(t: &[i64], p: &[f64], sd: i8, level: f64, from: i64, till: i64) -> Option<Touch> {
    let past = |x: f64| f64::from(sd) * (level - x) / level * 100.0;
    let k = t
        .iter()
        .zip(p)
        .position(|(&t, &x)| t >= from && t <= till && past(x) >= 0.0)?;
    let at_ms = *t.get(k)?;
    let mut out = Touch {
        at_ms,
        through: false,
        back: [0.0; 2],
        on: [0.0; 2],
        last: [0.0; 2],
    };
    for (&tk, &x) in t.iter().zip(p).skip(k) {
        let d = past(x);
        let after = tk - at_ms;
        if tk <= till {
            out.through |= d > 0.0;
        }
        for (h, &horizon) in HORIZONS_MS.iter().enumerate() {
            if after <= horizon {
                if let (Some(b), Some(o), Some(l)) =
                    (out.back.get_mut(h), out.on.get_mut(h), out.last.get_mut(h))
                {
                    *b = b.max(-d);
                    *o = o.max(d);
                    *l = -d;
                }
            }
        }
    }
    Some(out)
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let (a, b) = (v.get(n.checked_sub(1)? / 2)?, v.get(n / 2)?);
    Some(f64::midpoint(*a, *b))
}

fn limit_table(root: &Path, last_day: i64, blows: &[Blow]) -> String {
    let centres = ["own", "12.5_on_all"];
    // (centre, the blow's bound and side) of every touch
    let mut met: Vec<(&str, &Blow, Touch)> = Vec::new();
    let mut tape: Option<(&str, CoinTape)> = None;
    for b in blows {
        if tape.as_ref().is_none_or(|t| t.0 != b.sym) {
            tape = Some((&b.sym, CoinTape::with_last_day(root, &b.sym, last_day)));
        }
        let Some((_, tape)) = tape.as_mut() else {
            continue;
        };
        let Some(mark) = b.refs.first().copied().flatten() else {
            continue;
        };
        let till = b.t_e.max(b.t_blow + WINDOW_MS);
        let end = till + HORIZONS_MS[1] + 1;
        let (sl, _, _) = tape.slice_usd_bm(b.t_blow, end, b.t_blow);
        let p: Vec<f64> = sl.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
        for centre in centres {
            let Some(bound) = centre_bound(centre, b.bound) else {
                continue;
            };
            let level = bound_price(mark, bound, b.sd) * (1.0 + f64::from(b.sd) * BEFORE);
            if let Some(x) = touch(&sl.t, &p, b.sd, level, b.t_blow, till) {
                met.push((centre, b, x));
            }
        }
    }
    let mut s = String::from(
        "side\tbounds\tcentre\tblows\ttouched\tthrough\tmed_back_1s\tmed_on_1s\tback_over_on_1s\tin_favour_1s\tmed_back_10s\tmed_on_10s\tback_over_on_10s\tin_favour_10s\n",
    );
    for side in ["both", "long", "short"] {
        for group in ["all", "10", "15"] {
            for centre in centres {
                let of = |b: &Blow| {
                    (side == "both" || side == b.side())
                        && match group {
                            "10" => (b.bound - 0.10).abs() < 1e-9,
                            "15" => (b.bound - 0.15).abs() < 1e-9,
                            _ => true,
                        }
                };
                let set: Vec<&Touch> = met
                    .iter()
                    .filter(|m| m.0 == centre && of(m.1))
                    .map(|m| &m.2)
                    .collect();
                let n = f64_from_usize(set.len());
                let share = |f: &dyn Fn(&Touch) -> bool| {
                    num((n > 0.0).then(|| f64_from_usize(set.iter().filter(|x| f(x)).count()) / n))
                };
                let _ = write!(
                    s,
                    "{side}\t{group}\t{centre}\t{}\t{}\t{}",
                    blows.iter().filter(|b| of(b)).count(),
                    set.len(),
                    set.iter().filter(|x| x.through).count()
                );
                for h in 0..HORIZONS_MS.len() {
                    let pick = |x: &[f64; 2]| x.get(h).copied().unwrap_or(0.0);
                    let _ = write!(
                        s,
                        "\t{}\t{}\t{}\t{}",
                        num(median(set.iter().map(|x| pick(&x.back)).collect())),
                        num(median(set.iter().map(|x| pick(&x.on)).collect())),
                        share(&|x| pick(&x.back) > pick(&x.on)),
                        share(&|x| pick(&x.last) > 0.0),
                    );
                }
                s.push('\n');
            }
        }
    }
    s
}

/// The two tables of step 2, `(name, text)`.
pub fn tables(
    lots: &Path,
    orders: &[PathBuf],
    root: &Path,
    last_day: i64,
    blows: &[Blow],
) -> Result<[(&'static str, String); 2]> {
    Ok([
        ("lots", lots_table(&lot_rows(lots, orders, blows)?)),
        ("limit", limit_table(root, last_day, blows)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r_is_the_net_over_the_stop_with_the_fees() {
        let r = r_of(0.018_263, 100.0, 98.223).unwrap();
        assert!((r - 0.018_263 / 0.018_26).abs() < 1e-6, "{r}");
        assert!(r_of(0.01, 100.0, 0.0).is_none());
    }

    #[test]
    fn a_limit_is_touched_and_what_follows_is_read_from_the_touch() {
        // a fall, the buy limit at 100: the touch at 100, one print through at 99, back to 102
        let t = [10, 20, 30, 1_500, 20_000];
        let p = [101.0, 100.0, 99.0, 102.0, 50.0];
        let x = touch(&t, &p, 1, 100.0, 0, 1_000).unwrap();
        assert_eq!((x.at_ms, x.through), (20, true));
        assert!((x.on[0] - 1.0).abs() < 1e-9 && x.back[0].abs() < 1e-9);
        assert!((x.back[1] - 2.0).abs() < 1e-9 && (x.last[1] - 2.0).abs() < 1e-9);
        assert!((x.last[0] + 1.0).abs() < 1e-9);
        // a rise, the sell limit over every print
        assert!(touch(&t, &p, -1, 103.0, 0, 1_000).is_none());
    }
}
