//! The page's «Rows without a word»: every row for both halves, each split by the way of our lot and by the coin's price step, and what
//! is told beside them (fill times, the excursions, the worst, how many stand open, the $ on 500 $).

use super::super::lots::{day_of, lot, one, price, rule1, Fill, FEE};
use super::super::rec::{way, Rec, BIG_AT};
use super::super::stats::{self, quantile};
use super::super::{half, Args, Read};
use super::{band_of, Set, THE_RULE};
use crate::markevent::{DAY_MS, FIRST_DAY, LAST_DAY};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;

/// A step under this share of the order's price is fine.
const FINE: f64 = 0.0001;
const HOUR: i64 = 3_600_000;

type Keep = fn(&Rec) -> bool;

pub const MONTHS: [(&str, Keep); 3] = [
    ("October", |r| day_of(r) < FIRST_DAY + 31),
    ("November", |r| {
        (FIRST_DAY + 31..FIRST_DAY + 61).contains(&day_of(r))
    }),
    ("December", |r| day_of(r) >= FIRST_DAY + 61),
];

/// The price of the way in of the rule's lot, as a price.
fn entry(r: &Rec) -> f64 {
    let pc = price(r, THE_RULE, way(r.moved), false);
    r.r * (1.0 + if pc.is_finite() { pc } else { 0.0 } / 100.0)
}

pub fn fine(r: &Rec) -> bool {
    r.step > 0.0 && r.step / entry(r) < FINE
}

/// Our lot buys: the row fell.
fn buys(r: &Rec) -> bool {
    way(r.moved) < 0.0
}

const GROUPS: [(&str, Keep); 5] = [
    ("all", |_| true),
    ("buy", buys),
    ("sell", |r| !buys(r)),
    ("step under 0.01 %", fine),
    ("the rest", |r| !fine(r)),
];

struct Row {
    name: String,
    /// one vote a coin-day
    vote: bool,
    halves: [Vec<(usize, f64)>; 2],
}

fn voted(recs: &[Rec], v: Vec<(usize, f64)>) -> Vec<(usize, f64)> {
    let mut g: BTreeMap<(u32, i64), (usize, f64, f64)> = BTreeMap::new();
    for (i, x) in v {
        let Some(r) = recs.get(i) else { continue };
        if x.is_finite() {
            let e = g.entry((r.coin, day_of(r))).or_insert((i, 0.0, 0.0));
            e.1 += x;
            e.2 += 1.0;
        }
    }
    g.into_values().map(|e| (e.0, e.1 / e.2)).collect()
}

fn cell(recs: &[Rec], v: Vec<(usize, f64)>, vote: bool) -> String {
    let v = if vote { voted(recs, v) } else { v };
    let count = v.iter().filter(|x| x.1.is_finite()).count();
    if count < 20 {
        let m = stats::mean(v.iter().map(|x| x.1));
        return if count == 0 {
            "- (0)".to_string()
        } else {
            format!("{m:+.3} ({count})")
        };
    }
    format!("{} ({count})", band_of(recs, v.into_iter()).text())
}

fn put(out: &mut String, recs: &[Rec], row: &Row) {
    for (which, name) in ["open", "closed"].iter().enumerate() {
        let Some(v) = row.halves.get(which) else {
            continue;
        };
        let mut l = format!("| {} | {name}", row.name);
        for (_, keep) in GROUPS {
            let part: Vec<(usize, f64)> = v
                .iter()
                .copied()
                .filter(|x| recs.get(x.0).is_some_and(keep))
                .collect();
            let _ = write!(l, " | {}", cell(recs, part, row.vote));
        }
        let _ = writeln!(out, "{l} |");
    }
}

/// (fill, side, exit) of the live lots, by coin.
pub(in crate::markevent::fade) type Live = HashMap<String, Vec<(i64, f64, i64)>>;

/// The live lots of the four grids by coin: (fill, side, exit).
pub(in crate::markevent::fade) fn live(dir: &std::path::Path) -> Result<Live> {
    let mut out = Live::new();
    for grid in [0, 250, 500, 750] {
        let path = dir.join(format!("p{grid}")).join("rr-lots.tsv");
        let text = std::fs::read_to_string(&path).with_context(|| path.display().to_string())?;
        let mut lines = text.lines();
        let head: Vec<&str> = lines.next().context("empty")?.split('\t').collect();
        let col = |n: &str| {
            head.iter()
                .position(|h| *h == n)
                .with_context(|| n.to_string())
        };
        let (c, s, t) = (col("coin")?, col("sd")?, col("t_in_ms")?);
        let gone = col("t_out_ms")?;
        for line in lines {
            let cell: Vec<&str> = line.split('\t').collect();
            let get = |i: usize| {
                cell.get(i)
                    .copied()
                    .context("a short line of the live lots")
            };
            out.entry(get(c)?.to_string()).or_default().push((
                get(t)?.parse()?,
                get(s)?.parse()?,
                get(gone)?.parse()?,
            ));
        }
    }
    Ok(out)
}

/// What was known of the coin's blows at the stamp (the critic's `sel.rs`).
fn blow_class(data: &Read, r: &Rec) -> usize {
    let none = Vec::new();
    let b = data.blows.get(data.name(r.coin)).unwrap_or(&none);
    let s = r.s;
    if b.iter().any(|b| b.te + 60_000 < s && b.t0 > s - HOUR) {
        0
    } else if b.iter().any(|b| b.t0 - 8_000 <= s && s <= b.te + 60_000) {
        1
    } else if b.iter().any(|b| b.t0 - 8_000 > s && b.t0 < s + HOUR) {
        2
    } else {
        3
    }
}

/// The rule's lots of both halves with the value `f` gives each (record, lot, zero).
fn of_sets(
    recs: &[Rec],
    sets: &[Set; 2],
    fill: Fill,
    f: fn(f64, f64) -> f64,
) -> [Vec<(usize, f64)>; 2] {
    let pick = |s: &Set| {
        s.values(recs, fill)
            .into_iter()
            .map(|x| (x.0, f(x.1, x.2)))
            .collect::<Vec<_>>()
    };
    [pick(&sets[0]), pick(&sets[1])]
}

fn filtered(
    recs: &[Rec],
    base: &[Vec<(usize, f64)>; 2],
    keep: impl Fn(&Rec) -> bool,
) -> [Vec<(usize, f64)>; 2] {
    let pick = |v: &Vec<(usize, f64)>| {
        v.iter()
            .copied()
            .filter(|x| recs.get(x.0).is_some_and(&keep))
            .collect::<Vec<_>>()
    };
    [pick(&base[0]), pick(&base[1])]
}

fn after_fee(x: f64, _: f64) -> f64 {
    x - FEE
}

pub fn rows(out: &mut String, a: &Args, data: &Read, sets: &[Set; 2]) -> Result<()> {
    let recs = &data.recs;
    let rule = of_sets(recs, sets, THE_RULE, after_fee);
    let mut rows: Vec<Row> = Vec::new();
    let mut add = |name: &str, halves: [Vec<(usize, f64)>; 2]| {
        rows.push(Row {
            name: name.to_string(),
            vote: false,
            halves,
        });
    };
    add(
        "the rule: 500 $, in + 250, out + 10 s, after 0.07",
        rule.clone(),
    );
    add(
        "the same by the first print of our side",
        of_sets(recs, sets, Fill::First(250, 10_000), after_fee),
    );
    add(
        "500 $ at + 254 / + 10 004 (the critic's run)",
        of_sets(recs, sets, Fill::Big(254, 10_004), after_fee),
    );
    add(
        "the zero: its quiet seconds, after 0.07",
        of_sets(recs, sets, THE_RULE, |_, z| z - FEE),
    );
    add(
        "the lot less the zero",
        of_sets(recs, sets, THE_RULE, |x, z| x - z),
    );
    for (name, keep) in MONTHS {
        add(name, filtered(recs, &rule, keep));
    }
    for b in 1..=27 {
        add(
            &format!("block {b}"),
            filtered(recs, &rule, move |r| super::super::lots::block_of(r) == b),
        );
    }
    for ms in [300, 350, 400, 500, 750] {
        add(
            &format!("in at + {ms} ms"),
            of_sets(recs, sets, Fill::Big(ms, 10_000), after_fee),
        );
    }
    for ms in [1_000, 2_000, 5_000, 30_000, 60_000] {
        let halves = [0, 1].map(|which| {
            one(recs, which, rule1, ms)
                .into_iter()
                .filter_map(|i| {
                    let r = recs.get(i)?;
                    Some((i, lot(r, Fill::Big(250, ms), way(r.moved)) - FEE))
                })
                .collect()
        });
        add(&format!("out at + {} s", ms / 1_000), halves);
    }
    let push = |r: &Rec| way(r.moved) * r.push;
    add("push 0.3 - 0.5 %", filtered(recs, &rule, |r| push(r) < 0.5));
    add(
        "push 0.5 - 1 %",
        filtered(recs, &rule, |r| (0.5..1.0).contains(&push(r))),
    );
    add(
        "push 1 % and more",
        filtered(recs, &rule, |r| push(r) >= 1.0),
    );
    add(
        "row 1 - 2 %",
        filtered(recs, &rule, |r| r.moved.abs() < 2.0 && !r.cap),
    );
    add(
        "row 2 % and more, not at the cap",
        filtered(recs, &rule, |r| r.moved.abs() >= 2.0 && !r.cap),
    );
    add("row at the cap of 3 %", filtered(recs, &rule, |r| r.cap));
    add("1 000 $", of_sets(recs, sets, Fill::Size(0), after_fee));
    add("2 000 $", of_sets(recs, sets, Fill::Size(1), after_fee));
    let had: HashSet<u32> = sets[0]
        .rows
        .iter()
        .filter_map(|&i| recs.get(i).map(|r| r.coin))
        .collect();
    let mut fresh = filtered(recs, &rule, |r| !had.contains(&r.coin));
    fresh[0].clear();
    add("coins the open half did not have", fresh);
    let lots = live(&a.lots)?;
    // when the live lot came: by our way in (known then), or only after it (hindsight)
    let came = |r: &Rec, from: i64, to: i64| {
        lots.get(data.name(r.coin)).is_some_and(|v| {
            v.iter()
                .any(|l| (l.1 + way(r.moved)).abs() < 0.5 && (from..=to).contains(&(l.0 - r.s)))
        })
    };
    let there = |r: &Rec| came(r, -10_000, 250);
    let later = |r: &Rec| !there(r) && came(r, 251, 10_000);
    add(
        "a live lot of the same side there by our way in",
        filtered(recs, &rule, there),
    );
    add(
        "a live lot only after our way in (hindsight)",
        filtered(recs, &rule, later),
    );
    add(
        "no live lot beside (hindsight: none within 10 s after either)",
        filtered(recs, &rule, |r| !there(r) && !later(r)),
    );
    for (k, name) in [
        "a blow of 2.5 % over within the hour before",
        "inside a blow, none before",
        "none before, one within the hour after (hindsight)",
        "no blow within an hour either side",
    ]
    .iter()
    .enumerate()
    {
        add(name, filtered(recs, &rule, |r| blow_class(data, r) == k));
    }
    rows.push(Row {
        name: "one vote a coin-day".to_string(),
        vote: true,
        halves: rule,
    });
    let _ = writeln!(out, "\n## Rows without a word (lot against the wave, after 0.07 unless said; mean % a lot [95 %] (lots))\n| row | half | {} |\n|---|---|---|---|---|---|---|", GROUPS.map(|g| g.0).join(" | "));
    for row in &rows {
        put(out, recs, row);
    }
    Ok(())
}

fn days_of(which: usize) -> Vec<i64> {
    (FIRST_DAY..=LAST_DAY)
        .filter(|&d| half(d) == which)
        .collect()
}

/// MAE and MFE inside the 10 s from our way in, % of it.
fn excursions(r: &Rec) -> (f64, f64) {
    let pin = 1.0 + price(r, THE_RULE, way(r.moved), false) / 100.0;
    let (lo, hi) = (1.0 + r.lo / 100.0, 1.0 + r.hi / 100.0);
    let (against, favor) = if buys(r) {
        (pin - lo, hi - pin)
    } else {
        (hi - pin, pin - lo)
    };
    (against.max(0.0) / pin * 100.0, favor.max(0.0) / pin * 100.0)
}

/// $ by the order of the lots: the total, the furthest fall, the Sharpe of the days.
fn money(taken: &[(i64, f64)], days: &[i64]) -> (f64, f64, f64) {
    let mut sum = 0.0;
    let (mut peak, mut fall) = (0.0f64, 0.0f64);
    let mut daily: BTreeMap<i64, f64> = days.iter().map(|&d| (d, 0.0)).collect();
    for &(s, x) in taken {
        sum += x;
        peak = peak.max(sum);
        fall = fall.max(peak - sum);
        *daily.entry(s.div_euclid(DAY_MS)).or_default() += x;
    }
    let count = super::super::super::n(daily.len());
    let m = daily.values().sum::<f64>() / count;
    let sd = (daily.values().map(|x| (x - m).powi(2)).sum::<f64>() / count).sqrt();
    (sum, fall, m / sd * 365.0f64.sqrt())
}

fn tenths(mut v: Vec<f64>) -> String {
    v.retain(|x| x.is_finite());
    v.sort_by(f64::total_cmp);
    format!(
        "{:.2} / {:.2} / {:.2}, worst {:.2}",
        quantile(&v, 0.1),
        quantile(&v, 0.5),
        quantile(&v, 0.9),
        v.last().copied().unwrap_or(f64::NAN)
    )
}

pub fn beside(out: &mut String, data: &Read, sets: &[Set; 2]) {
    let recs = &data.recs;
    let _ = writeln!(
        out,
        "\n## Beside (the rule's lots; 500 $ a lot; a model: our own size moves no price)"
    );
    for (which, hname) in ["open", "closed"].iter().enumerate() {
        let days = days_of(which);
        let Some(set) = sets.get(which) else { continue };
        for (group, keep) in GROUPS {
            // (stamp, record, after-fee %)
            let mut v: Vec<(i64, usize, f64)> = set
                .values(recs, THE_RULE)
                .into_iter()
                .filter_map(|(i, x, _)| {
                    let r = recs.get(i)?;
                    (keep(r) && x.is_finite()).then_some((r.s, i, x - FEE))
                })
                .collect();
            v.sort_by_key(|x| x.0);
            if v.is_empty() {
                continue;
            }
            let ms = |k: usize| {
                let mut t: Vec<f64> = v
                    .iter()
                    .filter_map(|x| recs.get(x.1))
                    .filter_map(|r| {
                        let buy = if k == 0 { buys(r) } else { !buys(r) };
                        r.ms.get(k)
                            .and_then(|m| m.get(super::super::day::side(buy)))
                            .copied()
                    })
                    .filter(|x| x.is_finite())
                    .collect();
                t.sort_by(f64::total_cmp);
                quantile(&t, 0.5)
            };
            let ex: Vec<(f64, f64)> = v
                .iter()
                .filter_map(|x| recs.get(x.1).map(excursions))
                .collect();
            let worst = v.iter().map(|x| x.2).fold(f64::INFINITY, f64::min);
            let mut by_day: BTreeMap<i64, f64> = BTreeMap::new();
            for x in &v {
                *by_day.entry(x.0.div_euclid(DAY_MS)).or_default() += x.2;
            }
            let (bad_day, bad_sum) = by_day
                .iter()
                .min_by(|a, b| a.1.total_cmp(b.1))
                .map_or((0, f64::NAN), |x| (*x.0, *x.1));
            // open lots: [+ 250 ms, + 10 s)
            let (mut most, mut most_coins, mut with) = (0usize, 0usize, 0usize);
            let mut open: Vec<(i64, u32)> = Vec::new();
            for x in &v {
                let Some(r) = recs.get(x.1) else { continue };
                open.retain(|o| o.0 > x.0 + 250);
                open.push((x.0 + 10_000, r.coin));
                with += usize::from(open.len() > 1);
                most = most.max(open.len());
                most_coins = most_coins.max(open.iter().map(|o| o.1).collect::<HashSet<_>>().len());
            }
            let mut free = i64::MIN;
            let single: Vec<(i64, f64)> = v
                .iter()
                .filter(|x| {
                    let take = x.0 >= free;
                    if take {
                        free = x.0 + 10_000;
                    }
                    take
                })
                .map(|x| (x.0, x.2 * 5.0))
                .collect();
            let every: Vec<(i64, f64)> = v.iter().map(|x| (x.0, x.2 * 5.0)).collect();
            let own = v
                .iter()
                .filter_map(|x| recs.get(x.1))
                .filter(|r| r.own_step)
                .count();
            let one_at = money(&single, &days);
            let all = money(&every, &days);
            let _ = writeln!(
                out,
                "- {hname}, {group}: {} lots ({:.1} a day of {}); 500 $ there in {:.0} ms in, {:.0} ms out (median)\n  MAE % 10 / 50 / 90 of 100: {}; MFE: {}\n  worst lot {worst:+.2} %; worst day {} {bad_sum:+.1} % summed over lots\n  open at once: at most {most} lots in {most_coins} coins; {} of 100 lots open beside another\n  $ on 500 $: one at a time {} lots {:+.0} $, fall {:.0} $, Sharpe {:.1}; every lot {:+.0} $, fall {:.0} $, Sharpe {:.1}\n  price step of the day itself (no day before): {own} lots",
                v.len(),
                super::super::super::n(v.len()) / super::super::super::n(days.len()),
                days.len(),
                ms(0),
                ms(1),
                tenths(ex.iter().map(|x| x.0).collect()),
                tenths(ex.iter().map(|x| x.1).collect()),
                crate::markevent::date(bad_day),
                100 * with / v.len(),
                single.len(),
                one_at.0,
                one_at.1,
                one_at.2,
                all.0,
                all.1,
                all.2,
            );
        }
    }
    let _ = writeln!(out, "sizes kept at {BIG_AT:?}");
}
