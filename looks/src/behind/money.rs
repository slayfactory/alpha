//! H-540 step 2: R on the mark. R = the lot's $ with the mended exits (the walk `--beyond-after` through `book::load`, as PS-1529's R
//! step) over 5 $. One slope, the middle of the upper third of `behind` less the middle of the lower, the depth's rank held, less the
//! placebo; then the border (the lower third inside each side of these lots) and the owner's set with the lots under it refused.

use super::{
    below, clusters, dealt, f, n, rank_in_side, read_books, read_stops, study_day, Args, Book, Lot,
    BIG, DRAWS, FIRST_DAY, GRIDS, HOUR_MS, LAST_DAY, PLACEBO, SMALL, WIDE_STEP,
};
use alpha::wickentry::book::{grant, load, Lot as Priced};
use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

const R_USD: f64 = 5.0;
const DEPOSIT: f64 = 500.0;
const BESIDE_MS: i64 = 60_000;
/// the border of the 5 % lots (PS-1529), $ (short, long)
const BORDER_5: [f64; 2] = [29_200.0, 32_500.0];

fn usd(l: &Priced) -> f64 {
    l.own_bps * l.size * 1e-4
}

/// One lot of the object with its money.
struct Money<'a> {
    lot: &'a Lot,
    priced: &'a Priced,
    r: f64,
    r_stored: f64,
    /// a lot of 1504 on the coin and side within 60 s (known afterwards: a label)
    beside: bool,
    /// its coin-hour holds a lot of 1504
    hour5: bool,
}

type Keyed<'a> = HashMap<(u32, &'a str, i8, i64), &'a Priced>;

fn keyed(lots: &[Priced], cell: u32) -> Keyed<'_> {
    lots.iter()
        .filter(|l| l.cell == cell)
        .map(|l| ((l.phase, l.coin.as_str(), l.sd, l.t_in), l))
        .collect()
}

fn join<'a>(lots: &'a [Lot], mended: &'a [Priced], stored: &'a [Priced]) -> Result<Vec<Money<'a>>> {
    let new = keyed(mended, SMALL);
    let old = keyed(stored, SMALL);
    let mut five: HashMap<(u32, &str, i8), Vec<i64>> = HashMap::new();
    let mut hours: BTreeSet<(u32, &str, i64)> = BTreeSet::new();
    for l in mended.iter().filter(|l| l.cell == BIG) {
        five.entry((l.phase, l.coin.as_str(), l.sd))
            .or_default()
            .push(l.t_in);
        hours.insert((l.phase, l.coin.as_str(), l.t_in.div_euclid(HOUR_MS)));
    }
    lots.iter()
        .map(|l| {
            let key = (l.phase, l.coin.as_str(), l.sd, l.t_in);
            let priced: &Priced = new
                .get(&key)
                .with_context(|| format!("{} at {} is not in the mended walk", l.coin, l.t_in))?;
            let was = old
                .get(&key)
                .with_context(|| format!("{} at {} is not in the stored walk", l.coin, l.t_in))?;
            Ok(Money {
                lot: l,
                priced,
                r: usd(priced) / R_USD,
                r_stored: usd(was) / R_USD,
                beside: five
                    .get(&(l.phase, l.coin.as_str(), l.sd))
                    .is_some_and(|t| t.iter().any(|&t| (t - l.t_in).abs() <= BESIDE_MS)),
                hour5: hours.contains(&(l.phase, l.coin.as_str(), l.t_in.div_euclid(HOUR_MS))),
            })
        })
        .collect()
}

/// (cluster, side, cell, [rank of the mark, rank of the depth, rank of the price step], R)
type Row = (usize, usize, usize, [f64; 3], f64);

/// The slope on the mark, the sides' own slopes weighted by their lots (as PS-1529).
fn held(rows: &[Row], w: &[f64]) -> (f64, [f64; 2]) {
    let mut sides = [f64::NAN; 2];
    let (mut a, mut all) = (0.0, 0.0);
    for (side, slot) in sides.iter_mut().enumerate() {
        let own: Vec<_> = rows
            .iter()
            .filter(|r| r.1 == side)
            .map(|r| (r.0, r.2, r.3, r.4))
            .collect();
        let k: f64 = own.iter().map(|r| w.get(r.0).copied().unwrap_or(0.0)).sum();
        let b = super::coefs(&own, w)[0];
        *slot = b;
        if b.is_finite() && k > 0.0 {
            a += k * b;
            all += k;
        }
    }
    (a / all, sides)
}

#[derive(Clone, Copy, Default)]
struct How {
    /// hold the price step's rank too
    step: bool,
    /// take each coin's own level out (inside the side)
    coin: bool,
    /// the depth is the mark: nothing beside it
    depth_alone: bool,
}

#[derive(Clone, Copy)]
struct Slope {
    lots: f64,
    r: f64,
    thirds: [f64; 3],
    /// upper third less lower third, R
    held: f64,
    sides: [f64; 2],
    placebo: f64,
    less: f64,
    lo: f64,
    hi: f64,
    by: &'static str,
    p: f64,
}

fn design(v: &[&Money], lots: &[&Lot], ids: &[usize], x: &[f64], how: How, y: &[f64]) -> Vec<Row> {
    let rank = rank_in_side(lots, x);
    let col = |g: &dyn Fn(&Lot) -> f64| {
        rank_in_side(lots, &lots.iter().map(|l| g(l)).collect::<Vec<_>>())
    };
    let depth = col(&|l| l.book.depth.unwrap_or(0.0));
    let step = col(&|l| l.step_pct);
    let mut coins: BTreeMap<&str, usize> = BTreeMap::new();
    v.iter()
        .enumerate()
        .map(|(i, m)| {
            let cell = if how.coin {
                let next = coins.len();
                *coins.entry(m.lot.coin.as_str()).or_insert(next)
            } else {
                0
            };
            let z = |on: bool, c: &[f64]| {
                if on {
                    c.get(i).copied().unwrap_or(0.5)
                } else {
                    0.0
                }
            };
            (
                ids.get(i).copied().unwrap_or(0),
                m.lot.side(),
                cell,
                [
                    rank.get(i).copied().unwrap_or(0.5),
                    z(!how.depth_alone, &depth),
                    z(how.step, &step),
                ],
                y.get(i).copied().unwrap_or(0.0),
            )
        })
        .collect()
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / n(v.len())
}

fn slope(
    v: &[&Money],
    how: How,
    value: impl Fn(&Lot) -> Option<f64>,
    y_of: impl Fn(&Money) -> f64,
) -> Option<Slope> {
    let v: Vec<&Money> = v
        .iter()
        .copied()
        .filter(|m| value(m.lot).is_some())
        .collect();
    if v.len() < 24 {
        return None;
    }
    let lots: Vec<&Lot> = v.iter().map(|m| m.lot).collect();
    let x: Vec<f64> = lots.iter().filter_map(|l| value(l)).collect();
    let y: Vec<f64> = v.iter().map(|m| y_of(m)).collect();
    let rank = rank_in_side(&lots, &x);
    let third = |a: f64, b: f64| {
        mean(
            &y.iter()
                .zip(&rank)
                .filter(|(_, &r)| r > a && r <= b)
                .map(|(y, _)| *y)
                .collect::<Vec<_>>(),
        )
    };
    // the middle of the upper third less the middle of the lower, in ranks
    let span = 2.0 / 3.0;
    let (blocks, days) = (clusters(&lots, true), clusters(&lots, false));
    let ones = vec![1.0; blocks.1];
    let base = design(&v, &lots, &blocks.0, &x, how, &y);
    let (all, sides) = held(&base, &ones);
    let effect = all * span;
    let mut state = 1125u64;
    let deals: Vec<f64> = (0..PLACEBO)
        .map(|_| {
            let other = dealt(&lots, &x, &mut state);
            held(&design(&v, &lots, &blocks.0, &other, how, &y), &ones).0 * span
        })
        .filter(|e| e.is_finite())
        .collect();
    let placebo = mean(&deals);
    let less = effect - placebo;
    let far = deals
        .iter()
        .filter(|&&e| (e - placebo).abs() >= less.abs())
        .count();
    let mut band = (f64::NAN, f64::NAN, "-");
    for (name, (ids, k)) in [("3day_blocks", &blocks), ("coin_days", &days)] {
        let rows = design(&v, &lots, ids, &x, how, &y);
        let mut state = 1u64;
        let mut got: Vec<f64> = (0..DRAWS)
            .map(|_| {
                let mut w = vec![0.0; *k];
                for _ in 0..*k {
                    let j = below(&mut state, *k);
                    if let Some(s) = w.get_mut(j) {
                        *s += 1.0;
                    }
                }
                held(&rows, &w).0 * span - placebo
            })
            .filter(|e| e.is_finite())
            .collect();
        got.sort_by(f64::total_cmp);
        let at = |q: usize| {
            got.get(got.len().saturating_sub(1) * q / 1000)
                .copied()
                .unwrap_or(f64::NAN)
        };
        let (lo, hi) = (at(25), at(975));
        if band.0.is_nan() || hi - lo > band.1 - band.0 {
            band = (lo, hi, name);
        }
    }
    Some(Slope {
        lots: n(v.len()) / GRIDS,
        r: mean(&y),
        thirds: [
            third(0.0, 1.0 / 3.0),
            third(1.0 / 3.0, 2.0 / 3.0),
            third(2.0 / 3.0, 1.0),
        ],
        held: effect,
        sides: [sides[0] * span, sides[1] * span],
        placebo,
        less,
        lo: band.0,
        hi: band.1,
        by: band.2,
        p: n(far + 1) / n(deals.len() + 1),
    })
}

const SLOPE_HEAD: &str = "row\tset\tlots\tr_a_lot\tr_low\tr_mid\tr_high\tupper_less_lower_held\tshort\tlong\tplacebo_mean\tless_placebo\tband_low\tband_high\tband_by\tplacebo_p\n";

fn put(out: &mut String, name: &str, set: &str, s: Option<Slope>) {
    let Some(s) = s else {
        let _ = writeln!(out, "{name}\t{set}\t-");
        return;
    };
    let _ = writeln!(
        out,
        "{name}\t{set}\t{:.2}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{}\t{:.4}",
        s.lots,
        s.r,
        s.thirds[0],
        s.thirds[1],
        s.thirds[2],
        s.held,
        s.sides[0],
        s.sides[1],
        s.placebo,
        s.less,
        s.lo,
        s.hi,
        s.by,
        s.p
    );
}

/// The largest key by summed R.
fn best<K: Ord + Clone>(v: &[&Money], key: impl Fn(&Money) -> K) -> Option<K> {
    let mut by: BTreeMap<K, f64> = BTreeMap::new();
    for m in v {
        *by.entry(key(m)).or_default() += m.r;
    }
    by.into_iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|x| x.0)
}

fn slopes(all: &[&Money], border: [f64; 2]) -> String {
    let mut out = String::from(SLOPE_HEAD);
    let behind = |l: &Lot| l.book.behind;
    let month = |m: &Money, a: i64, b: i64| {
        let d = study_day(m.lot.t_in) - FIRST_DAY;
        d >= a && d < b
    };
    let coin = best(all, |m| m.lot.coin.clone());
    let day = best(all, |m| study_day(m.lot.t_in));
    let keep = |f: &dyn Fn(&Money) -> bool| -> Vec<&Money> {
        all.iter().copied().filter(|m| f(m)).collect()
    };
    let plain = How::default();
    let sets: [(&str, Vec<&Money>); 14] = [
        ("every", all.to_vec()),
        ("fine", keep(&|m| m.lot.fine)),
        ("rough", keep(&|m| !m.lot.fine)),
        ("long", keep(&|m| m.lot.sd > 0)),
        ("short", keep(&|m| m.lot.sd < 0)),
        ("october", keep(&|m| month(m, 0, 31))),
        ("november", keep(&|m| month(m, 31, 61))),
        ("december", keep(&|m| month(m, 61, 92))),
        (
            "book_after_the_3pct_print",
            keep(&|m| m.lot.book.at - m.lot.book.age >= m.lot.t_blow),
        ),
        (
            "without_best_coin",
            keep(&|m| Some(&m.lot.coin) != coin.as_ref()),
        ),
        (
            "without_best_day",
            keep(&|m| Some(study_day(m.lot.t_in)) != day),
        ),
        ("without_lots_beside_a_5pct", keep(&|m| !m.beside)),
        ("without_coin_hours_of_a_5pct", keep(&|m| !m.hour5)),
        ("lots_beside_a_5pct", keep(&|m| m.beside)),
    ];
    for (name, v) in &sets {
        put(&mut out, "behind", name, slope(v, plain, behind, |m| m.r));
    }
    let step = How {
        step: true,
        ..plain
    };
    for (name, v) in sets.iter().take(2) {
        put(
            &mut out,
            "behind_step_held",
            name,
            slope(v, step, behind, |m| m.r),
        );
        put(
            &mut out,
            "behind_coin_means_off",
            name,
            slope(
                v,
                How {
                    coin: true,
                    ..plain
                },
                behind,
                |m| m.r,
            ),
        );
        put(
            &mut out,
            "behind_stored_walk",
            name,
            slope(v, plain, behind, |m| m.r_stored),
        );
        put(
            &mut out,
            "depth_alone",
            name,
            slope(
                v,
                How {
                    depth_alone: true,
                    ..plain
                },
                |l| l.book.depth,
                |m| m.r,
            ),
        );
    }
    // one hole in a book can carry a slope of means: the worst coin-days out, and R capped
    let worst = worst_days(all);
    for (name, v) in sets.iter().take(2) {
        for k in [1, 3] {
            let gone: BTreeSet<&(String, i64)> = worst.iter().take(k).collect();
            let left: Vec<&Money> = v
                .iter()
                .copied()
                .filter(|m| !gone.contains(&(m.lot.coin.clone(), study_day(m.lot.t_in))))
                .collect();
            put(
                &mut out,
                &format!("behind_without_{k}_worst_coin_days"),
                name,
                slope(&left, plain, behind, |m| m.r),
            );
        }
        put(
            &mut out,
            "behind_r_capped_at_minus_3",
            name,
            slope(v, plain, behind, |m| m.r.max(-3.0)),
        );
    }
    for (coin, day) in worst.iter().take(3) {
        let v: Vec<&Money> = all
            .iter()
            .copied()
            .filter(|m| m.lot.coin == *coin && study_day(m.lot.t_in) == *day)
            .collect();
        let _ = writeln!(
            out,
            "worst_coin_day\t{coin}\tday_{}\tlots\t{:.2}\tsum_r\t{:.2}\tunder_the_border\t{:.2}",
            day - FIRST_DAY,
            n(v.len()) / GRIDS,
            v.iter().map(|m| m.r).sum::<f64>() / GRIDS,
            n(v.iter().filter(|m| under(m.lot, border)).count()) / GRIDS,
        );
    }
    out
}

/// The (coin, study day) pairs by summed R, the worst first.
fn worst_days(v: &[&Money]) -> Vec<(String, i64)> {
    let mut by: BTreeMap<(String, i64), f64> = BTreeMap::new();
    for m in v {
        *by.entry((m.lot.coin.clone(), study_day(m.lot.t_in)))
            .or_default() += m.r;
    }
    let mut all: Vec<_> = by.into_iter().collect();
    all.sort_by(|a, b| a.1.total_cmp(&b.1));
    all.into_iter().map(|x| x.0).collect()
}

/// The border in $ (short, long): the largest $ of the lower third of the mark inside each side.
fn lower_third(lots: &[&Lot]) -> [f64; 2] {
    let v: Vec<&Lot> = lots
        .iter()
        .copied()
        .filter(|l| l.book.behind.is_some())
        .collect();
    let x: Vec<f64> = v.iter().filter_map(|l| l.book.behind).collect();
    let rank = rank_in_side(&v, &x);
    let mut out = [0.0f64; 2];
    for (l, r) in v.iter().zip(rank) {
        if r <= 1.0 / 3.0 {
            if let Some(o) = out.get_mut(l.side()) {
                *o = o.max(l.book.usd);
            }
        }
    }
    out
}

fn under(l: &Lot, border: [f64; 2]) -> bool {
    l.book.behind.is_some() && border.get(l.side()).is_some_and(|&b| l.book.usd <= b)
}

fn borders(all: &[&Money], own: [f64; 2]) -> String {
    let mut out = String::from(
        "border\tshort_usd\tlong_usd\tset\tgroup\tlots\tshare_of_lots_pct\twent_on_pct\tr_a_lot\tsum_r\twon_pct\n",
    );
    for (name, b) in [
        ("lower_third_of_these_lots", own),
        ("of_the_5pct_lots", BORDER_5),
    ] {
        for set in ["every", "fine", "without_lots_beside_a_5pct"] {
            let v: Vec<&&Money> = all
                .iter()
                .filter(|m| match set {
                    "fine" => m.lot.fine,
                    "without_lots_beside_a_5pct" => !m.beside,
                    _ => true,
                })
                .collect();
            for (group, want) in [("under", true), ("over_or_unmarked", false)] {
                let g: Vec<&&&Money> = v.iter().filter(|m| under(m.lot, b) == want).collect();
                let sum: f64 = g.iter().map(|m| m.r).sum();
                let _ = writeln!(
                    out,
                    "{name}\t{:.0}\t{:.0}\t{set}\t{group}\t{:.2}\t{:.1}\t{:.1}\t{:.3}\t{:.2}\t{:.1}",
                    b[0],
                    b[1],
                    n(g.len()) / GRIDS,
                    100.0 * n(g.len()) / n(v.len()),
                    100.0 * n(g.iter().filter(|m| m.lot.went).count()) / n(g.len()),
                    sum / n(g.len()),
                    sum / GRIDS,
                    100.0 * n(g.iter().filter(|m| m.r > 0.0).count()) / n(g.len()),
                );
            }
        }
    }
    out
}

/// The set of one family of lots on one 500 $ deposit a grid.
struct Set {
    usd: f64,
    dd: f64,
    sharpe: f64,
    lots: f64,
    won: f64,
    factor: f64,
    worst: f64,
    mfe: f64,
    mae: f64,
    months: [f64; 3],
    sides: [f64; 2],
}

fn set_of(lots: &[&Priced]) -> Set {
    let got = grant(lots);
    let days = usize::try_from(LAST_DAY - FIRST_DAY + 1).unwrap_or(1);
    let phases: BTreeSet<u32> = got.iter().map(|l| l.phase).collect();
    let (mut dd, mut sharpe) = (0.0, 0.0);
    for &p in &phases {
        let mut own: Vec<&&Priced> = got.iter().filter(|l| l.phase == p).collect();
        own.sort_by_key(|l| l.t_out);
        let (mut at, mut top, mut fall) = (0.0f64, 0.0f64, 0.0f64);
        let mut daily = vec![0.0; days];
        for l in &own {
            at += usd(l);
            top = top.max(at);
            fall = fall.max(top - at);
            let d = usize::try_from(study_day(l.t_out) - FIRST_DAY).unwrap_or(0);
            if let Some(s) = daily.get_mut(d.min(days - 1)) {
                *s += usd(l);
            }
        }
        dd += fall;
        let m = mean(&daily);
        let var = daily.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / n(days - 1);
        sharpe += m / var.sqrt() * 365f64.sqrt();
    }
    let k = n(phases.len().max(1));
    let sum = |keep: &dyn Fn(&Priced) -> bool| {
        got.iter().filter(|l| keep(l)).map(|l| usd(l)).sum::<f64>() / GRIDS
    };
    let month = |a: i64, b: i64| {
        sum(&|l| {
            let d = study_day(l.t_in) - FIRST_DAY;
            d >= a && d < b
        })
    };
    let gains = sum(&|l| usd(l) > 0.0);
    let losses = sum(&|l| usd(l) < 0.0);
    Set {
        usd: sum(&|_| true),
        dd: dd / k,
        sharpe: sharpe / k,
        lots: n(got.len()) / GRIDS,
        won: 100.0 * n(got.iter().filter(|l| usd(l) > 0.0).count()) / n(got.len()),
        factor: gains / -losses,
        worst: got.iter().map(|l| usd(l)).fold(0.0, f64::min),
        mfe: got.iter().map(|l| l.mfe_r).sum::<f64>() / n(got.len()),
        mae: got.iter().map(|l| l.mae_r).sum::<f64>() / n(got.len()),
        months: [month(0, 31), month(31, 61), month(61, 92)],
        sides: [sum(&|l| l.sd > 0), sum(&|l| l.sd < 0)],
    }
}

const SET_HEAD: &str = "family\tset\trow\tusd\tpct_of_500\tdd_usd\tdd_pct\tsharpe\tlots\twon_pct\tplus_over_minus\tworst_usd\tmfe_r\tmae_r\toct\tnov\tdec\tlong\tshort\tusd_at_the_dd_of_all\n";

fn put_set(out: &mut String, family: &str, set: &str, all: &[&Priced], kept: &[&Priced]) {
    let base = set_of(all);
    for (row, s) in [
        ("all", set_of(all)),
        ("under_the_border_refused", set_of(kept)),
    ] {
        let _ = writeln!(
            out,
            "{family}\t{set}\t{row}\t{:.0}\t{:.0}\t{:.0}\t{:.1}\t{:.1}\t{:.0}\t{:.0}\t{:.2}\t{:.1}\t{:.2}\t{:.2}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.0}",
            s.usd,
            100.0 * s.usd / DEPOSIT,
            s.dd,
            100.0 * s.dd / DEPOSIT,
            s.sharpe,
            s.lots,
            s.won,
            s.factor,
            s.worst,
            s.mfe,
            s.mae,
            s.months[0],
            s.months[1],
            s.months[2],
            s.sides[0],
            s.sides[1],
            s.usd * base.dd / s.dd,
        );
    }
}

/// The lots of cell 1504 with their marks at their own sends.
fn five_lots(a: &Args, mended: &[Priced]) -> Result<Vec<Lot>> {
    let stops = read_stops(&a.runs, BIG)?;
    let mut out = Vec::new();
    for l in mended.iter().filter(|l| l.cell == BIG) {
        let r_pct = *stops
            .get(&(l.phase, l.coin.clone(), l.sd, l.t_in))
            .with_context(|| format!("no stop for {} at {}", l.coin, l.t_in))?;
        out.push(Lot {
            phase: l.phase,
            coin: l.coin.clone(),
            sd: l.sd,
            send: l.t_order - super::FLIGHT_MS,
            t_blow: l.t_blow,
            t_in: l.t_in,
            p_in: l.p_in,
            reference: l.ref_price,
            extreme: l.extreme,
            blow: l.blow_pct.abs(),
            r_pct,
            went: false,
            fine: l.step.is_some_and(|s| s < WIDE_STEP),
            step_pct: l.step.map_or(f64::NAN, |s| 100.0 * s),
            day_usd: l.vol.unwrap_or(f64::NAN),
            storm: 0.0,
            age_days: f64::NAN,
            book: Book::default(),
        });
    }
    Ok(out)
}

/// Writes `money.tsv`, `border.tsv`, `set.tsv`; returns the main slope's line.
pub(super) fn run(a: &Args, lots: &[Lot]) -> Result<String> {
    let (_, _, mended) = load(&a.runs, &a.mended, &a.days)?;
    let (_, _, stored) = load(&a.runs, &a.walk, &a.days)?;
    let joined = join(lots, &mended, &stored)?;
    let all: Vec<&Money> = joined.iter().collect();
    let save = |name: &str, text: String| std::fs::write(a.out.join(name), text);
    let own = lower_third(&lots.iter().collect::<Vec<_>>());
    let table = slopes(&all, own);
    let main = table.lines().nth(1).unwrap_or_default().to_string();
    save("money.tsv", table)?;
    save("border.tsv", borders(&all, own))?;

    let mut five = five_lots(a, &mended)?;
    let cost = read_books(a, &mut five)?;
    let marks: HashMap<(u32, &str, i8, i64), &Lot> = five
        .iter()
        .map(|l| ((l.phase, l.coin.as_str(), l.sd, l.t_in), l))
        .collect();
    let live: Vec<&Priced> = mended.iter().filter(|l| l.cell == BIG).collect();
    ensure!(!live.is_empty(), "no lot of cell 1504 in the mended walk");
    let mut set = String::from(SET_HEAD);
    for fine in [false, true] {
        let name = if fine { "fine" } else { "every" };
        let object: Vec<&Money> = all
            .iter()
            .copied()
            .filter(|m| !fine || m.lot.fine)
            .collect();
        let whole: Vec<&Priced> = object.iter().map(|m| m.priced).collect();
        let kept: Vec<&Priced> = object
            .iter()
            .filter(|m| !under(m.lot, own))
            .map(|m| m.priced)
            .collect();
        put_set(
            &mut set,
            "object_3_to_5pct_stored_lots",
            name,
            &whole,
            &kept,
        );
        let whole: Vec<&Priced> = live
            .iter()
            .copied()
            .filter(|l| !fine || l.step.is_some_and(|s| s < WIDE_STEP))
            .collect();
        let kept: Vec<&Priced> = whole
            .iter()
            .copied()
            .filter(|l| {
                marks
                    .get(&(l.phase, l.coin.as_str(), l.sd, l.t_in))
                    .is_none_or(|m| !under(m, own))
            })
            .collect();
        put_set(&mut set, "live_1504", name, &whole, &kept);
    }
    let marked = five.iter().filter(|l| l.book.behind.is_some()).count();
    let _ = writeln!(
        set,
        "books_of_1504\tlots\t{:.2}\twith_the_mark\t{:.2}\tcoin_hours_fetched\t{}\tfetched_mb\t{:.0}",
        n(five.len()) / GRIDS,
        n(marked) / GRIDS,
        cost.fetched,
        f(i64::try_from(cost.bytes).unwrap_or(0)) / 1e6,
    );
    save("set.tsv", set)?;
    let unknown = n(all.iter().filter(|m| m.priced.unknown).count()) / GRIDS;
    Ok(format!(
        "step 2: {main}\nunknown exits a grid {unknown:.2}; border $ short {:.0} long {:.0}",
        own[0], own[1]
    ))
}
