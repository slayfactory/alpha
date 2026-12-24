//! The tables of H-542: what is known before the fill, then the one test and the rows beside it.

use super::books::Cost;
use super::{f, n, Args, Lot, BIG, GRIDS, LAST_DAY};
use crate::spent::read_exits;
use crate::spent::stats::{noise, rank_corr, reading, Item, Reading};
use alpha::wickentry::book::load;
use alpha::wickentry::tape::CoinTape;
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

/// `how` of a lot that left by its stop.
const STOP: u32 = 4;
const R_USD: f64 = 5.0;
const BAR: f64 = 12.0;
const DRAWS: usize = 4_000;
const DEALS: usize = 1_000;

/// The exit and the $ of every live lot, by (grid, coin, side, fill).
pub(super) struct Exits {
    /// (last exit, how the first part left, entry price)
    out: crate::spent::Exits,
    usd: HashMap<(usize, String, i8, i64), f64>,
}

impl Exits {
    pub(super) fn read(a: &Args) -> Result<Self> {
        let out = read_exits(&a.walk)?;
        let (_, _, priced) = load(&a.runs, &a.walk, &a.days)?;
        let usd = priced
            .iter()
            .filter(|l| l.cell == BIG)
            .map(|l| {
                let g = usize::try_from(l.phase / 250).unwrap_or(0);
                ((g, l.coin.clone(), l.sd, l.t_in), l.own_bps * l.size * 1e-4)
            })
            .collect();
        Ok(Self { out, usd })
    }

    fn get(&self, l: &Lot) -> Result<(i64, u32, f64)> {
        self.out
            .get(&(BIG, l.grid, l.coin.clone(), l.sd, l.t_fill))
            .copied()
            .with_context(|| format!("{} at {} is not in the walk", l.coin, l.t_fill))
    }

    fn stopped(&self, l: &Lot, within: i64) -> Result<bool> {
        let (t_out, how, _) = self.get(l)?;
        Ok(how == STOP && t_out - l.t_fill <= within)
    }

    fn r(&self, l: &Lot) -> f64 {
        self.usd
            .get(&(l.grid, l.coin.clone(), l.sd, l.t_fill))
            .map_or(f64::NAN, |u| u / R_USD)
    }

    fn share(&self, v: &[&Lot], within: i64) -> Result<f64> {
        let mut k = 0;
        for l in v {
            k += usize::from(self.stopped(l, within)?);
        }
        Ok(100.0 * n(k) / n(v.len()))
    }

    fn mean_r(&self, v: &[&Lot]) -> f64 {
        v.iter().map(|l| self.r(l)).sum::<f64>() / n(v.len())
    }
}

/// The late lots with a mark and a book after the send: the ones `left` is known of.
fn marked(lots: &[Lot]) -> Vec<&Lot> {
    lots.iter()
        .filter(|l| l.late() && l.left().is_some())
        .collect()
}

/// One lot as the statistics see it; the mark is turned so that the upper third is the one with the money gone.
fn item(l: &Lot, y: f64) -> Option<Item<'_>> {
    Some(Item {
        coin: &l.coin,
        event: (0, l.send),
        day: l.day(),
        deal: (l.month(), usize::from(l.long())),
        cell: (usize::from(l.long()), 0, l.class(), l.wait(), l.month()),
        x: -l.left()?,
        behind: l.behind?,
        depth: l.depth,
        y,
    })
}

fn items<'a>(v: &[&'a Lot], exits: &Exits, within: i64) -> Result<Vec<Item<'a>>> {
    let mut out = Vec::with_capacity(v.len());
    for l in v {
        let y = 100.0 * f64::from(u8::from(exits.stopped(l, within)?));
        out.extend(item(l, y));
    }
    Ok(out)
}

/// The quantile of the nearest place.
fn quantile(v: &[f64], q: usize) -> f64 {
    let mut s: Vec<f64> = v.iter().copied().filter(|x| !x.is_nan()).collect();
    s.sort_by(f64::total_cmp);
    s.get((s.len().saturating_sub(1) * q + 50) / 100)
        .copied()
        .unwrap_or(f64::NAN)
}

fn pct(v: &[&Lot], keep: impl Fn(&Lot) -> bool) -> f64 {
    100.0 * n(v.iter().filter(|l| keep(l)).count()) / n(v.len())
}

/// Everything known by the last look, and the test's noise from dealt marks.
pub(super) fn blind(lots: &[Lot], cost: &Cost, exits: &Exits) -> Result<String> {
    let mut out = String::from("set\twhat\tvalue\n");
    let count = |k: &dyn Fn(&Lot) -> bool| n(lots.iter().filter(|l| k(l)).count()) / GRIDS;
    for (what, x) in [
        ("lots_a_grid", count(&|_| true)),
        ("with_behind", count(&|l| l.behind.is_some())),
        (
            "with_behind_filled_by_24ms",
            count(&|l| l.behind.is_some() && !l.late()),
        ),
        (
            "with_behind_filled_later",
            count(&|l| l.behind.is_some() && l.late()),
        ),
        ("without_behind", count(&|l| l.behind.is_none())),
        ("coin_hours", n(cost.hours)),
        ("coin_hours_from_the_store", n(cost.stored)),
        ("coin_hours_fetched", n(cost.fetched)),
        ("coin_hours_absent", n(cost.absent)),
        (
            "fetched_mb",
            f(i64::try_from(cost.bytes).unwrap_or(0)) / 1e6,
        ),
    ] {
        let _ = writeln!(out, "object\t{what}\t{x:.2}");
    }
    let all = marked(lots);
    for set in ["every", "fine", "rough", "stored"] {
        let keep = |l: &Lot| match set {
            "fine" => l.fine,
            "rough" => !l.fine,
            "stored" => l.seen.stored,
            _ => true,
        };
        let v: Vec<&Lot> = all.iter().copied().filter(|l| keep(l)).collect();
        let late: Vec<&Lot> = lots
            .iter()
            .filter(|l| l.late() && l.behind.is_some() && keep(l))
            .collect();
        let mut put = |what: &str, x: f64| {
            let _ = writeln!(out, "{set}\t{what}\t{x:.3}");
        };
        put("late_lots_a_grid", n(late.len()) / GRIDS);
        put("with_a_book_after_the_send", n(v.len()) / GRIDS);
        let col = |g: &dyn Fn(&Lot) -> f64| v.iter().map(|l| g(l)).collect::<Vec<_>>();
        let books = col(&|l| n(l.seen.books));
        let age = col(&|l| f(l.seen.age));
        let left = col(&|l| 10f64.powf(l.left().unwrap_or(f64::NAN)));
        let low = col(&|l| 10f64.powf(l.lowest().unwrap_or(f64::NAN)));
        let depth = col(&|l| l.seen.depth_now / l.seen.depth_send);
        for (name, x) in [
            ("books", &books),
            ("age_ms", &age),
            ("left", &left),
            ("lowest", &low),
            ("depth_2pct_left", &depth),
        ] {
            for q in [10, 25, 50, 75, 90] {
                put(&format!("{name}_q{q}"), quantile(x, q));
            }
        }
        let before = |l: &Lot| l.before().unwrap_or(f64::NAN);
        put(
            "left_under_0.5_pct",
            pct(&v, |l| l.seen.now < 0.5 * before(l)),
        );
        put("left_over_2_pct", pct(&v, |l| l.seen.now > 2.0 * before(l)));
        put(
            "lowest_under_0.5_pct",
            pct(&v, |l| l.seen.lowest < 0.5 * before(l)),
        );
        put(
            "lowest_under_0.5_back_over_0.5_pct",
            pct(
                &v.iter()
                    .copied()
                    .filter(|l| l.seen.lowest < 0.5 * before(l))
                    .collect::<Vec<_>>(),
                |l| l.seen.now >= 0.5 * before(l),
            ),
        );
        let calm: Vec<&Lot> = v
            .iter()
            .copied()
            .filter(|l| l.seen.calm.0 >= 1.0 && l.seen.calm.1.is_finite())
            .collect();
        put("calm_lots_a_grid", n(calm.len()) / GRIDS);
        let ratio: Vec<f64> = calm.iter().map(|l| l.seen.calm.1 / l.seen.calm.0).collect();
        for q in [10, 25, 50, 75, 90] {
            put(&format!("calm_q{q}"), quantile(&ratio, q));
        }
        put(
            "calm_under_0.5_pct",
            pct(&calm, |l| l.seen.calm.1 < 0.5 * l.seen.calm.0),
        );
        put(
            "print_at_or_beyond_the_extreme_pct",
            pct(&v, |l| l.seen.beyond > 0),
        );
        put(
            "largest_gap_of_the_book_at_send_to_behind_log10",
            v.iter()
                .filter_map(|l| l.over(l.seen.before_book).map(f64::abs))
                .fold(0.0, f64::max),
        );
        let others: [(&str, Vec<f64>); 5] = [
            ("before", col(&|l| l.behind.unwrap_or(0.0))),
            ("depth", col(&|l| l.depth)),
            ("depth_s_own_change", depth.clone()),
            ("time_to_fill", col(&|l| f(l.t_fill - l.send))),
            ("bounce", col(&|l| l.seen.bounce)),
        ];
        for (mark, x) in [("left", &left), ("lowest", &low)] {
            for (name, y) in &others {
                let pairs: Vec<(f64, f64)> = x
                    .iter()
                    .zip(y)
                    .map(|(&a, &b)| (a, b))
                    .filter(|p| !p.0.is_nan() && !p.1.is_nan())
                    .collect();
                put(
                    &format!("rank_corr_{mark}_{name}"),
                    rank_corr(
                        &pairs.iter().map(|p| p.0).collect::<Vec<_>>(),
                        &pairs.iter().map(|p| p.1).collect::<Vec<_>>(),
                    ),
                );
            }
        }
        // the exits stand beside dealt marks only: the noise, not the result
        put(
            "test_2.8_se_points",
            2.8 * noise(&items(&v, exits, 1_000)?, DEALS),
        );
    }
    Ok(out)
}

const HEAD: &str = "row\tlots\tstopped_pct\tlower_less_upper_held\tplacebo_mean\tplacebo_sd\tplacebo_lo\tplacebo_hi\tless_placebo\tband_low\tband_high\tband_by\tp\n";

fn put(out: &mut String, name: &str, r: Option<Reading>) {
    let Some(r) = r else {
        let _ = writeln!(out, "{name}\t-");
        return;
    };
    let _ = writeln!(
        out,
        "{name}\t{:.2}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{}\t{:.4}",
        r.lots / GRIDS,
        r.mean,
        r.held,
        r.placebo,
        r.sd,
        r.null.0,
        r.null.1,
        r.less,
        r.lo,
        r.hi,
        r.by,
        r.p
    );
}

/// The word of the page.
fn word(r: &Reading) -> &'static str {
    if r.lo > 0.0 && r.held > r.null.1 {
        "the money pulled says the second wave"
    } else if r.lo > -BAR && r.hi < BAR {
        "money pulled after the send moves the stop by less than 12 points"
    } else {
        "not decidable on these days"
    }
}

/// Raw thirds of `left` inside each side: the stop, R and the mark.
fn thirds(sets: &[(&str, Vec<&Lot>)], exits: &Exits) -> Result<String> {
    let mut out = String::from("set\tthird_of_left\tlots\tstopped_1s_pct\tr_a_lot\tmedian_left\n");
    for (set, v) in sets {
        let mut parts: [Vec<&Lot>; 3] = Default::default();
        for long in [false, true] {
            let mut own: Vec<&Lot> = v.iter().copied().filter(|l| l.long() == long).collect();
            own.sort_by(|a, b| {
                a.left()
                    .unwrap_or(f64::NAN)
                    .total_cmp(&b.left().unwrap_or(f64::NAN))
            });
            let k = own.len();
            for (i, l) in own.into_iter().enumerate() {
                if let Some(p) = parts.get_mut(3 * i / k.max(1)) {
                    p.push(l);
                }
            }
        }
        for (name, p) in ["low", "mid", "high"].iter().zip(parts) {
            let left: Vec<f64> = p
                .iter()
                .map(|l| 10f64.powf(l.left().unwrap_or(f64::NAN)))
                .collect();
            let _ = writeln!(
                out,
                "{set}\t{name}\t{:.2}\t{:.1}\t{:.3}\t{:.2}",
                n(p.len()) / GRIDS,
                exits.share(&p, 1_000)?,
                exits.mean_r(&p),
                quantile(&left, 50),
            );
        }
    }
    Ok(out)
}

fn outside(lots: &[Lot], exits: &Exits) -> Result<String> {
    let mut out = String::from("group\tlots\tstopped_1s_pct\tr_a_lot\n");
    type Group = (&'static str, fn(&Lot) -> bool);
    let groups: [Group; 6] = [
        ("every_live_lot", |_| true),
        ("late_with_left", |l| l.late() && l.left().is_some()),
        ("late_with_behind_no_book_after_the_send", |l| {
            l.late() && l.behind.is_some() && l.left().is_none()
        }),
        ("filled_by_24ms_with_behind", |l| {
            !l.late() && l.behind.is_some()
        }),
        ("without_behind", |l| l.behind.is_none()),
        ("without_behind_filled_later", |l| {
            l.behind.is_none() && l.late()
        }),
    ];
    for (name, keep) in groups {
        let v: Vec<&Lot> = lots.iter().filter(|l| keep(l)).collect();
        let _ = writeln!(
            out,
            "{name}\t{:.2}\t{:.1}\t{:.3}",
            n(v.len()) / GRIDS,
            exits.share(&v, 1_000)?,
            exits.mean_r(&v),
        );
    }
    Ok(out)
}

/// Ten lots, five with `left` under 0.5, from the rows and the raw prints.
fn by_hand(a: &Args, lots: &[Lot], exits: &Exits) -> Result<String> {
    let all = marked(lots);
    let mut seen = BTreeSet::new();
    let mut chosen: Vec<&Lot> = Vec::new();
    for k in 0..10 {
        let gone = k % 2 == 0;
        let start = all.len() * k / 10;
        if let Some(l) = all.iter().skip(start).find(|l| {
            (l.seen.now < 0.5 * l.before().unwrap_or(f64::NAN)) == gone
                && seen.insert(l.coin.clone())
        }) {
            chosen.push(l);
        }
    }
    let mut out = String::new();
    for l in chosen {
        let (t_out, how, p_in) = exits.get(l)?;
        let dir = f64::from(l.sd);
        let mut t = CoinTape::with_last_day(&a.tape, &l.coin, LAST_DAY);
        let (s, usd, _) = t.slice_usd_bm(l.send - 1_000, l.t_fill + 1_001, l.send - 1_000);
        let prints: Vec<(i64, f64, f64)> =
            s.t.iter()
                .zip(&s.pe8)
                .zip(&usd)
                .map(|((&t, &p), &v)| (t, f(p) / 1e8, v))
                .collect();
        let between: Vec<&(i64, f64, f64)> = prints
            .iter()
            .filter(|x| x.0 > l.send && x.0 <= l.t_fill - 4)
            .collect();
        let beyond = |p: f64, level: f64| dir * (p - level) <= level * 1e-9;
        let past_stop = prints
            .iter()
            .find(|x| x.0 >= l.t_fill && x.0 <= l.t_fill + 1_000 && beyond(x.1, l.stop));
        let _ = writeln!(
            out,
            "## {} sd={} grid={} send={} blow {:.3} % fine={}\nextreme {} | price {} | entry {p_in} | stop {:.8}\nbook at send-1: $ between {:.0} (stored mark {:.0}), best {}\nlast look at fill-4 ms ({} ms after the send): $ {:.0}, best {}, stamped {} ms before the look; books after the send {}; lowest $ {:.0} at {} ms; left {:.3}",
            l.coin,
            l.sd,
            l.phase,
            l.send,
            l.blow,
            u8::from(l.fine),
            l.extreme,
            l.price,
            l.stop,
            l.seen.before_book,
            l.before().unwrap_or(f64::NAN),
            l.seen.best_send,
            l.t_fill - 4 - l.send,
            l.seen.now,
            l.seen.best_now,
            l.seen.age,
            l.seen.books,
            l.seen.lowest,
            l.seen.lowest_at,
            10f64.powf(l.left().unwrap_or(f64::NAN)),
        );
        let _ = writeln!(
            out,
            "prints after the send up to the look: {} ($ {:.0}), at or beyond the extreme {} ($ {:.0})",
            between.len(),
            between.iter().map(|x| x.2).sum::<f64>(),
            between.iter().filter(|x| beyond(x.1, l.extreme)).count(),
            between
                .iter()
                .filter(|x| beyond(x.1, l.extreme))
                .map(|x| x.2)
                .sum::<f64>(),
        );
        let at_fill: Vec<f64> = prints
            .iter()
            .filter(|x| x.0 == l.t_fill)
            .map(|x| x.1)
            .collect();
        let _ = writeln!(
            out,
            "fill {} ms after the send, {} prints of its ms, {} .. {}\nstop: walk how={how}, out {} ms after the fill; stop within 1 s {} | prints: {}",
            l.t_fill - l.send,
            at_fill.len(),
            at_fill.iter().copied().fold(f64::INFINITY, f64::min),
            at_fill.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            t_out - l.t_fill,
            if exits.stopped(l, 1_000)? { "yes" } else { "no" },
            past_stop.map_or_else(
                || "no print beyond the stop within 1 s".to_string(),
                |x| format!("first beyond the stop {} ms after the fill at {}", x.0 - l.t_fill, x.1)
            ),
        );
    }
    Ok(out)
}

/// The one test, the rows beside it, the hand check.
pub(super) fn test(a: &Args, lots: &[Lot], exits: &Exits) -> Result<String> {
    let all = marked(lots);
    let keep =
        |g: &dyn Fn(&Lot) -> bool| -> Vec<&Lot> { all.iter().copied().filter(|l| g(l)).collect() };
    let mut by_coin: BTreeMap<&str, f64> = BTreeMap::new();
    for l in &all {
        *by_coin.entry(l.coin.as_str()).or_default() += exits.r(l);
    }
    let mut best: Vec<(&str, f64)> = by_coin.into_iter().collect();
    best.sort_by(|a, b| b.1.total_cmp(&a.1));
    let best: BTreeSet<&str> = best.iter().take(3).map(|x| x.0).collect();
    let sets: [(&str, Vec<&Lot>); 10] = [
        ("every", all.clone()),
        ("long", keep(&|l| l.long())),
        ("short", keep(&|l| !l.long())),
        ("october", keep(&|l| l.month() == 0)),
        ("november", keep(&|l| l.month() == 1)),
        ("december", keep(&|l| l.month() == 2)),
        ("fine", keep(&|l| l.fine)),
        ("rough", keep(&|l| !l.fine)),
        (
            "no_print_at_or_beyond_the_extreme",
            keep(&|l| l.seen.beyond == 0),
        ),
        (
            "without_the_three_best_coins",
            keep(&|l| !best.contains(l.coin.as_str())),
        ),
    ];
    let mut out = String::from(HEAD);
    let head = reading(&items(&all, exits, 1_000)?, false, DEALS, DRAWS);
    put(&mut out, "left", head);
    for (name, v) in sets.iter().skip(1) {
        put(
            &mut out,
            name,
            reading(&items(v, exits, 1_000)?, false, DEALS, DRAWS),
        );
    }
    put(
        &mut out,
        "stop_within_10s",
        reading(&items(&all, exits, 10_000)?, false, DEALS, DRAWS),
    );
    let save = |name: &str, text: String| std::fs::write(a.out.join(name), text);
    save("test.tsv", out)?;
    save("thirds.tsv", thirds(&sets, exits)?)?;
    save("outside.tsv", outside(lots, exits)?)?;
    save("hand.txt", by_hand(a, lots, exits)?)?;
    let r = head.context("too few lots")?;
    Ok(format!(
        "{:.2} lots a grid; lower less upper {:.1} less placebo [{:.1}, {:.1}], null [{:.1}, {:.1}], held {:.1}; {}; without the best coins {:?}",
        r.lots / GRIDS,
        r.less,
        r.lo,
        r.hi,
        r.null.0,
        r.null.1,
        r.held,
        word(&r),
        best,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_quantile_is_of_the_nearest_place() {
        let v = [4.0, 1.0, 3.0, 2.0, f64::NAN];
        assert!((quantile(&v, 50) - 3.0).abs() < 1e-12);
        assert!((quantile(&v, 10) - 1.0).abs() < 1e-12);
    }
}
