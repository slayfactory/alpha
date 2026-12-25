//! The tables: one row a cell (k, rate band, side, exit), for the order as it is and for each control.

use super::run::{Fill, Out, KS, VARIANTS};
use super::sim::EXITS;
use super::{Args, D0, DAY_MS};
use alpha::wickwalk::num::{f64_from_u64, f64_from_usize, usize_from_f64};
use anyhow::Result;
use std::collections::BTreeMap;
use std::fs;

/// (name, from, below), % of the predicted rate
pub const BANDS: [(&str, f64, f64); 6] = [
    ("0.1-0.3", 0.1, 0.3),
    ("0.3-0.5", 0.3, 0.5),
    ("0.5-1", 0.5, 1.0),
    ("1+", 1.0, 1e9),
    ("0.1+", 0.1, 1e9),
    ("0.3+", 0.3, 1e9),
];
const SIDES: [(&str, i64); 3] = [("all", 0), ("long", 1), ("short", -1)];
/// the account: dollars risked by the stop, the most in one position, the deposit
const RISK: f64 = 5.0;
const CAP: f64 = 500.0;
const DEPOSIT: f64 = 500.0;
const DRAWS: usize = 2_000;

pub struct Rng(pub u64);

impl Rng {
    pub fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let n = u64::try_from(n).unwrap_or(1).max(1);
        usize_from_f64(f64_from_u64(self.0 % n))
    }
}

/// The 95 % band of the mean % a fill, stamps drawn whole.
fn band(per_stamp: &[(f64, usize)]) -> (f64, f64) {
    if per_stamp.len() < 2 {
        return (f64::NAN, f64::NAN);
    }
    let mut rng = Rng(1);
    let mut means: Vec<f64> = (0..DRAWS)
        .map(|_| {
            let (mut s, mut n) = (0.0, 0_usize);
            for _ in 0..per_stamp.len() {
                if let Some(&(x, m)) = per_stamp.get(rng.below(per_stamp.len())) {
                    s += x;
                    n += m;
                }
            }
            s / f64_from_usize(n.max(1))
        })
        .collect();
    means.sort_by(f64::total_cmp);
    let at = |q: f64| {
        means
            .get(usize_from_f64(q * f64_from_usize(DRAWS - 1)))
            .copied()
            .unwrap_or(f64::NAN)
    };
    (at(0.025), at(0.975))
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}

fn mean(v: &[f64]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.iter().sum::<f64>() / f64_from_usize(v.len())
}

/// The dollars in a position whose stop is `stop` % away (the cap without a stop).
pub fn size(stop: f64) -> f64 {
    if stop > 0.0 {
        CAP.min(RISK / (stop / 100.0))
    } else {
        CAP
    }
}

/// One deposit for all positions open together, first come first served: `(in, out, dollars asked)` in the order of `in`; which
/// are taken. A position that does not fit whole is not taken.
pub fn first_come(v: &[(i64, i64, f64)]) -> Vec<bool> {
    let mut held: Vec<(i64, f64)> = Vec::new();
    v.iter()
        .map(|&(from, until, ask)| {
            held.retain(|h| h.0 > from);
            let free = DEPOSIT - held.iter().map(|h| h.1).sum::<f64>();
            let fits = ask <= free + 1e-9;
            if fits {
                held.push((until, ask));
            }
            fits
        })
        .collect()
}

struct Trade {
    t: i64,
    coin: usize,
    net: f64,
    up: f64,
    down: f64,
    usd: f64,
    at: i64,
    until: i64,
    pos: f64,
    step_pct: f64,
    usd1s: f64,
    beyond: f64,
    filled_at_size: bool,
}

fn trade(f: &Fill, exit: usize) -> Option<Trade> {
    let c = f.exits.get(exit).copied().flatten()?;
    let pos = size(c.stop);
    Some(Trade {
        t: f.t,
        coin: f.coin,
        net: c.net,
        up: c.up,
        down: c.down,
        usd: c.net / 100.0 * pos,
        at: f.at,
        until: c.until,
        pos,
        step_pct: f.step_pct,
        usd1s: f.usd1s,
        beyond: f.beyond,
        filled_at_size: f.beyond >= pos,
    })
}

pub const HEAD: &str = "k\tband\tside\texit\tfills\tstamps\tfills_before_T\tmean_before_T\twon_pct\tmean_pct\tworst_pct\tsum_pct\tplus_over_minus\tfor_med\tfor_max\tagainst_med\tagainst_worst\tlo95\thi95\tsum_no_best_stamp\tsum_no_best_coin\tsum_no_best_day\toct\tnov\tdec\tn_step_small\tmean_step_small\tn_step_big\tmean_step_big\tusd_sum\tusd_month\tdeposit_pct_month\tmax_fall_usd\tsharpe_day\tat_stamp_med\tat_stamp_max\tusd_1s_med\tbeyond_med\tshare_beyond_ge_size\tusd_fills";

/// One row; `None` for an empty cell.
fn row(v: &[Trade], span: f64) -> Option<String> {
    if v.is_empty() {
        return None;
    }
    let n = v.len();
    let mut stamps: BTreeMap<i64, (f64, usize)> = BTreeMap::new();
    let mut coins: BTreeMap<usize, f64> = BTreeMap::new();
    let mut months = [0.0; 3];
    // the dollars: only what the one deposit can pay for, in the order of the fills
    let mut order: Vec<&Trade> = v.iter().collect();
    order.sort_by_key(|x| (x.t + x.at, x.coin));
    let asked: Vec<(i64, i64, f64)> = order.iter().map(|x| (x.t + x.at, x.until, x.pos)).collect();
    let paid: Vec<&Trade> = order
        .into_iter()
        .zip(first_come(&asked))
        .filter_map(|(x, fits)| fits.then_some(x))
        .collect();
    let mut days: BTreeMap<i64, f64> = BTreeMap::new();
    for x in &paid {
        *days.entry(x.t.div_euclid(DAY_MS) - D0).or_default() += x.usd;
    }
    let mut day_net: BTreeMap<i64, f64> = BTreeMap::new();
    let (mut plus, mut minus, mut sum) = (0.0, 0.0, 0.0);
    for x in v {
        let s = stamps.entry(x.t).or_default();
        s.0 += x.net;
        s.1 += 1;
        *coins.entry(x.coin).or_default() += x.net;
        let day = x.t.div_euclid(DAY_MS) - D0;
        let m = if day < 31 {
            0
        } else if day < 61 {
            1
        } else {
            2
        };
        if let Some(slot) = months.get_mut(m) {
            *slot += x.net;
        }
        *day_net.entry(day).or_default() += x.net;
        sum += x.net;
        if x.net > 0.0 {
            plus += x.net;
        } else {
            minus -= x.net;
        }
    }
    let per_stamp: Vec<(f64, usize)> = stamps.values().copied().collect();
    let (lo, hi) = band(&per_stamp);
    let best = |it: &mut dyn Iterator<Item = f64>| it.fold(0.0_f64, f64::max);
    let no_stamp = sum - best(&mut per_stamp.iter().map(|s| s.0));
    let no_coin = sum - best(&mut coins.values().copied());
    let no_day = sum - best(&mut day_net.values().copied());
    let pre: Vec<f64> = v.iter().filter(|x| x.at < 0).map(|x| x.net).collect();
    let small: Vec<f64> = v
        .iter()
        .filter(|x| x.step_pct < 0.01)
        .map(|x| x.net)
        .collect();
    let big: Vec<f64> = v
        .iter()
        .filter(|x| x.step_pct >= 0.01)
        .map(|x| x.net)
        .collect();
    // dollars in time order: the largest fall of the running sum
    let (mut run, mut top, mut fall) = (0.0, 0.0_f64, 0.0_f64);
    for x in &paid {
        run += x.usd;
        top = top.max(run);
        fall = fall.max(top - run);
    }
    let usd: f64 = paid.iter().map(|x| x.usd).sum();
    let day_mean = usd / span;
    let var = (days.values().map(|d| (d - day_mean).powi(2)).sum::<f64>()
        + (span - f64_from_usize(days.len())) * day_mean.powi(2))
        / (span - 1.0);
    let sharpe = day_mean / var.sqrt() * 365.0_f64.sqrt();
    let month = usd / span * 30.0;
    let at_stamp: Vec<f64> = per_stamp.iter().map(|s| f64_from_usize(s.1)).collect();
    let at_max = at_stamp.iter().copied().fold(0.0_f64, f64::max);
    let won = v.iter().filter(|x| x.net > 0.0).count();
    let fit = v.iter().filter(|x| x.filled_at_size).count();
    Some(format!(
        "{n}\t{}\t{}\t{:.3}\t{:.1}\t{:.3}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{lo:.3}\t{hi:.3}\t{no_stamp:.2}\t{no_coin:.2}\t{no_day:.2}\t{:.2}\t{:.2}\t{:.2}\t{}\t{:.3}\t{}\t{:.3}\t{usd:.2}\t{month:.2}\t{:.2}\t{fall:.2}\t{sharpe:.2}\t{:.0}\t{at_max:.0}\t{:.0}\t{:.0}\t{:.2}\t{}",
        stamps.len(),
        pre.len(),
        mean(&pre),
        100.0 * f64_from_usize(won) / f64_from_usize(n),
        sum / f64_from_usize(n),
        v.iter().map(|x| x.net).fold(f64::INFINITY, f64::min),
        sum,
        plus / minus,
        median(v.iter().map(|x| x.up).collect()),
        v.iter().map(|x| x.up).fold(0.0_f64, f64::max),
        median(v.iter().map(|x| x.down).collect()),
        v.iter().map(|x| x.down).fold(0.0_f64, f64::min),
        months.first().copied().unwrap_or(0.0),
        months.get(1).copied().unwrap_or(0.0),
        months.get(2).copied().unwrap_or(0.0),
        small.len(),
        mean(&small),
        big.len(),
        mean(&big),
        month / DEPOSIT * 100.0,
        median(at_stamp.clone()),
        median(v.iter().map(|x| x.usd1s).collect()),
        median(v.iter().map(|x| x.beyond).collect()),
        f64_from_usize(fit) / f64_from_usize(n),
        paid.len(),
    ))
}

/// Every cell of the chosen fills of one variant.
fn table(fills: &[Fill], variant: usize, span: f64, keep: &dyn Fn(&Fill) -> bool) -> String {
    let mut out = format!("{HEAD}\n");
    for (ki, &k) in KS.iter().enumerate() {
        let of_k: Vec<&Fill> = fills
            .iter()
            .filter(|f| f.variant == variant && f.k == ki && keep(f))
            .collect();
        for (band_name, lo, hi) in BANDS {
            for (side_name, side) in SIDES {
                let of: Vec<&&Fill> = of_k
                    .iter()
                    .filter(|f| {
                        let a = f.rate.abs() * 100.0;
                        a >= lo && a < hi && (side == 0 || f.side == side)
                    })
                    .collect();
                for (e, (exit_name, _)) in EXITS.iter().enumerate() {
                    let v: Vec<Trade> = of.iter().filter_map(|f| trade(f, e)).collect();
                    if let Some(r) = row(&v, span) {
                        out += &format!("{k}\t{band_name}\t{side_name}\t{exit_name}\t{r}\n");
                    }
                }
            }
        }
    }
    out
}

/// What a later cancel adds: fills and the mean of two exits.
fn cancels(fills: &[Fill]) -> String {
    let mut out = String::from("k\tband\tcancel\tfills\tmean_10s\tmean_take1+stop1:1\n");
    for (ki, &k) in KS.iter().enumerate() {
        for (band_name, lo, hi) in BANDS {
            for (vi, var) in VARIANTS.iter().enumerate() {
                if var.shift != 0 || var.flight != 4 {
                    continue;
                }
                let of: Vec<&Fill> = fills
                    .iter()
                    .filter(|f| {
                        let a = f.rate.abs() * 100.0;
                        f.variant == vi && f.k == ki && a >= lo && a < hi
                    })
                    .collect();
                if of.is_empty() {
                    continue;
                }
                let pick = |e: usize| {
                    mean(
                        &of.iter()
                            .filter_map(|f| f.exits.get(e).copied().flatten())
                            .map(|c| c.net)
                            .collect::<Vec<_>>(),
                    )
                };
                out += &format!(
                    "{k}\t{band_name}\t{}\t{}\t{:.3}\t{:.3}\n",
                    var.cancel,
                    of.len(),
                    pick(1),
                    pick(7)
                );
            }
        }
    }
    out
}

/// The sum by hour of the day, both wide bands.
fn hours(fills: &[Fill]) -> String {
    let mut out = String::from("k\tband\tside\texit\thour\tfills\tsum_pct\n");
    for (ki, &k) in KS.iter().enumerate() {
        for ((band_name, lo, hi), (side_name, side)) in BANDS
            .iter()
            .skip(4)
            .flat_map(|b| SIDES.iter().map(move |s| (b, s)))
        {
            for (e, (exit_name, _)) in EXITS.iter().enumerate() {
                let mut by: BTreeMap<i64, (usize, f64)> = BTreeMap::new();
                for f in fills
                    .iter()
                    .filter(|f| f.variant == 0 && f.k == ki && (*side == 0 || f.side == *side))
                {
                    let a = f.rate.abs() * 100.0;
                    let Some(c) = f.exits.get(e).copied().flatten() else {
                        continue;
                    };
                    if a >= *lo && a < *hi {
                        let slot = by.entry(f.t.rem_euclid(DAY_MS) / 3_600_000).or_default();
                        slot.0 += 1;
                        slot.1 += c.net;
                    }
                }
                for (h, (n, s)) in by {
                    out +=
                        &format!("{k}\t{band_name}\t{side_name}\t{exit_name}\t{h}\t{n}\t{s:.2}\n");
                }
            }
        }
    }
    out
}

fn list(fills: &[Fill], coins: &[&str]) -> String {
    let mut out = String::from(
        "variant\tcoin\tstamp_ms\tpredicted_pct\tside\tk\tfill_ms\tusd_1s\tusd_beyond",
    );
    for (name, _) in EXITS {
        out += &format!("\t{name}");
    }
    out.push('\n');
    for f in fills.iter().filter(|f| f.variant < 3) {
        out += &format!(
            "{}\t{}\t{}\t{:.4}\t{}\t{}\t{}\t{:.0}\t{:.0}",
            VARIANTS.get(f.variant).map_or("", |v| v.name),
            coins.get(f.coin).copied().unwrap_or(""),
            f.t,
            f.rate * 100.0,
            f.side,
            KS.get(f.k).copied().unwrap_or(0.0),
            f.at,
            f.usd1s,
            f.beyond
        );
        for c in f.exits {
            out += &c.map_or_else(|| "\t".into(), |c| format!("\t{:.3}", c.net));
        }
        out.push('\n');
    }
    out
}

fn quantiles(mut v: Vec<f64>) -> String {
    v.sort_by(f64::total_cmp);
    let at = |q: f64| {
        v.get(usize_from_f64(
            q * f64_from_usize(v.len().saturating_sub(1)),
        ))
        .copied()
        .unwrap_or(f64::NAN)
    };
    format!("{:.3}\t{:.3}\t{:.3}", at(0.1), at(0.5), at(0.9))
}

/// The predicted rate beside the paid one, by period and by band of the predicted.
fn rates(preds: &[(String, i64, i64, f64, f64)]) -> String {
    let mut out = String::from(
        "hours\tband_of_predicted\tn\tsame_sign_pct\tpredicted_over_paid_p10\tp50\tp90\tgap_pct_of_price_p10\tp50\tp90\tpaid_under_0.1\n",
    );
    for hours in [0, 1, 4, 8] {
        for (name, lo, hi) in BANDS {
            let of: Vec<(f64, f64)> = preds
                .iter()
                .filter(|p| {
                    let a = p.3.abs() * 100.0;
                    (hours == 0 || p.2 == hours) && a >= lo && a < hi
                })
                .map(|p| (p.3, p.4))
                .collect();
            if of.is_empty() {
                continue;
            }
            let n = f64_from_usize(of.len());
            let same = of.iter().filter(|p| p.0 * p.1 > 0.0).count();
            out += &format!(
                "{hours}\t{name}\t{}\t{:.1}\t{}\t{}\t{}\n",
                of.len(),
                100.0 * f64_from_usize(same) / n,
                quantiles(
                    of.iter()
                        .filter(|p| p.1 != 0.0)
                        .map(|p| p.0 / p.1)
                        .collect()
                ),
                quantiles(of.iter().map(|p| (p.0 - p.1).abs() * 100.0).collect()),
                of.iter().filter(|p| p.1.abs() < 0.001).count()
            );
        }
    }
    let missed = preds
        .iter()
        .filter(|p| p.3.abs() < 0.001 && p.4.abs() >= 0.001)
        .count();
    out += &format!("# paid 0.1 % or more, predicted under it (not traded): {missed}\n");
    out
}

/// (k, band, side, exit, month)
type Month = (usize, usize, usize, usize, String);

/// The sum by calendar month, the order as it is.
fn months(fills: &[Fill]) -> String {
    let mut by: BTreeMap<Month, (usize, f64)> = BTreeMap::new();
    for f in fills.iter().filter(|f| f.variant == 0) {
        let month = chrono::DateTime::from_timestamp_millis(f.t)
            .map_or_else(String::new, |d| d.format("%Y-%m").to_string());
        let a = f.rate.abs() * 100.0;
        for (b, (_, lo, hi)) in BANDS.iter().enumerate() {
            for (s, (_, side)) in SIDES.iter().enumerate() {
                if a < *lo || a >= *hi || (*side != 0 && f.side != *side) {
                    continue;
                }
                for (e, c) in f.exits.iter().enumerate() {
                    if let Some(c) = c {
                        let slot = by.entry((f.k, b, s, e, month.clone())).or_default();
                        slot.0 += 1;
                        slot.1 += c.net;
                    }
                }
            }
        }
    }
    let mut out = String::from("k\tband\tside\texit\tmonth\tfills\tsum_pct\n");
    for ((k, b, s, e, month), (n, sum)) in by {
        out += &format!(
            "{}\t{}\t{}\t{}\t{month}\t{n}\t{sum:.2}\n",
            KS.get(k).copied().unwrap_or(0.0),
            BANDS.get(b).map_or("", |x| x.0),
            SIDES.get(s).map_or("", |x| x.0),
            EXITS.get(e).map_or("", |x| x.0)
        );
    }
    out
}

/// `span`: the days of the sample, for the account by month and the Sharpe.
pub fn write(a: &Args, out: &Out, coins: &[&str], span: f64) -> Result<()> {
    fs::write(a.out.join("months.tsv"), months(&out.fills))?;
    fs::write(a.out.join("predicted-vs-paid.tsv"), rates(&out.preds))?;
    let fills = &out.fills;
    for (vi, var) in VARIANTS.iter().enumerate() {
        if var.cancel != 5_000 && var.cancel != 500 {
            continue;
        }
        let name = if vi == 0 {
            "cells.tsv".to_string()
        } else {
            format!("cells-{}.tsv", var.name)
        };
        fs::write(a.out.join(name), table(fills, vi, span, &|_| true))?;
    }
    fs::write(
        a.out.join("before-T.tsv"),
        table(fills, 0, span, &|f| f.at < 0),
    )?;
    fs::write(a.out.join("cancel.tsv"), cancels(fills))?;
    fs::write(a.out.join("hours.tsv"), hours(fills))?;
    fs::write(a.out.join("fills.tsv"), list(fills, coins))?;
    let mut orders = String::from("variant\tk\tsent\trefused\n");
    for (&(vi, ki), &(sent, refused)) in &out.orders {
        orders += &format!(
            "{}\t{}\t{sent}\t{refused}\n",
            VARIANTS.get(vi).map_or("", |v| v.name),
            KS.get(ki).copied().unwrap_or(0.0)
        );
    }
    fs::write(a.out.join("orders.tsv"), orders)?;
    Ok(())
}
