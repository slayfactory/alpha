//! `other read`: the one test, then the rule's row, the 90 % row and the rows beside, as PS-1517 lists them. Run only after the blind counts are pushed.
//! R = $ at our own side's price / 5. Bands: 3-day blocks, 4 000 draws, seed 1; 2.8 SE stands before every difference.

use super::blind::{clocks, CANCEL_MS};
use super::data::{block, load, month, Data, Lot, Mark, BLOCKS, GRIDS, HALF};
use super::deposit::{grant, Held};
use super::marks::{fate, Fate, AGE, AGE_BESIDE, OWN_UNDER};
use super::table::{get, write, Table};
use crate::wickentry::retune::natr::Rng;
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;

const DRAWS: usize = 4_000;
const SEED: u64 = 1;
const RISK: f64 = 5.0;
/// Fees of the pay-even share, % of price: both ways as a maker.
const FEE_PCT: f64 = 0.028;
/// A target closer than this (or behind us) is a row of its own.
const NEAR_PCT: f64 = 0.1;

/// Which (month, side) a row of the rule's money takes.
type Part = Box<dyn Fn(u32, i8) -> bool>;
/// Which lots a row of the 90 % table takes.
type Group = Box<dyn Fn(&Ninety) -> bool>;

#[derive(clap::Args, Debug)]
pub struct Args {
    #[arg(long)]
    pub dir: PathBuf,
    #[arg(long)]
    pub marks: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
}

#[derive(Clone, Copy, Debug, Default)]
struct Money {
    size: f64,
    usd: f64,
    mfe: f64,
    mae: f64,
    r_pct: f64,
}

impl Money {
    fn r(self) -> f64 {
        self.usd / RISK
    }
}

fn money(dir: &std::path::Path, n: usize) -> Result<Vec<Money>> {
    let t = Table::read(&dir.join("money.tsv"))?;
    let [lot, size, usd, mfe, mae, r_pct] =
        t.places(["lot", "size", "usd", "mfe_pct", "mae_pct", "r_pct"])?;
    let mut out = vec![Money::default(); n];
    for r in &t.rows {
        let i: usize = get(r, lot)?;
        *out.get_mut(i).context("a lot outside the lot table")? = Money {
            size: get(r, size)?,
            usd: get(r, usd)?,
            mfe: get(r, mfe)?,
            mae: get(r, mae)?,
            r_pct: get(r, r_pct)?,
        };
    }
    Ok(out)
}

fn mean(v: &[f64]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.iter().sum::<f64>() / v.len() as f64
}

fn quantile(sorted: &[f64], q: f64) -> f64 {
    let Some(last) = sorted.len().checked_sub(1) else {
        return f64::NAN;
    };
    let at = q * last as f64;
    let lo = at.floor() as usize;
    let a = sorted.get(lo).copied().unwrap_or(f64::NAN);
    let b = sorted.get((lo + 1).min(last)).copied().unwrap_or(a);
    a + (b - a) * (at - lo as f64)
}

/// (value, 2.8 SE, 2.5 %, 97.5 %) of `f` over the block draws; `f` gets the drawn blocks' places.
fn draws(f: impl Fn(&[usize]) -> f64) -> (f64, f64, f64, f64) {
    let value = f(&(0..BLOCKS).collect::<Vec<_>>());
    let mut rng = Rng(SEED);
    let mut v: Vec<f64> = (0..DRAWS)
        .map(|_| {
            let at: Vec<usize> = (0..BLOCKS).map(|_| rng.below(BLOCKS)).collect();
            f(&at)
        })
        .filter(|x| x.is_finite())
        .collect();
    v.sort_by(f64::total_cmp);
    let m = mean(&v);
    let se = (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / v.len().max(1) as f64).sqrt();
    (value, 2.8 * se, quantile(&v, 0.025), quantile(&v, 0.975))
}

fn four(x: f64) -> String {
    if x.is_finite() {
        format!("{x:.4}")
    } else {
        "-".into()
    }
}

/// One lot of a comparison: its block, whether it is in the first group, its value (R less its stratum's mean).
#[derive(Clone, Copy)]
struct Cut {
    block: usize,
    under: bool,
    d: f64,
}

/// Mean of the first group less mean of the second, over blocks.
fn difference(set: &[Cut]) -> (f64, f64, f64, f64) {
    let mut sums = [[0.0; 2]; BLOCKS];
    let mut n = [[0.0; 2]; BLOCKS];
    for c in set {
        let g = usize::from(!c.under);
        if let (Some(s), Some(k)) = (sums.get_mut(c.block), n.get_mut(c.block)) {
            if let (Some(s), Some(k)) = (s.get_mut(g), k.get_mut(g)) {
                *s += c.d;
                *k += 1.0;
            }
        }
    }
    draws(|at| {
        let mut s = [0.0; 2];
        let mut k = [0.0; 2];
        for &b in at {
            let (Some(a), Some(c)) = (sums.get(b), n.get(b)) else {
                continue;
            };
            for g in 0..2 {
                if let (Some(s), Some(k), Some(a), Some(c)) =
                    (s.get_mut(g), k.get_mut(g), a.get(g), c.get(g))
                {
                    *s += a;
                    *k += c;
                }
            }
        }
        s[0] / k[0] - s[1] / k[1]
    })
}

/// R less the mean of its stratum, the lots given as (lot, stratum, under).
fn demeaned(d: &Data, money: &[Money], set: &[(usize, String, bool)]) -> Vec<Cut> {
    let mut by: HashMap<&str, Vec<f64>> = HashMap::new();
    for (i, s, _) in set {
        by.entry(s)
            .or_default()
            .push(money.get(*i).map_or(0.0, |m| m.r()));
    }
    let means: HashMap<&str, f64> = by.iter().map(|(&k, v)| (k, mean(v))).collect();
    set.iter()
        .filter_map(|(i, s, under)| {
            let l = d.lots.get(*i)?;
            Some(Cut {
                block: block(l.t_in),
                under: *under,
                d: money.get(*i)?.r() - means.get(s.as_str()).copied().unwrap_or(0.0),
            })
        })
        .collect()
}

/// The lots of the test with their stratum and group.
fn test_set(
    d: &Data,
    keep: impl Fn(usize, &Lot) -> bool,
    step_in_stratum: bool,
) -> Vec<(usize, String, bool)> {
    d.lots
        .iter()
        .enumerate()
        .filter_map(|(i, l)| {
            let o = d.orders.get(l.order)?;
            let m = d.mark(l.order)?;
            let both = m.both.filter(|_| m.clean())?;
            if !keep(i, l) {
                return None;
            }
            let step = if step_in_stratum { u8::from(l.fine) } else { 0 };
            Some((i, format!("{}-{}-{step}", o.sd, month(l.t_in)), both < HALF))
        })
        .collect()
}

fn row(name: &str, set: &[Cut], lots: &[(usize, String, bool)], money: &[Money]) -> String {
    let (v, se, lo, hi) = difference(set);
    let of = |under: bool| {
        let r: Vec<f64> = lots
            .iter()
            .filter(|x| x.2 == under)
            .filter_map(|x| money.get(x.0).map(|m| m.r()))
            .collect();
        (
            r.len() as f64 / GRIDS,
            mean(&r),
            r.iter().sum::<f64>() / GRIDS,
        )
    };
    let (under, over) = (of(true), of(false));
    format!(
        "{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        four(under.0),
        four(under.1),
        four(under.2),
        four(over.0),
        four(over.1),
        four(over.2),
        four(se),
        four(v),
        four(lo),
        four(hi)
    )
}

const TEST_HEAD: &str = "row\tunder_lots_a_grid\tunder_mean_R\tunder_R_a_grid\tover_lots_a_grid\tover_mean_R\tover_R_a_grid\ttwo_point_eight_se\tunder_less_over_demeaned\tlo\thi";

fn test(d: &Data, money: &[Money]) -> Vec<String> {
    let mut out = Vec::new();
    let mut put = |name: &str, lots: Vec<(usize, String, bool)>| {
        let cut = demeaned(d, money, &lots);
        out.push(row(name, &cut, &lots, money));
    };
    put("THE_TEST_fine", test_set(d, |_, l| l.fine, false));
    put("every_contract_step_out", test_set(d, |_, _| true, true));
    put(
        "fine_filled_over_44ms",
        test_set(
            d,
            |_, l| l.fine && l.t_in - d.send(l.order) > CANCEL_MS,
            false,
        ),
    );
    for (name, sd) in [("fine_longs_falls", 1), ("fine_shorts_rises", -1)] {
        put(
            name,
            test_set(
                d,
                |_, l| l.fine && d.orders.get(l.order).is_some_and(|o| o.sd == sd),
                false,
            ),
        );
    }
    // PS-1502 item 9: the same difference inside the thirds of `gap`, borders from the whole sample
    let gap = |l: &Lot| d.mark(l.order).and_then(|m| m.gap_less(0));
    let mut all: Vec<f64> = d.lots.iter().filter(|l| l.fine).filter_map(gap).collect();
    all.sort_by(f64::total_cmp);
    let (a, b) = (quantile(&all, 1.0 / 3.0), quantile(&all, 2.0 / 3.0));
    for (name, lo, hi) in [
        ("fine_gap_low_third", f64::NEG_INFINITY, a),
        ("fine_gap_mid_third", a, b),
        ("fine_gap_top_third", b, f64::INFINITY),
    ] {
        let set = test_set(
            d,
            |_, l| l.fine && gap(l).is_some_and(|g| g >= lo && g < hi),
            false,
        );
        put_into(&mut out, d, money, name, set);
    }
    out
}

fn put_into(
    out: &mut Vec<String>,
    d: &Data,
    money: &[Money],
    name: &str,
    lots: Vec<(usize, String, bool)>,
) {
    let cut = demeaned(d, money, &lots);
    out.push(row(name, &cut, &lots, money));
}

/// Which way `first` went: the half of the blow on the day's clock, together under 30 ms.
fn first(d: &Data, medians: &BTreeMap<i64, f64>, order: usize) -> Option<&'static str> {
    let m = d.mark(order)?;
    let t_blow = d.events.get(&d.orders.get(order)?.event)?.0;
    let off = medians
        .get(&t_blow.div_euclid(86_400_000))
        .copied()
        .unwrap_or(0.0);
    Some(match (m.half_bn, m.half_by) {
        (Some(b), Some(y)) if ((y - b) as f64 - off).abs() < 30.0 => "first_together",
        (Some(b), Some(y)) if ((y - b) as f64) < off => "first_bybit",
        (Some(_), _) => "first_binance",
        (None, _) => "first_not_known",
    })
}

/// The rows of their own (PS-1517): the classes out of the test with their R, the marks' groups, no word.
fn rows(d: &Data, money: &[Money]) -> Vec<String> {
    let medians: BTreeMap<i64, f64> = clocks(d)
        .into_iter()
        .map(|(day, (med, _))| (day, med as f64))
        .collect();
    type Pick<'a> = Box<dyn Fn(&Mark, usize) -> bool + 'a>;
    let known =
        |m: &Mark, under: bool| m.clean() && m.both_known[0].is_some_and(|x| (x < HALF) == under);
    let is = |i: usize, way: &str| first(d, &medians, i) == Some(way);
    let picks: Vec<(&str, Pick)> = vec![
        ("all", Box::new(|_, _| true)),
        ("not_listed", Box::new(|m, _| !m.listed)),
        ("vendor_no_file", Box::new(|m, _| m.listed && m.no_file)),
        (
            "holed",
            Box::new(|m, _| m.listed && !m.no_file && m.holed > 0),
        ),
        (
            "silent",
            Box::new(|m, _| m.listed && !m.no_file && m.silent),
        ),
        (
            "both_under_half",
            Box::new(|m, _| m.clean() && m.both.is_some_and(|x| x < HALF)),
        ),
        (
            "both_half_and_more",
            Box::new(|m, _| m.clean() && m.both.is_some_and(|x| x >= HALF)),
        ),
        (
            "both_known_under_half",
            Box::new(move |m, _| known(m, true)),
        ),
        (
            "both_known_half_and_more",
            Box::new(move |m, _| known(m, false)),
        ),
        (
            "both_known_not_knowable",
            Box::new(|m, _| m.clean() && m.both_known[0].is_none()),
        ),
        (
            "first_together",
            Box::new(move |m, i| m.clean() && is(i, "first_together")),
        ),
        (
            "first_binance",
            Box::new(move |m, i| m.clean() && is(i, "first_binance")),
        ),
        (
            "first_binance_bybit_never_half",
            Box::new(move |m, i| m.clean() && m.half_by.is_none() && is(i, "first_binance")),
        ),
        (
            "first_bybit",
            Box::new(move |m, i| m.clean() && is(i, "first_bybit")),
        ),
    ];
    let line = |book: &str, name: &str, of: &[usize]| {
        let r: Vec<f64> = of
            .iter()
            .filter_map(|&i| money.get(i).map(|m| m.r()))
            .collect();
        let coins: BTreeSet<&str> = of
            .iter()
            .filter_map(|&i| d.orders.get(d.lots.get(i)?.order))
            .map(|o| o.coin.as_str())
            .collect();
        format!(
            "{book}\t{name}\t{}\t{}\t{}\t{}\t{}",
            four(r.len() as f64 / GRIDS),
            coins.len(),
            four(mean(&r)),
            four(r.iter().sum::<f64>() / GRIDS),
            four(r.iter().filter(|&&x| x > 0.0).count() as f64 / r.len().max(1) as f64)
        )
    };
    let mut out = Vec::new();
    for (book, fine) in [("fine", true), ("every", false)] {
        for (name, pick) in &picks {
            let of: Vec<usize> = d
                .lots
                .iter()
                .enumerate()
                .filter(|(_, l)| {
                    (!fine || l.fine) && d.mark(l.order).is_some_and(|m| pick(m, l.order))
                })
                .map(|(i, _)| i)
                .collect();
            out.push(line(book, name, &of));
        }
    }
    // the 90 % row's own row (PS-1517): the target under 0.1 % away on our side, or behind us
    let near: Vec<usize> = ninety_lots(d)
        .iter()
        .filter(|x| x.dist.is_some_and(|v| v < NEAR_PCT))
        .map(|x| x.i)
        .collect();
    out.push(line("fine", "target_near_or_behind", &near));
    out
}

/// Share of orders filled and R an order, by group, over the orders of the events in the test.
fn orders_by_group(d: &Data, money: &[Money]) -> Vec<String> {
    let mut r_of: Vec<f64> = vec![0.0; d.orders.len()];
    for (i, l) in d.lots.iter().enumerate() {
        if let Some(v) = r_of.get_mut(l.order) {
            *v += money.get(i).map_or(0.0, |m| m.r());
        }
    }
    let mut out = Vec::new();
    for (book, fine) in [("fine", true), ("every", false)] {
        for (group, under) in [("both_under_half", true), ("both_half_and_more", false)] {
            let of: Vec<(usize, bool)> = d
                .orders
                .iter()
                .enumerate()
                .filter(|(i, o)| {
                    (!fine || o.fine)
                        && d.mark(*i).is_some_and(|m| {
                            m.clean() && m.both.is_some_and(|b| (b < HALF) == under)
                        })
                })
                .map(|(i, o)| (i, o.filled))
                .collect();
            let n = of.len() as f64;
            out.push(format!(
                "{book}\t{group}\t{}\t{}\t{}",
                four(n / GRIDS),
                four(of.iter().filter(|x| x.1).count() as f64 / n),
                four(of.iter().filter_map(|x| r_of.get(x.0)).sum::<f64>() / n)
            ));
        }
    }
    out
}

/// What the rule does with order `i`.
fn rule_of(d: &Data, i: usize, age: i64) -> Fate {
    let Some(o) = d.orders.get(i) else {
        return Fate::Stays;
    };
    let fill = o.filled.then_some(o.gone);
    fate(d.mark(i).and_then(|m| m.u), age, d.send(i), fill, o.gone)
}

/// $ of the four grids' first-come deposits / 4 by (block, month, side); `age` = `Some`: the lots the rule takes back or does not send do not exist,
/// and their room goes to later lots by the same deposit.
fn deposit(
    d: &Data,
    money: &[Money],
    fine: bool,
    age: Option<i64>,
) -> BTreeMap<(usize, u32, i8), f64> {
    let held: Vec<Held> = d
        .lots
        .iter()
        .enumerate()
        .map(|(i, l)| Held {
            grid: l.grid,
            t_in: l.t_in,
            coin: d
                .orders
                .get(l.order)
                .map_or_else(String::new, |o| o.coin.clone()),
            job: l.job.clone(),
            pos: l.pos.clone(),
            t_out: l.t_out,
            size: money.get(i).map_or(0.0, |m| m.size),
        })
        .collect();
    let took = grant(&held, |i| {
        d.lots.get(i).is_some_and(|l| {
            (!fine || l.fine)
                && age.is_none_or(|age| {
                    !matches!(rule_of(d, l.order, age), Fate::NotSent | Fate::TakenBack)
                })
        })
    });
    let mut out = BTreeMap::new();
    for (i, _) in took.iter().enumerate().filter(|x| *x.1) {
        let (Some(l), Some(m)) = (d.lots.get(i), money.get(i)) else {
            continue;
        };
        let sd = d.orders.get(l.order).map_or(0, |o| o.sd);
        *out.entry((block(l.t_in), month(l.t_in), sd)).or_insert(0.0) += m.usd / GRIDS;
    }
    out
}

/// The rule's row: what it takes away, and the change of the $ on one deposit.
fn rule(d: &Data, money: &[Money]) -> (Vec<String>, Vec<String>) {
    let mut counts = Vec::new();
    let mut change = Vec::new();
    for (book, fine) in [("fine", true), ("every", false)] {
        for age in [AGE, AGE_BESIDE] {
            // per grid / 4: orders not sent, taken back, cancelled unfilled; of the first two the filled ones, their lots and R
            let (mut not_sent, mut back, mut cancelled, mut filled_ns, mut lots, mut r) =
                (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
            let mut r_of: HashMap<usize, (f64, f64)> = HashMap::new();
            for (i, l) in d.lots.iter().enumerate() {
                let e = r_of.entry(l.order).or_default();
                e.0 += 1.0;
                e.1 += money.get(i).map_or(0.0, |m| m.r());
            }
            for (i, o) in d.orders.iter().enumerate() {
                if fine && !o.fine {
                    continue;
                }
                let gone = match rule_of(d, i, age) {
                    Fate::NotSent => {
                        not_sent += 1.0 / GRIDS;
                        true
                    }
                    Fate::TakenBack => {
                        back += 1.0 / GRIDS;
                        true
                    }
                    Fate::Cancelled(_) => {
                        cancelled += 1.0 / GRIDS;
                        false
                    }
                    Fate::Stays => false,
                };
                if let (true, Some(&(n, v))) = (gone, r_of.get(&i)) {
                    filled_ns += 1.0 / GRIDS;
                    lots += n / GRIDS;
                    r += v / GRIDS;
                }
            }
            counts.push(format!(
                "{book}\t{age}\t{}\t{}\t{}\t{}\t{}\t{}",
                four(not_sent),
                four(back),
                four(cancelled),
                four(filled_ns),
                four(lots),
                four(r)
            ));
            let base = deposit(d, money, fine, None);
            let ruled = deposit(d, money, fine, Some(age));
            let keys: std::collections::BTreeSet<_> =
                base.keys().chain(ruled.keys()).copied().collect();
            let diff: Vec<((usize, u32, i8), f64)> = keys
                .into_iter()
                .map(|k| {
                    (
                        k,
                        ruled.get(&k).copied().unwrap_or(0.0)
                            - base.get(&k).copied().unwrap_or(0.0),
                    )
                })
                .collect();
            let parts: [(&str, Part); 6] = [
                ("all", Box::new(|_, _| true)),
                ("oct", Box::new(|m, _| m == 10)),
                ("nov", Box::new(|m, _| m == 11)),
                ("dec", Box::new(|m, _| m == 12)),
                ("long_falls", Box::new(|_, s| s > 0)),
                ("short_rises", Box::new(|_, s| s < 0)),
            ];
            for (part, keep) in parts {
                let mut by = [0.0; BLOCKS];
                for ((b, m, sd), v) in &diff {
                    if keep(*m, *sd) {
                        if let Some(x) = by.get_mut(*b) {
                            *x += v;
                        }
                    }
                }
                let (value, se, lo, hi) =
                    draws(|at| at.iter().filter_map(|&b| by.get(b)).sum::<f64>());
                let sum_of = |m: &BTreeMap<(usize, u32, i8), f64>| {
                    m.iter()
                        .filter(|((_, mo, s), _)| keep(*mo, *s))
                        .map(|x| x.1)
                        .sum::<f64>()
                };
                change.push(format!(
                    "{book}\t{age}\t{part}\t{}\t{}\t{}\t{}\t{}\t{}",
                    four(sum_of(&base)),
                    four(sum_of(&ruled)),
                    four(se),
                    four(value),
                    four(lo),
                    four(hi)
                ));
            }
        }
    }
    (counts, change)
}

/// Half of Bybit's move known already at the send (40 ms old): orders, their lots and R; and the lots filled over 44 ms.
fn known_at_send(d: &Data, money: &[Money]) -> Vec<String> {
    let mut out = Vec::new();
    for (book, fine) in [("fine", true), ("every", false)] {
        let known = |i: usize| {
            d.mark(i)
                .and_then(|m| m.u)
                .is_some_and(|u| u + AGE <= d.send(i))
        };
        let n = d
            .orders
            .iter()
            .enumerate()
            .filter(|(i, o)| (!fine || o.fine) && known(*i))
            .count() as f64
            / GRIDS;
        let set = |f: &dyn Fn(&Lot) -> bool| {
            let v: Vec<f64> = d
                .lots
                .iter()
                .enumerate()
                .filter(|(_, l)| (!fine || l.fine) && f(l))
                .filter_map(|(i, _)| money.get(i).map(|m| m.r()))
                .collect();
            (v.len() as f64 / GRIDS, v.iter().sum::<f64>() / GRIDS)
        };
        let k = set(&|l| known(l.order));
        let late = set(&|l| l.t_in - d.send(l.order) > CANCEL_MS);
        let all = set(&|_| true);
        out.push(format!(
            "{book}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            four(n),
            four(k.0),
            four(k.1),
            four(late.0),
            four(late.1),
            four(all.0),
            four(all.1)
        ));
    }
    out
}

/// One fine lot of the 90 % row.
struct Ninety {
    block: usize,
    i: usize,
    gap: Option<f64>,
    own: bool,
    /// the target's distance on our side, %
    dist: Option<f64>,
}

fn ninety_lots(d: &Data) -> Vec<Ninety> {
    d.lots
        .iter()
        .enumerate()
        .filter_map(|(i, l)| {
            let o = d.orders.get(l.order)?;
            let m = d.mark(l.order)?;
            if !l.fine || !m.clean() {
                return None;
            }
            let dist = m
                .known_px
                .zip(m.ratio_40)
                .map(|(y, r)| y * (1.0 + r / 100.0))
                .map(|target| f64::from(o.sd) * (target / l.p_in - 1.0) * 100.0);
            Some(Ninety {
                block: block(l.t_in),
                i,
                gap: m.gap_less(1),
                own: m.own_move.is_some_and(|x| x < OWN_UNDER),
                dist,
            })
        })
        .collect()
}

/// Share that reached the target less a comparator, over blocks.
fn over(set: &[(usize, bool, f64)]) -> (f64, f64, f64, f64) {
    draws(|at| {
        let (mut s, mut n) = (0.0, 0.0);
        for &b in at {
            for &(_, hit, c) in set.iter().filter(|x| x.0 == b) {
                s += f64::from(u8::from(hit)) - c;
                n += 1.0;
            }
        }
        s / n
    })
}

fn group_row(name: &str, group: &[&Ninety], money: &[Money], base: &[f64]) -> String {
    let m: Vec<Money> = group
        .iter()
        .filter_map(|x| money.get(x.i).copied())
        .collect();
    let r: Vec<f64> = m.iter().map(|x| x.r()).collect();
    let wins: Vec<f64> = r.iter().copied().filter(|&x| x > 0.0).collect();
    let losses: Vec<f64> = r.iter().copied().filter(|&x| x <= 0.0).collect();
    let sorted = |f: fn(&Money) -> f64| {
        let mut v: Vec<f64> = m.iter().map(f).collect();
        v.sort_by(f64::total_cmp);
        v
    };
    let (mfe, mae) = (sorted(|x| x.mfe), sorted(|x| x.mae));
    // the way back: only the lots whose target lies 0.1 % away or more on our side
    let far: Vec<(&Ninety, Money)> = group
        .iter()
        .filter_map(|x| Some((*x, money.get(x.i).copied()?)))
        .filter(|(x, _)| x.dist.is_some_and(|d| d >= NEAR_PCT))
        .collect();
    let near = group.len() - far.len();
    let mut dist: Vec<f64> = far.iter().filter_map(|x| x.0.dist).collect();
    dist.sort_by(f64::total_cmp);
    let share_base = |dd: f64| {
        let n = base.len() as f64;
        (base.partition_point(|&x| x < dd) as f64).mul_add(-1.0, n) / n
    };
    let hits: Vec<(usize, bool, f64)> = far
        .iter()
        .map(|(x, mm)| {
            let dd = x.dist.unwrap_or(f64::INFINITY);
            (x.block, mm.mfe >= dd, share_base(dd))
        })
        .collect();
    let pays: Vec<(usize, bool, f64)> = far
        .iter()
        .map(|(x, mm)| {
            let dd = x.dist.unwrap_or(f64::INFINITY);
            (
                x.block,
                mm.mfe >= dd,
                (mm.r_pct + FEE_PCT) / (mm.r_pct + dd),
            )
        })
        .collect();
    let share = hits.iter().filter(|x| x.1).count() as f64 / hits.len() as f64;
    let (vb, seb, lob, hib) = over(&hits);
    let (vp, sep, lop, hip) = over(&pays);
    let base_mean = mean(&hits.iter().map(|x| x.2).collect::<Vec<_>>());
    let pay_mean = mean(&pays.iter().map(|x| x.2).collect::<Vec<_>>());
    format!(
        "{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        four(group.len() as f64 / GRIDS),
        four(wins.len() as f64 / r.len() as f64),
        four(mean(&r)),
        four(r.iter().sum::<f64>() / GRIDS),
        four(mean(&wins) / -mean(&losses)),
        four(quantile(&mfe, 0.5)),
        four(quantile(&mae, 0.5)),
        four(near as f64 / GRIDS),
        four(quantile(&dist, 0.25)),
        four(quantile(&dist, 0.5)),
        four(quantile(&dist, 0.75)),
        four(hits.len() as f64 / GRIDS),
        four(share),
        four(base_mean),
        four(pay_mean),
        four(seb),
        four(vb),
        four(lob),
        four(hib),
        four(sep),
        four(vp),
        four(lop),
        four(hip),
        if lob > 0.0 && lop > 0.0 { "above_both" } else { "a_near_target" }
    )
}

const NINETY_HEAD: &str = "row\tlots_a_grid\twon\tmean_R\tR_a_grid\tplus_over_minus\tmfe_pct_median\tmae_pct_median\tnear_or_behind_a_grid\tdist_q25\tdist_median\tdist_q75\tfar_lots_a_grid\tshare_reached\tbase_share_same_distance\tpays_even\tse28_base\tshare_less_base\tlo\thi\tse28_pay\tshare_less_pays\tlo_pay\thi_pay\tword";

fn ninety(d: &Data, money: &[Money]) -> Vec<String> {
    let lots = ninety_lots(d);
    let mut base: Vec<f64> = d
        .lots
        .iter()
        .enumerate()
        .filter(|(_, l)| l.fine)
        .filter_map(|(i, _)| money.get(i).map(|m| m.mfe))
        .collect();
    base.sort_by(f64::total_cmp);
    let mut gaps: Vec<f64> = lots.iter().filter_map(|x| x.gap).collect();
    gaps.sort_by(f64::total_cmp);
    let (a, b) = (quantile(&gaps, 1.0 / 3.0), quantile(&gaps, 2.0 / 3.0));
    let mut out = Vec::new();
    let groups: [(String, Group); 5] = [
        ("all_fine_with_bybit".into(), Box::new(|_| true)),
        (
            format!("gap_known_low_third_under_{a:.3}"),
            Box::new(move |x| x.gap.is_some_and(|g| g < a)),
        ),
        (
            "gap_known_mid_third".into(),
            Box::new(move |x| x.gap.is_some_and(|g| g >= a && g < b)),
        ),
        (
            format!("gap_known_top_third_from_{b:.3}"),
            Box::new(move |x| x.gap.is_some_and(|g| g >= b)),
        ),
        ("own_bybit_under_2.5pct".into(), Box::new(|x| x.own)),
    ];
    for (name, keep) in groups {
        let of: Vec<&Ninety> = lots.iter().filter(|x| keep(x)).collect();
        out.push(group_row(&name, &of, money, &base));
    }
    out
}

pub fn run(a: &Args) -> Result<()> {
    std::fs::create_dir_all(&a.out)?;
    let d = load(&a.dir, &a.marks)?;
    let money = money(&a.dir, d.lots.len())?;
    write(&a.out.join("test.tsv"), TEST_HEAD, &test(&d, &money))?;
    write(
        &a.out.join("orders-by-group.tsv"),
        "book\tgroup\torders_a_grid\tshare_filled\tR_an_order",
        &orders_by_group(&d, &money),
    )?;
    let (counts, change) = rule(&d, &money);
    write(
        &a.out.join("rule-counts.tsv"),
        "book\tage_ms\tnot_sent\ttaken_back\tcancelled_unfilled\tof_the_taken_and_not_sent_filled_orders\ttheir_lots\ttheir_R",
        &counts,
    )?;
    write(
        &a.out.join("rule-deposit.tsv"),
        "book\tage_ms\tpart\tusd_base\tusd_rule\ttwo_point_eight_se\tchange\tlo\thi",
        &change,
    )?;
    write(
        &a.out.join("known-at-send.tsv"),
        "book\torders_known_at_send\ttheir_lots\ttheir_R\tlots_over_44ms\ttheir_R_late\tlots_all\tR_all",
        &known_at_send(&d, &money),
    )?;
    write(&a.out.join("ninety.tsv"), NINETY_HEAD, &ninety(&d, &money))?;
    write(
        &a.out.join("rows.tsv"),
        "book\trow\tlots_a_grid\tcoins\tmean_R\tR_a_grid\twon",
        &rows(&d, &money),
    )?;
    for f in [
        "test",
        "orders-by-group",
        "rule-counts",
        "rule-deposit",
        "known-at-send",
        "ninety",
        "rows",
    ] {
        println!(
            "== {f}\n{}",
            std::fs::read_to_string(a.out.join(format!("{f}.tsv")))?
        );
    }
    Ok(())
}
