//! The tables of the page's points 2 to 5: the rows of every book and exit (the word belongs to the main cell alone), our own lots inside and outside the events, the deposit of the main cell.

use super::blind::three_largest;
use super::read::{self, Ev, Lot, Own, FIRST_DAY, HALF_DAY, LAST_DAY};
use super::run::EXITS;
use super::stats::band;
use crate::wickentry::newhighs::event::DAY_MS;
use crate::wickentry::newhighs::stats::holm;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize};
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::PathBuf;

/// Under this price step (% of the price) a coin's step is «fine».
const FINE_STEP: f64 = 0.01;
/// The risk of one lot and the deposit, $.
const RISK: f64 = 5.0;
const DEPOSIT: f64 = 500.0;
/// 4 December 2026: one day with a large share of the fall lots of the main cell.
const CRASH_DAY: i64 = FIRST_DAY + 64;

#[derive(clap::Args, Debug)]
pub struct TableArgs {
    /// the directory of `events.tsv` and `lots.tsv`
    #[arg(long)]
    pub run: PathBuf,
    /// `lots.tsv` of cell 1504 with mended exits
    #[arg(long)]
    pub own: PathBuf,
    /// the directory of the tables
    #[arg(long)]
    pub out: PathBuf,
}

fn mean(v: &[f64]) -> f64 {
    if v.is_empty() {
        f64::NAN
    } else {
        v.iter().sum::<f64>() / f64_from_usize(v.len())
    }
}

fn share(k: usize, n: usize) -> f64 {
    100.0 * f64_from_usize(k) / f64_from_usize(n.max(1))
}

const ROW_HEADER: &str = "book\tdepth\texit\tside\tset\tn\tmean_net_r\tlo_3day\thi_3day\tlo_coinday\thi_coinday\tp_3day\tholm_2\tmean_gross_r\ttake_pct\tnet_win_pct\tmean_win_r\tmean_loss_r\thalf1_r\thalf1_n\thalf2_r\thalf2_n\twithout_3_coins_r\tzero_gross_r\tzero_take_pct\ttime_pct\ttime_r";

/// The sets of a table: all, without the events that hold a blow, the fine price step, without 4 December.
const SETS: [&str; 4] = ["all", "no_blow", "fine_step", "no_4dec"];

fn in_set(l: &Lot, set: &str) -> bool {
    match set {
        "no_blow" => !l.blow,
        "fine_step" => l.step_pct < FINE_STEP,
        "no_4dec" => l.day() != CRASH_DAY,
        _ => true,
    }
}

fn side_name(d: Option<i64>) -> &'static str {
    match d {
        None => "both",
        Some(1) => "rise",
        _ => "fall",
    }
}

/// The row of one set of lots; `holm_p` is filled by the caller for the two sides.
fn row(v: &[&Lot], x: usize, holm_p: Option<f64>) -> String {
    let net: Vec<f64> = v.iter().map(|l| l.exit(x).net).collect();
    let by = |key: fn(&Lot) -> String| {
        band(
            &v.iter()
                .map(|l| (key(l), l.exit(x).net))
                .collect::<Vec<_>>(),
        )
    };
    let blocks = by(Lot::block);
    let days = by(Lot::coin_day);
    let gross: Vec<f64> = v.iter().map(|l| l.exit(x).gross).collect();
    let wins: Vec<f64> = net.iter().copied().filter(|&r| r > 0.0).collect();
    let losses: Vec<f64> = net.iter().copied().filter(|&r| r <= 0.0).collect();
    let half = |second: bool| -> Vec<f64> {
        v.iter()
            .filter(|l| (l.day() >= HALF_DAY) == second)
            .map(|l| l.exit(x).net)
            .collect()
    };
    let (h1, h2) = (half(false), half(true));
    let big: BTreeSet<&str> = three_largest(v.iter().map(|l| l.sym.as_str()))
        .into_iter()
        .map(|c| c.0)
        .collect();
    let rest: Vec<f64> = v
        .iter()
        .filter(|l| !big.contains(l.sym.as_str()))
        .map(|l| l.exit(x).net)
        .collect();
    let timed: Vec<f64> = v
        .iter()
        .filter(|l| l.exit(x).how == read::HOW_TIME)
        .map(|l| l.exit(x).net)
        .collect();
    let takes = v.iter().filter(|l| l.exit(x).how == read::HOW_TAKE).count();
    format!(
        "{}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{}\t{:.4}\t{:.1}\t{:.1}\t{:.4}\t{:.4}\t{:.4}\t{}\t{:.4}\t{}\t{:.4}\t{:.4}\t{:.1}\t{:.1}\t{:.4}",
        v.len(),
        blocks.mean,
        blocks.lo,
        blocks.hi,
        days.lo,
        days.hi,
        blocks.p,
        holm_p.map_or(String::new(), |p| format!("{p:.4}")),
        mean(&gross),
        share(takes, v.len()),
        share(wins.len(), v.len()),
        mean(&wins),
        mean(&losses),
        mean(&h1),
        h1.len(),
        mean(&h2),
        h2.len(),
        mean(&rest),
        mean(&v.iter().map(|l| l.zero_gross).collect::<Vec<_>>()),
        100.0 * mean(&v.iter().map(|l| l.zero_win).collect::<Vec<_>>()),
        share(timed.len(), v.len()),
        mean(&timed),
    )
}

fn rows(lots: &[Lot]) -> String {
    let mut out = format!("{ROW_HEADER}\n");
    let keys: BTreeSet<(&str, &str)> = lots
        .iter()
        .map(|l| (l.book.as_str(), l.depth.as_str()))
        .collect();
    for (book, depth) in keys {
        for (x, exit) in EXITS.iter().enumerate() {
            for set in SETS {
                let of = |d: Option<i64>| -> Vec<&Lot> {
                    lots.iter()
                        .filter(|l| l.book == book && l.depth == depth && in_set(l, set))
                        .filter(|l| d.is_none_or(|d| l.d == d))
                        .collect()
                };
                let sides = [of(Some(1)), of(Some(-1))];
                let p = sides.each_ref().map(|v| {
                    band(
                        &v.iter()
                            .map(|l| (l.block(), l.exit(x).net))
                            .collect::<Vec<_>>(),
                    )
                    .p
                });
                let adjusted = holm(&p);
                for (k, (d, v)) in [Some(1), Some(-1), None]
                    .into_iter()
                    .zip(sides.into_iter().chain([of(None)]))
                    .enumerate()
                {
                    let _ = writeln!(
                        out,
                        "{book}\t{depth}\t{exit}\t{}\t{set}\t{}",
                        side_name(d),
                        row(&v, x, adjusted.get(k).copied())
                    );
                }
            }
        }
    }
    out
}

/// Our own lots inside an event of the main book against those outside: R and the share stopped within 1 s.
fn own_table(events: &[Ev], own: &[Own]) -> String {
    let mut out = String::from(
        "group\tlots_a_grid\tmean_r\tlo_3day\thi_3day\tstopped_1s_pct\tsum_r_a_grid\n",
    );
    let mut groups: [Vec<&Own>; 3] = Default::default();
    let mut grids = BTreeSet::new();
    for o in own {
        let day = o.t_in.div_euclid(DAY_MS);
        if !(FIRST_DAY..=LAST_DAY).contains(&day) || !o.r.is_finite() {
            continue;
        }
        grids.insert(o.grid);
        let k = match read::inside(events, &o.sym, o.t_in) {
            None => 0,
            Some(e) if e.d == o.s => 1,
            Some(_) => 2,
        };
        if let Some(g) = groups.get_mut(k) {
            g.push(o);
        }
    }
    let g = f64_from_usize(grids.len().max(1));
    let names = ["outside", "inside_along", "inside_against"];
    for (name, v) in names.iter().zip(&groups) {
        let b = band(
            &v.iter()
                .map(|o| {
                    (
                        format!("{}", (o.t_in.div_euclid(DAY_MS) - FIRST_DAY).div_euclid(3)),
                        o.r,
                    )
                })
                .collect::<Vec<_>>(),
        );
        let _ = writeln!(
            out,
            "{name}\t{:.1}\t{:.4}\t{:.4}\t{:.4}\t{:.1}\t{:.1}",
            f64_from_usize(v.len()) / g,
            b.mean,
            b.lo,
            b.hi,
            share(v.iter().filter(|o| o.stopped_1s).count(), v.len()),
            v.iter().map(|o| o.r).sum::<f64>() / g,
        );
    }
    out
}

/// The most lots open at once, and the mean number open while one is.
fn open_at_once(v: &[&Lot]) -> (usize, f64) {
    let mut steps: Vec<(i64, i64)> = v
        .iter()
        .flat_map(|l| [(l.t_fill, 1), (l.tgt().t, -1)])
        .collect();
    steps.sort_unstable();
    let (mut open, mut top, mut last, mut held, mut busy) = (0i64, 0i64, 0i64, 0i64, 0i64);
    for (t, s) in steps {
        if open > 0 {
            held += open * (t - last);
            busy += t - last;
        }
        open += s;
        top = top.max(open);
        last = t;
    }
    (
        usize::try_from(top).unwrap_or(0),
        f64_from_i64(held) / f64_from_i64(busy.max(1)),
    )
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}

/// The deposit of one set of lots: 5 $ of risk a lot, so a lot's $ = 5 R.
fn money(name: &str, v: &[&Lot]) -> String {
    let mut by_exit: Vec<&&Lot> = v.iter().collect();
    by_exit.sort_by_key(|l| l.tgt().t);
    let usd: Vec<f64> = by_exit.iter().map(|l| RISK * l.tgt().net).collect();
    let (mut equity, mut peak, mut draw) = (0.0f64, 0.0f64, 0.0f64);
    let mut days: BTreeMap<i64, f64> = BTreeMap::new();
    let mut months: BTreeMap<&str, f64> = BTreeMap::new();
    for (l, u) in by_exit.iter().zip(&usd) {
        equity += u;
        peak = peak.max(equity);
        draw = draw.max(peak - equity);
        *days.entry(l.tgt().t.div_euclid(DAY_MS)).or_default() += u;
        *months.entry(l.month.as_str()).or_default() += u;
    }
    let daily: Vec<f64> = (FIRST_DAY..=LAST_DAY)
        .map(|d| days.get(&d).copied().unwrap_or(0.0))
        .collect();
    let m = mean(&daily);
    let sd = (daily.iter().map(|x| (x - m) * (x - m)).sum::<f64>()
        / f64_from_usize(daily.len().saturating_sub(1).max(1)))
    .sqrt();
    let sharpe = m / sd * 365.0f64.sqrt();
    let wins = usd.iter().filter(|&&u| u > 0.0).count();
    let pct = |l: &Lot| 100.0 * f64_from_i64((l.entry - l.stop).abs()) / f64_from_i64(l.entry);
    let win_pct: Vec<f64> = v
        .iter()
        .filter(|l| l.tgt().net > 0.0)
        .map(|l| l.tgt().net * pct(l))
        .collect();
    let loss_pct: Vec<f64> = v
        .iter()
        .filter(|l| l.tgt().net <= 0.0)
        .map(|l| l.tgt().net * pct(l))
        .collect();
    let won_mae: Vec<f64> = v
        .iter()
        .filter(|l| l.tgt().net > 0.0)
        .map(|l| l.mae)
        .collect();
    let (top_open, mean_open) = open_at_once(v);
    let month_list: Vec<String> = months.iter().map(|(k, u)| format!("{k}:{u:.0}")).collect();
    format!(
        "{name}\t{:.0}\t{:.0}\t{:.1}\t{sharpe:.2}\t{}\t{:.1}\t{:.0}\t{:.0}\t{:.2}\t{:.2}\t{:.2}\t{}\t{:.0}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\t{top_open}\t{mean_open:.2}\t{:.3}\n",
        equity,
        draw,
        100.0 * draw / DEPOSIT,
        v.len(),
        share(wins, v.len()),
        usd.iter().filter(|&&u| u > 0.0).sum::<f64>(),
        usd.iter().filter(|&&u| u <= 0.0).sum::<f64>(),
        usd.iter().copied().fold(f64::INFINITY, f64::min),
        mean(&v.iter().map(|l| l.mfe).collect::<Vec<_>>()),
        mean(&v.iter().map(|l| l.mae).collect::<Vec<_>>()),
        month_list.join(" "),
        median(v.iter().map(|l| pct(l) * 10.0).collect()) / 10.0,
        mean(&win_pct),
        mean(&loss_pct),
        mean(&won_mae),
        median(won_mae.clone()),
        share(won_mae.iter().filter(|&&x| x < -0.5).count(), won_mae.len()),
        median(v.iter().map(|l| l.under_min).collect()),
        mean(&v.iter().map(|l| l.under_min).collect::<Vec<_>>()),
        v.iter().map(|l| l.tgt().net).fold(f64::INFINITY, f64::min),
        take_mean(v),
    )
}

/// The net R of the lots that took the target, as a mean (the slip aside).
fn take_mean(v: &[&Lot]) -> f64 {
    mean(
        &v.iter()
            .filter(|l| l.tgt().how == read::HOW_TAKE)
            .map(|l| l.tgt().net)
            .collect::<Vec<_>>(),
    )
}

const MONEY_HEADER: &str = "set\tprofit_usd\tdrawdown_usd\tdrawdown_pct\tsharpe\ttrades\twon_pct\tplus_usd\tminus_usd\tworst_usd\tmfe_mean_stops\tmae_mean_stops\tmonths_usd\tstop_med_pct\tmean_win_pct\tmean_loss_pct\twon_mae_mean_stops\twon_mae_med_stops\twon_over_half_stop_pct\tunder_min_med\tunder_min_mean\tworst_r\topen_max\topen_mean\ttake_mean_r";

fn money_table(lots: &[Lot]) -> String {
    let mut out = format!("{MONEY_HEADER}\n");
    for (book, depth) in [("m10", "half"), ("slow", "half")] {
        for set in ["all", "no_blow", "no_4dec"] {
            for d in [None, Some(1i64), Some(-1)] {
                let v: Vec<&Lot> = lots
                    .iter()
                    .filter(|l| l.book == book && l.depth == depth && in_set(l, set))
                    .filter(|l| d.is_none_or(|d| l.d == d))
                    .collect();
                if !v.is_empty() {
                    let _ = write!(
                        out,
                        "{}",
                        money(&format!("{book}/{set}/{}", side_name(d)), &v)
                    );
                }
            }
        }
    }
    out
}

pub fn run(a: &TableArgs) -> Result<()> {
    let events = read::events(&a.run.join("events.tsv"))?;
    let lots = read::lots(&a.run.join("lots.tsv"))?;
    let own = read::own(&a.own)?;
    std::fs::create_dir_all(&a.out)?;
    std::fs::write(a.out.join("explosion-rows.tsv"), rows(&lots))?;
    std::fs::write(a.out.join("explosion-own.tsv"), own_table(&events, &own))?;
    std::fs::write(a.out.join("explosion-money.tsv"), money_table(&lots))?;
    println!("tables written to {}", a.out.display());
    Ok(())
}
