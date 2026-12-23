//! `new-highs spot`, the tables of the steps of H-535. Every phase of the four grids is one sample; "a grid" = the count over 4.

use super::bound::num;
use super::event::DAY_MS;
use super::spot::{Seen, Trade, GATE_MS, PATH_FROM_MS, PATH_STEPS, PATH_STEP_MS};
use super::spot_stats::{
    corr, corr_band, drawdown, mean, median, ranks, residuals, sum_band, wider, Band,
};
use crate::wickwalk::num::f64_from_usize;
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// 8 and 9 December 2026, days since 1970: the days of our own recording.
const GATE_DAYS: [i64; 2] = [20_795, 20_796];
const SIDES: [(i8, &str); 3] = [(0, "both"), (1, "long"), (-1, "short")];
const GRIDS: f64 = 4.0;

/// A part of a sample: its name and which blows it takes.
type Part = (&'static str, Box<dyn Fn(&Seen) -> bool>);

fn side<'a>(list: &[&'a Seen], sd: i8) -> Vec<&'a Seen> {
    list.iter()
        .copied()
        .filter(|s| sd == 0 || s.sd == sd)
        .collect()
}

fn refs(list: &[Seen]) -> Vec<&Seen> {
    list.iter().collect()
}

fn share(k: usize, n: usize) -> String {
    num((n > 0).then(|| f64_from_usize(k) / f64_from_usize(n)))
}

fn med(v: impl Iterator<Item = Option<f64>>) -> String {
    num(median(v.flatten().collect()))
}

/// Step 1: coverage by month, the first row after the extreme, and the gate of the old recording.
pub fn data(list: &[Seen]) -> String {
    let mut s =
        String::from("month\torders\tindex_at_send\tshare\tfirst_row_rows\tfirst_row_part_med\n");
    let mut months: BTreeMap<String, Vec<&Seen>> = BTreeMap::new();
    for x in list {
        let name = chrono::DateTime::from_timestamp_millis(x.t_blow)
            .map_or_else(String::new, |t| t.format("%Y-%m").to_string());
        months.entry(name).or_default().push(x);
    }
    months.insert("all".to_string(), refs(list));
    for (month, set) in months {
        let with = set.iter().filter(|x| x.gap.is_some()).count();
        let _ = writeln!(
            s,
            "{month}\t{}\t{with}\t{}\t{}\t{}",
            set.len(),
            share(with, set.len()),
            set.iter().filter(|x| x.first_row.is_some()).count(),
            med(set.iter().map(|x| x.first_row))
        );
    }
    s.push_str("\ngate_8_9_dec\tblows");
    for h in GATE_MS {
        let _ = write!(s, "\tindex_part_after_{}s", h / 1_000);
    }
    s.push('\n');
    for (name, floor) in [("all", 0.0), ("8_and_more", 8.0)] {
        let set: Vec<&Seen> = list
            .iter()
            .filter(|x| {
                x.phase == 0 && x.size >= floor && GATE_DAYS.contains(&x.t_blow.div_euclid(DAY_MS))
            })
            .collect();
        let _ = write!(s, "{name}\t{}", set.len());
        for k in 0..GATE_MS.len() {
            let _ = write!(
                s,
                "\t{}",
                med(set.iter().map(|x| x.idx_part.get(k).copied().flatten()))
            );
        }
        s.push('\n');
    }
    s
}

/// Step 2: who comes to whom.
pub fn gap(list: &[Seen]) -> String {
    let mut s = String::from("side\tsize\torder\torders\tgap_med_pct\tgap_at_or_under_0");
    for h in super::spot::AFTER_MS {
        let h = h / 1_000;
        let _ = write!(s, "\tfut_{h}s\tidx_{h}s\tfut_half_{h}s\tidx_half_{h}s");
    }
    s.push('\n');
    for (sd, label) in SIDES {
        for (size, lo, hi) in [
            ("all", 0.0, f64::MAX),
            ("5_to_8", 0.0, 8.0),
            ("8_and_more", 8.0, f64::MAX),
        ] {
            for (order, want) in [
                ("all", None),
                ("filled", Some(true)),
                ("not_filled", Some(false)),
            ] {
                let set: Vec<&Seen> = side(&refs(list), sd)
                    .into_iter()
                    .filter(|x| x.size >= lo && x.size < hi)
                    .filter(|x| want.is_none_or(|w| x.filled == w))
                    .collect();
                let with: Vec<f64> = set.iter().filter_map(|x| x.gap).collect();
                let none = with.iter().filter(|&&g| g <= 0.0).count();
                let _ = write!(
                    s,
                    "{label}\t{size}\t{order}\t{}\t{}\t{}",
                    set.len(),
                    num(median(with.clone())),
                    share(none, with.len())
                );
                for k in 0..super::spot::AFTER_MS.len() {
                    let fut: Vec<f64> = set.iter().filter_map(|x| x.closed.get(k)?.0).collect();
                    let idx: Vec<f64> = set.iter().filter_map(|x| x.closed.get(k)?.1).collect();
                    let half = |v: &[f64]| share(v.iter().filter(|&&c| c >= 0.5).count(), v.len());
                    let (a, b) = (half(&fut), half(&idx));
                    let _ = write!(s, "\t{}\t{}\t{a}\t{b}", num(median(fut)), num(median(idx)));
                }
                s.push('\n');
            }
        }
    }
    s
}

/// The median path of both, as parts of the blow's way, from the blow's first print.
pub fn path(list: &[Seen]) -> String {
    let mut s = String::from("side\torder\tms\tblows\tfutures\tindex\n");
    for (sd, label) in SIDES {
        for (order, want) in [
            ("all", None),
            ("filled", Some(true)),
            ("not_filled", Some(false)),
        ] {
            let set: Vec<&Seen> = side(&refs(list), sd)
                .into_iter()
                .filter(|x| want.is_none_or(|w| x.filled == w))
                .collect();
            for k in 0..PATH_STEPS {
                let ms = PATH_FROM_MS + PATH_STEP_MS * i64::try_from(k).unwrap_or(0);
                let _ = writeln!(
                    s,
                    "{label}\t{order}\t{ms}\t{}\t{}\t{}",
                    set.len(),
                    med(set.iter().map(|x| x.path.get(k).and_then(|p| p.0))),
                    med(set.iter().map(|x| x.path.get(k).and_then(|p| p.1)))
                );
            }
        }
    }
    s
}

/// The marks of step 3, by name.
const MARKS: [&str; 6] = [
    "first10_ex",
    "first10_raw",
    "first60_ex",
    "first60_raw",
    "came_ex",
    "came_raw",
];

fn mark(s: &Seen, t: &Trade, name: &str) -> Option<f64> {
    let first = |k: usize| s.first.get(k).copied().unwrap_or((None, None));
    match name {
        "first10_ex" => first(0).1,
        "first10_raw" => first(0).0,
        "first60_ex" => first(1).1,
        "first60_raw" => first(1).0,
        "came_ex" => t.came.1,
        "came_raw" => t.came.0,
        _ => None,
    }
}

const SAMPLES: [&str; 2] = ["every_contract", "fine_step"];

fn lots_of<'a>(list: &'a [Seen], sample: &str) -> Vec<(&'a Seen, Trade)> {
    list.iter()
        .filter_map(|s| {
            let t = if sample == SAMPLES.first().copied().unwrap_or("") {
                s.main
            } else {
                s.fine
            };
            Some((s, t?))
        })
        .collect()
}

/// The share of a mark's variance that lies between coins.
fn between_coins(rows: &[(&str, f64)]) -> Option<f64> {
    let all = mean(&rows.iter().map(|r| r.1).collect::<Vec<_>>())?;
    let mut by: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
    for &(sym, x) in rows {
        by.entry(sym).or_default().push(x);
    }
    let total: f64 = rows.iter().map(|r| (r.1 - all).powi(2)).sum();
    let between: f64 = by
        .values()
        .filter_map(|v| Some(f64_from_usize(v.len()) * (mean(v)? - all).powi(2)))
        .sum();
    (total > 0.0).then(|| between / total)
}

/// Step 3 before any R: coverage and what each mark goes with.
pub fn blind(list: &[Seen]) -> String {
    let mut s = String::from(
        "sample\tmark\tlots\twith_mark\ta_grid\tshare\trank_corr_size\trank_corr_to_fill\tvariance_between_coins\n",
    );
    for sample in SAMPLES {
        let lots = lots_of(list, sample);
        for name in MARKS {
            let set: Vec<(&Seen, Trade, f64)> = lots
                .iter()
                .filter_map(|&(x, t)| Some((x, t, mark(x, &t, name)?)))
                .collect();
            let v: Vec<f64> = set.iter().map(|x| x.2).collect();
            let with = |f: &dyn Fn(&(&Seen, Trade, f64)) -> f64| {
                let other: Vec<f64> = set.iter().map(f).collect();
                corr(&ranks(&v), &ranks(&other))
            };
            let coins: Vec<(&str, f64)> = set.iter().map(|x| (x.0.sym.as_str(), x.2)).collect();
            let _ = writeln!(
                s,
                "{sample}\t{name}\t{}\t{}\t{:.1}\t{}\t{}\t{}\t{}",
                lots.len(),
                set.len(),
                f64_from_usize(set.len()) / GRIDS,
                share(set.len(), lots.len()),
                num(with(&|x| x.0.size)),
                num(with(&|x| x.1.to_fill)),
                num(between_coins(&coins))
            );
        }
    }
    s
}

/// The rank correlation of a mark with R, the controls taken out, the wider band of the two draws.
fn test(set: &[(&Seen, Trade, f64)], with_fill: bool) -> Band {
    let set: Vec<&(&Seen, Trade, f64)> = set.iter().filter(|x| x.0.minute.is_some()).collect();
    let x: Vec<f64> = set.iter().map(|x| x.2).collect();
    let y: Vec<f64> = set.iter().map(|x| x.1.r).collect();
    let mut controls = vec![
        set.iter().map(|x| x.0.size).collect::<Vec<_>>(),
        set.iter().filter_map(|x| x.0.minute).collect(),
    ];
    if with_fill {
        controls.push(set.iter().map(|x| x.1.to_fill).collect());
    }
    let (x, y) = residuals(&x, &y, &controls);
    let days: Vec<i64> = set
        .iter()
        .map(|x| x.0.t_blow.div_euclid(3 * DAY_MS))
        .collect();
    let coin_days: Vec<(&str, i64)> = set
        .iter()
        .map(|x| (x.0.sym.as_str(), x.0.t_blow.div_euclid(DAY_MS)))
        .collect();
    wider(corr_band(&x, &y, &days), corr_band(&x, &y, &coin_days))
}

/// Holm over two: the smaller p twice, the larger not under it.
fn holm(a: Option<f64>, b: Option<f64>) -> (Option<f64>, Option<f64>) {
    let (Some(x), Some(y)) = (a, b) else {
        return (a.map(|p| (2.0 * p).min(1.0)), b.map(|p| (2.0 * p).min(1.0)));
    };
    let first = (2.0 * x.min(y)).min(1.0);
    let second = x.max(y).max(first);
    if x <= y {
        (Some(first), Some(second))
    } else {
        (Some(second), Some(first))
    }
}

pub fn tests(list: &[Seen]) -> String {
    let mut s = String::from(
        "sample\tmark\tpart\tlots\ta_grid\trank_corr\tlo\thi\tp\tp_holm\tr_low_third\tr_mid_third\tr_high_third\n",
    );
    let half = {
        let mut days: Vec<i64> = list.iter().map(|x| x.t_blow.div_euclid(DAY_MS)).collect();
        days.sort_unstable();
        days.get(days.len() / 2).copied().unwrap_or(0)
    };
    for sample in SAMPLES {
        let lots = lots_of(list, sample);
        let of = |name: &str| -> Vec<(&Seen, Trade, f64)> {
            lots.iter()
                .filter_map(|&(x, t)| Some((x, t, mark(x, &t, name)?)))
                .collect()
        };
        let registered = holm(
            test(&of("first10_ex"), false).p,
            test(&of("came_ex"), true).p,
        );
        for name in MARKS {
            let set = of(name);
            let fill = name.starts_with("came");
            let mut sorted: Vec<(f64, f64)> = set.iter().map(|x| (x.2, x.1.r)).collect();
            sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
            let third = sorted.len() / 3;
            let r_of = |from: usize, n: usize| {
                num(mean(
                    &sorted
                        .iter()
                        .skip(from)
                        .take(n)
                        .map(|x| x.1)
                        .collect::<Vec<_>>(),
                ))
            };
            let thirds = [
                r_of(0, third),
                r_of(third, sorted.len() - 2 * third),
                r_of(sorted.len() - third, third),
            ]
            .join("\t");
            let parts: [Part; 5] = [
                ("all", Box::new(|_: &Seen| true)),
                ("long", Box::new(|x: &Seen| x.sd > 0)),
                ("short", Box::new(|x: &Seen| x.sd < 0)),
                (
                    "first_half",
                    Box::new(move |x: &Seen| x.t_blow.div_euclid(DAY_MS) < half),
                ),
                (
                    "second_half",
                    Box::new(move |x: &Seen| x.t_blow.div_euclid(DAY_MS) >= half),
                ),
            ];
            for (part, keep) in parts {
                let some: Vec<(&Seen, Trade, f64)> =
                    set.iter().copied().filter(|x| keep(x.0)).collect();
                let b = test(&some, fill);
                let adjusted = match (part, name) {
                    ("all", "first10_ex") => registered.0,
                    ("all", "came_ex") => registered.1,
                    _ => None,
                };
                let _ = writeln!(
                    s,
                    "{sample}\t{name}\t{part}\t{}\t{:.1}\t{}\t{}\t{}\t{}\t{}\t{}",
                    some.len(),
                    f64_from_usize(some.len()) / GRIDS,
                    num(b.at),
                    num(b.lo),
                    num(b.hi),
                    num(b.p),
                    num(adjusted),
                    if part == "all" {
                        thirds.as_str()
                    } else {
                        "\t\t"
                    }
                );
            }
        }
    }
    s
}

/// The rows with no word: R by the premium before the blow, the distance to the wall, the venues in the index.
pub fn rows(list: &[Seen]) -> String {
    let mut s = String::from("sample\trow\tbin\tlots\ta_grid\tr_a_lot\twon_share\n");
    for sample in SAMPLES {
        let lots = lots_of(list, sample);
        let mut premium: Vec<f64> = lots.iter().filter_map(|x| x.0.premium).collect();
        premium.sort_by(f64::total_cmp);
        let cut = |k: usize| premium.get(premium.len() * k / 3).copied().unwrap_or(0.0);
        let (low, high) = (cut(1), cut(2));
        let mut bins: BTreeMap<(&str, String), Vec<f64>> = BTreeMap::new();
        for (x, t) in &lots {
            if let Some(p) = x.premium {
                let name = if p < low {
                    format!("1_under_{low:.3}")
                } else if p < high {
                    format!("2_to_{high:.3}")
                } else {
                    format!("3_over_{high:.3}")
                };
                bins.entry(("premium_pct", name)).or_default().push(t.r);
            }
            if let Some(w) = x.wall {
                let name = match w {
                    w if w < 0.5 => "1_under_0.5",
                    w if w < 2.0 => "2_0.5_to_2",
                    w if w < 5.0 => "3_2_to_5",
                    _ => "4_over_5",
                };
                bins.entry(("before_the_wall_pct", name.to_string()))
                    .or_default()
                    .push(t.r);
            }
            let venues = x
                .venues
                .map_or_else(|| "unknown".to_string(), |v| v.min(3).to_string());
            bins.entry(("venues_in_index", venues))
                .or_default()
                .push(t.r);
            let alpha = match x.alpha {
                None => "unknown",
                Some(a) if a <= 0.0 => "0",
                Some(a) if a < 0.3 => "under_0.3",
                Some(_) => "0.3_and_more",
            };
            bins.entry(("alpha_weight", alpha.to_string()))
                .or_default()
                .push(t.r);
        }
        for ((row, bin), r) in bins {
            let _ = writeln!(
                s,
                "{sample}\t{row}\t{bin}\t{}\t{:.1}\t{}\t{}",
                r.len(),
                f64_from_usize(r.len()) / GRIDS,
                num(mean(&r)),
                share(r.iter().filter(|&&v| v > 0.0).count(), r.len())
            );
        }
    }
    s
}

/// Step 4: leaving by the index, taking the waiting order back, and the target at the index, against the live exit; R and $ a grid.
pub fn open(list: &[Seen]) -> String {
    let mut s = String::from(
        "sample\trule\tlots\tchanged\tin_minus\tin_plus\tdr_minus\tdr_plus\tdr_sum\tdr_lo\tdr_hi\tusd_diff\tdd_usd_live\tdd_usd_rule\n",
    );
    for sample in SAMPLES {
        let lots = lots_of(list, sample);
        let ceiling: Vec<f64> = lots.iter().filter(|x| x.1.open_2s).map(|x| x.1.r).collect();
        for (rule, k) in [
            ("left_0.5", 0),
            ("left_0.75", 1),
            ("left_1.0", 2),
            ("target", 3),
            ("taken_back", 4),
        ] {
            // (the lot's R under the rule, its $ under the rule); `None` = as the live exit left it
            let new = |t: &Trade| -> Option<(f64, f64)> {
                if k == 4 {
                    return t.taken_back.then_some((0.0, 0.0));
                }
                let net = if k == 3 {
                    t.target
                } else {
                    t.left.get(k).copied().flatten()
                }?;
                Some((net / t.risk, net * t.usd))
            };
            let (mut minus, mut plus, mut d_minus, mut d_plus) = (0, 0, 0.0, 0.0);
            let (mut usd, mut dr, mut blocks) = (0.0, Vec::new(), Vec::new());
            let mut live: Vec<Vec<(i64, f64)>> = vec![Vec::new(); 4];
            let mut ruled: Vec<Vec<(i64, f64)>> = vec![Vec::new(); 4];
            for (x, t) in &lots {
                let grid = usize::try_from(x.phase / 250).unwrap_or(0);
                let was = t.net * t.usd;
                let got = new(t);
                let (r, money) = got.unwrap_or((t.r, was));
                if got.is_some() {
                    if t.r < 0.0 {
                        minus += 1;
                        d_minus += r - t.r;
                    } else {
                        plus += 1;
                        d_plus += r - t.r;
                    }
                }
                usd += money - was;
                dr.push((r - t.r) / GRIDS);
                blocks.push(x.t_blow.div_euclid(3 * DAY_MS));
                if let Some(g) = live.get_mut(grid) {
                    g.push((t.t_out, was));
                }
                if let Some(g) = ruled.get_mut(grid) {
                    g.push((t.t_out, money));
                }
            }
            let dd = |g: &mut Vec<Vec<(i64, f64)>>| {
                g.iter_mut().map(|v| drawdown(v)).sum::<f64>() / GRIDS
            };
            let (lo, hi) = sum_band(&dr, &blocks);
            let _ = writeln!(
                s,
                "{sample}\t{rule}\t{}\t{}\t{minus}\t{plus}\t{:.2}\t{:.2}\t{:.2}\t{}\t{}\t{:.2}\t{:.2}\t{:.2}",
                lots.len(),
                minus + plus,
                d_minus / GRIDS,
                d_plus / GRIDS,
                dr.iter().sum::<f64>(),
                num(lo),
                num(hi),
                usd / GRIDS,
                dd(&mut live),
                dd(&mut ruled)
            );
        }
        let _ = writeln!(
            s,
            "{sample}\topen_2s_after_the_blow\t{}\t{:.1}\t\t\t\t\t{:.2}\t\t\t\t\t",
            lots.len(),
            f64_from_usize(ceiling.len()) / GRIDS,
            ceiling.iter().sum::<f64>() / GRIDS
        );
    }
    s
}
