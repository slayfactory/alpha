//! `book meta step` (the critic's reading of 23.12, edits 1 - 5): is the model the price step? The same fit with the labels shuffled inside (month, size) and also inside the step, twelve seeds; the honest order
//! against its own shuffles; the plain rule «step under 0.01 %» with nothing fitted. Owner: «проверь еще с ебаным шагом цены монеты».

use super::gate::Row;
use super::model::{label, shuffled, Design, Item};
use super::read_table;
use super::reading::{band, by_three_days, money, walk, Ev};
use crate::wickentry::retune::natr::Rng;
use crate::wickwalk::num::{f64_from_u64, f64_from_usize};
use anyhow::Result;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

/// A price step under this share of the price, %, is fine.
const FINE_PCT: f64 = 0.01;
const SHUFFLES: usize = 1_000;
/// Seeds 1125, 2125, ... 12125.
const SEEDS: u64 = 12;
/// The drawdown the sums are also read at, $.
const EQUAL_DRAWDOWN: f64 = 50.0;
const STEP: usize = 3;

fn fine(r: &Row) -> bool {
    r.f[STEP].is_some_and(|x| x < FINE_PCT)
}

/// The events of each (month, size bin) and, with `step`, fine or not.
fn strata(set: &[Ev], step: bool) -> Vec<Vec<usize>> {
    let mut map: BTreeMap<(usize, usize, bool), Vec<usize>> = BTreeMap::new();
    for (k, e) in set.iter().enumerate() {
        map.entry((e.row.month(), e.row.bin(), step && fine(e.row)))
            .or_default()
            .push(k);
    }
    map.into_values().collect()
}

fn sum_where(usd: &[f64], mask: &[bool]) -> f64 {
    usd.iter()
        .zip(mask)
        .filter_map(|(u, &t)| t.then_some(*u))
        .sum()
}

/// `(shuffles as high as the real sum, the mean sum of the shuffles)` of one seed.
fn shuffles(design: &Design, usd: &[f64], strata: &[Vec<usize>], seed: u64) -> (usize, f64) {
    let take = |u: &[f64]| {
        let y: Vec<f64> = u.iter().map(|&x| label(x)).collect();
        sum_where(u, &design.take(&y))
    };
    let seen = take(usd);
    let mut rng = Rng(seed);
    let (mut high, mut mean) = (0, 0.0);
    for _ in 0..SHUFFLES {
        let sum = take(&shuffled(usd, strata, &mut rng));
        mean += sum;
        high += usize::from(sum >= seen - 1e-9);
    }
    (high, mean / f64_from_usize(SHUFFLES))
}

/// The share of shuffles as high (the observed one counted), pooled over `seeds`, their mean sum, and the p of the registered seed alone.
fn chance(design: &Design, usd: &[f64], strata: &[Vec<usize>], seeds: u64) -> (f64, f64, f64) {
    let each: Vec<(usize, f64)> = std::thread::scope(|s| {
        let run: Vec<_> = (0..seeds)
            .map(|k| s.spawn(move || shuffles(design, usd, strata, 1125 + 1000 * k)))
            .collect();
        run.into_iter().filter_map(|h| h.join().ok()).collect()
    });
    let high: usize = each.iter().map(|x| x.0).sum();
    let mean = each.iter().map(|x| x.1).sum::<f64>() / f64_from_usize(each.len().max(1));
    let first = each.first().map_or(f64::NAN, |x| {
        f64_from_usize(x.0 + 1) / f64_from_usize(SHUFFLES + 1)
    });
    let draws = f64_from_u64(seeds) * f64_from_usize(SHUFFLES);
    (f64_from_usize(high) / draws, mean, first)
}

/// `n, sum, $ a trade, drawdown in $, the sum at a drawdown of 50 $` of a set in the order of the send.
fn row(set: &[&Ev]) -> String {
    let mut v: Vec<&&Ev> = set.iter().collect();
    v.sort_by_key(|e| e.row.t_send);
    let (mut cum, mut peak, mut dd) = (0.0f64, 0.0f64, 0.0f64);
    for e in &v {
        cum += e.usd;
        peak = peak.max(cum);
        dd = dd.max(peak - cum);
    }
    let at = if dd > 0.0 {
        cum * EQUAL_DRAWDOWN / dd
    } else {
        f64::NAN
    };
    format!(
        "{}\t{cum:.2}\t{:.4}\t{dd:.1}\t{at:.1}",
        v.len(),
        cum / f64_from_usize(v.len().max(1))
    )
}

/// The plain rule by month: the fine step against the other steps, their difference in $ a trade and 2.8 standard errors of it.
fn months(side: &str, set: &[Ev], out: &mut String) {
    for (month, name) in ["2026-10", "2026-11", "2026-12"].iter().enumerate() {
        let stats = |want: bool| {
            let v: Vec<f64> = set
                .iter()
                .filter(|e| e.row.month() == month && fine(e.row) == want)
                .map(|e| e.usd)
                .collect();
            let n = f64_from_usize(v.len().max(1));
            let sum: f64 = v.iter().sum();
            let var = v.iter().map(|x| (x - sum / n) * (x - sum / n)).sum::<f64>()
                / f64_from_usize(v.len().saturating_sub(1).max(1));
            (v.len(), sum, sum / n, var / n)
        };
        let (a, b) = (stats(true), stats(false));
        let _ = writeln!(
            out,
            "{side}\t{name}\t{}\t{:.2}\t{}\t{:.2}\t{:.4}\t{:.4}",
            a.0,
            a.1,
            b.0,
            b.1,
            a.2 - b.2,
            2.8 * (a.3 + b.3).sqrt()
        );
    }
}

pub fn run(features: &Path, walk_path: &Path, cell: u32, out: &Path) -> Result<()> {
    let rows = read_table(features)?;
    let walked = walk(walk_path, cell)?;
    let (usd, _) = money(&rows, &walked)?;
    let mut table =
        String::from("side\tset\tn\tsum_usd\tusd_a_trade\tdrawdown_usd\tsum_at_drawdown_50\n");
    let mut test = String::from(
        "side\tfit\tshuffle_inside\tsum_taken\tmean_of_shuffles\tp_twelve_seeds\tp_seed_1125\n",
    );
    let mut diffs =
        String::from("side\tcut\tn_a\tn_b\tusd_a_trade_a\tusd_a_trade_b\tdiff\tdays_lo\tdays_hi\n");
    let mut by_month = String::from(
        "side\tmonth\tfine_n\tfine_usd\tother_n\tother_usd\tdiff_usd_a_trade\ttwo_point_eight_se\n",
    );
    let (mut both_fine, mut both_model): (Vec<Ev>, Vec<Ev>) = (Vec::new(), Vec::new());
    for (sd, side) in [(-1i8, "rise"), (1, "fall")] {
        let set: Vec<Ev> = rows
            .iter()
            .zip(&usd)
            .filter(|(r, _)| r.sd == sd)
            .map(|(row, &usd)| Ev::plain(row, usd))
            .collect();
        let items: Vec<Item> = set
            .iter()
            .map(|e| Item {
                month: e.row.month(),
                bin: e.row.bin(),
                usd: e.usd,
                f: e.row.f.to_vec(),
            })
            .collect();
        let money: Vec<f64> = set.iter().map(|e| e.usd).collect();
        let labels: Vec<f64> = money.iter().map(|&x| label(x)).collect();
        let folds = Design::new(&items);
        let honest = Design::honest(&items);
        let taken = folds.take(&labels);
        let forward = honest.take(&labels);
        let is = |v: &[bool], k: usize| v.get(k).copied().unwrap_or(false);
        let pick = |want: &dyn Fn(usize, &Ev) -> bool| -> Vec<&Ev> {
            set.iter()
                .enumerate()
                .filter(|(k, e)| want(*k, e))
                .map(|(_, e)| e)
                .collect()
        };
        for (name, s) in [
            ("all", pick(&|_, _| true)),
            ("model_taken", pick(&|k, _| is(&taken, k))),
            ("fine_step", pick(&|_, e| fine(e.row))),
            ("coarse_step", pick(&|_, e| !fine(e.row))),
            ("taken_fine", pick(&|k, e| is(&taken, k) && fine(e.row))),
            ("taken_coarse", pick(&|k, e| is(&taken, k) && !fine(e.row))),
            ("rest_fine", pick(&|k, e| !is(&taken, k) && fine(e.row))),
            ("rest_coarse", pick(&|k, e| !is(&taken, k) && !fine(e.row))),
        ] {
            let _ = writeln!(table, "{side}\t{name}\t{}", row(&s));
        }
        for (fit, design, mask) in [
            ("three_folds", &folds, &taken),
            ("honest_order", &honest, &forward),
        ] {
            for (name, step) in [("month_size", false), ("month_size_step", true)] {
                let (p, mean, first) = chance(design, &money, &strata(&set, step), SEEDS);
                let _ = writeln!(
                    test,
                    "{side}\t{fit}\t{name}\t{:.2}\t{mean:.2}\t{p:.4}\t{first:.4}",
                    sum_where(&money, mask)
                );
            }
        }
        // the band of the difference, taken against rest: over the events the cut names
        let honest_rows: Vec<usize> = (0..set.len())
            .filter(|&k| set.get(k).is_some_and(|e| e.row.month() > 0))
            .collect();
        let fine_rows: Vec<usize> = (0..set.len())
            .filter(|&k| set.get(k).is_some_and(|e| fine(e.row)))
            .collect();
        for (cut, ids, mask) in [
            ("honest_order_taken_rest", honest_rows, &forward),
            ("fine_step_taken_rest", fine_rows, &taken),
        ] {
            let part: Vec<Ev> = ids.iter().filter_map(|&k| set.get(k).copied()).collect();
            let m: Vec<bool> = ids.iter().map(|&k| is(mask, k)).collect();
            let (diff, lo, hi) = band(&part, &m, by_three_days);
            let mean = |want: bool| {
                let v: Vec<f64> = part
                    .iter()
                    .zip(&m)
                    .filter(|(_, &t)| t == want)
                    .map(|(e, _)| e.usd)
                    .collect();
                (
                    v.len(),
                    v.iter().sum::<f64>() / f64_from_usize(v.len().max(1)),
                )
            };
            let (a, b) = (mean(true), mean(false));
            let _ = writeln!(
                diffs,
                "{side}\t{cut}\t{}\t{}\t{:.4}\t{:.4}\t{diff:.4}\t{lo:.4}\t{hi:.4}",
                a.0, b.0, a.1, b.1
            );
        }
        months(side, &set, &mut by_month);
        both_fine.extend(set.iter().filter(|e| fine(e.row)).copied());
        both_model.extend(
            set.iter()
                .enumerate()
                .filter(|(k, _)| is(&taken, *k))
                .map(|(_, e)| *e),
        );
    }
    let _ = writeln!(
        table,
        "both\tfine_step\t{}",
        row(&both_fine.iter().collect::<Vec<_>>())
    );
    let _ = writeln!(
        table,
        "both\tmodel_taken\t{}",
        row(&both_model.iter().collect::<Vec<_>>())
    );
    let all: Vec<Ev> = rows
        .iter()
        .zip(&usd)
        .map(|(row, &usd)| Ev::plain(row, usd))
        .collect();
    months("both", &all, &mut by_month);
    std::fs::create_dir_all(out)?;
    print!("{by_month}");
    std::fs::write(out.join("meta-step-months.tsv"), by_month)?;
    print!("{table}{test}{diffs}");
    std::fs::write(out.join("meta-step.tsv"), table)?;
    std::fs::write(out.join("meta-step-test.tsv"), test)?;
    std::fs::write(out.join("meta-step-diff.tsv"), diffs)?;
    Ok(())
}
