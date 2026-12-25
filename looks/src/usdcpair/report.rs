//! The tables of the count and the answer of the gate fixed in `kb/task/TK-1125/usdc-pair.md`, read by code.

use super::engine::{f, median, Gap, DS};
use super::rows::{day_of, month_of};
use super::{Coin, Contract};
use alpha::breakout::xgrid::xcols::date_of_day;
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// A gap with its coin.
type G<'a> = (&'a Contract, &'a Gap);

fn n(x: usize) -> f64 {
    f(i64::try_from(x).unwrap_or(i64::MAX))
}

fn pct(part: usize, all: usize) -> String {
    if all == 0 {
        "-".into()
    } else {
        format!("{:.1}", 100.0 * n(part) / n(all))
    }
}

/// The value at `q` percent of a sorted slice.
fn at(v: &[f64], q: usize) -> Option<f64> {
    v.get(v.len().checked_sub(1)? * q / 100).copied()
}

fn sorted(mut v: Vec<f64>) -> Vec<f64> {
    v.sort_by(f64::total_cmp);
    v
}

fn pick<'a>(coins: &'a [Coin], carried: bool, keep: impl Fn(G) -> bool) -> Vec<G<'a>> {
    coins
        .iter()
        .flat_map(|c| {
            let list = if carried { &c.carried } else { &c.gaps };
            list.iter().map(move |g| (&c.c, g))
        })
        .filter(|&g| keep(g))
        .collect()
}

fn money(g: &Gap) -> bool {
    g.usd >= 500.0
}

/// The gaps the gate reads: 0.5 %, not BTC / ETH, stood in both columns, 500 $ and more.
fn gate_set(coins: &[Coin], carried: bool) -> Vec<G<'_>> {
    pick(coins, carried, |(c, g)| {
        g.d == 1 && !c.major() && g.stood() && money(g)
    })
}

fn counts<K: Ord>(rows: &[G], key: impl Fn(G) -> K) -> BTreeMap<K, usize> {
    let mut m = BTreeMap::new();
    for &g in rows {
        *m.entry(key(g)).or_insert(0) += 1;
    }
    m
}

fn top<K: Ord + Clone>(m: &BTreeMap<K, usize>) -> Option<(K, usize)> {
    m.iter().max_by_key(|x| x.1).map(|(k, v)| (k.clone(), *v))
}

/// (count, coins, the top coin, its count, met)
fn gate_line(rows: &[G]) -> (String, bool) {
    let by = counts(rows, |(c, _)| c.usdc.clone());
    let (name, most) = top(&by).unwrap_or(("-".into(), 0));
    let met = rows.len() >= 200 && by.len() >= 10 && 4 * most <= rows.len();
    let line = format!(
        "{} | {} | {name} {most} ({} %) | {}",
        rows.len(),
        by.len(),
        pct(most, rows.len()),
        if met { "met" } else { "not met" }
    );
    (line, met)
}

fn hour(t: i64) -> i64 {
    t.div_euclid(3_600_000)
}

fn gate(s: &mut String, coins: &[Coin]) {
    let base = gate_set(coins, false);
    let (_, met) = gate_line(&base);
    let _ = writeln!(s, "## The gate\n\n**{}.** Gate: at least 200 gaps of 0.5 % and more with the USDT contract stood and 500 $ or more printed at 0.5 % or farther, on at least 10 coins, no coin above a quarter.\n", if met { "Met: go on to a page with $" } else { "Not met: the count is the answer" });
    let _ = writeln!(
        s,
        "| reading (the first row is the gate) | gaps | coins | top coin | gate |\n|---|---|---|---|---|"
    );
    let day = top(&counts(&base, |(_, g)| day_of(g.t))).map(|x| x.0);
    let coin = top(&counts(&base, |(c, _)| c.usdc.clone())).map(|x| x.0);
    let half = |keep: &dyn Fn(G) -> bool| pick(coins, false, |x| x.1.d == 1 && keep(x));
    let variants: Vec<(String, Vec<G>)> = vec![
        ("as fixed".into(), base.clone()),
        (
            "stood by 8 ms alone".into(),
            half(&|(c, g)| !c.major() && g.stood8() && money(g)),
        ),
        (
            "with BTC and ETH".into(),
            half(&|(_, g)| g.stood() && money(g)),
        ),
        (
            "standing difference carried past 5 empty minutes".into(),
            gate_set(coins, true),
        ),
        (
            "without the 500 $".into(),
            half(&|(c, g)| !c.major() && g.stood()),
        ),
        (
            "without the stood condition".into(),
            half(&|(c, g)| !c.major() && money(g)),
        ),
        (
            "without gaps of one aggTrades row".into(),
            base.iter().copied().filter(|x| x.1.rows > 1).collect(),
        ),
        (
            "without gaps where the USDT range reached D/4 inside the 100 ms".into(),
            base.iter().copied().filter(|x| !x.1.range_hit).collect(),
        ),
        (
            "without the first 7 days of a listing".into(),
            base.iter()
                .copied()
                .filter(|&(c, g)| g.t >= c.onboard_ms + 7 * 86_400_000)
                .collect(),
        ),
        (
            format!(
                "without the top day {}",
                day.map(date_of_day).unwrap_or_default()
            ),
            base.iter()
                .copied()
                .filter(|x| Some(day_of(x.1.t)) != day)
                .collect(),
        ),
        (
            format!("without the top coin {}", coin.clone().unwrap_or_default()),
            base.iter()
                .copied()
                .filter(|x| Some(&x.0.usdc) != coin.as_ref())
                .collect(),
        ),
    ];
    for (name, rows) in &variants {
        let _ = writeln!(s, "| {name} | {} |", gate_line(rows).0);
    }
}

fn kind_name(stood: bool) -> &'static str {
    if stood {
        "stood"
    } else {
        "deep first"
    }
}

/// Table 2-4: per D and who moved.
fn by_d(s: &mut String, coins: &[Coin]) {
    let _ = writeln!(s, "\n## By D and who moved (BTC and ETH apart)\n\n| coins | D % | who | gaps | 500 $+ % | $ median | one row % | one taker order % | back ms median | back ms worst tenth | never in 60 s % | USDT came, of 100 returned | cut by the tape |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    for major in [false, true] {
        for (i, d) in DS.iter().enumerate() {
            for stood in [true, false] {
                let rows = pick(coins, false, |(c, g)| {
                    c.major() == major && g.d == i && g.stood() == stood
                });
                let all = rows.len();
                let usd = sorted(rows.iter().map(|x| x.1.usd).collect());
                let count = |k: &dyn Fn(&Gap) -> bool| rows.iter().filter(|x| k(x.1)).count();
                let back = sorted(
                    rows.iter()
                        .filter(|x| !x.1.cut)
                        .map(|x| x.1.back_ms.map_or(f64::INFINITY, f))
                        .collect(),
                );
                let ms = |q| match at(&back, q) {
                    Some(v) if v.is_finite() => format!("{v:.0}"),
                    Some(_) => "never".into(),
                    None => "-".into(),
                };
                let returned = count(&|g| g.back_ms.is_some());
                let _ = writeln!(
                    s,
                    "| {} | {} | {} | {all} | {} | {:.0} | {} | {} | {} | {} | {} | {} | {} |",
                    if major { "BTC, ETH" } else { "the rest" },
                    d * 100.0,
                    kind_name(stood),
                    pct(count(&money), all),
                    at(&usd, 50).unwrap_or(0.0),
                    pct(count(&|g| g.rows == 1), all),
                    pct(count(&|g| g.one_taker), all),
                    ms(50),
                    ms(90),
                    pct(
                        count(&|g| g.back_ms.is_none() && !g.cut),
                        all - count(&|g| g.cut)
                    ),
                    pct(count(&|g| g.usdt_came), returned),
                    count(&|g| g.cut),
                );
            }
        }
    }
    let _ = writeln!(s, "\n## «Stood», each column (BTC and ETH apart)\n\n| D % | gaps | stood by 8 ms | stood by 100 ms | both | both and 500 $+ | USDT range reached D/4 among both |\n|---|---|---|---|---|---|---|");
    for (i, d) in DS.iter().enumerate() {
        let rows = pick(coins, false, |(c, g)| !c.major() && g.d == i);
        let count = |k: &dyn Fn(&Gap) -> bool| rows.iter().filter(|x| k(x.1)).count();
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} | {} | {} |",
            d * 100.0,
            rows.len(),
            count(&Gap::stood8),
            count(&Gap::stood100),
            count(&Gap::stood),
            count(&|g| g.stood() && money(g)),
            count(&|g| g.stood() && g.range_hit)
        );
    }
}

fn months_and_ways(s: &mut String, coins: &[Coin]) {
    let _ = writeln!(s, "\n## D x way x month (coin by coin: `by_coin.tsv`)\n\nEach cell: gaps / stood / stood with 500 $+.\n\n| D % | way | 2026-10 | 2026-11 | 2026-12 (18 days) | BTC, ETH, all months |\n|---|---|---|---|---|---|");
    for (i, d) in DS.iter().enumerate() {
        for down in [true, false] {
            let cell = |rows: Vec<G>| {
                let stood = rows.iter().filter(|x| x.1.stood()).count();
                let rich = rows.iter().filter(|x| x.1.stood() && money(x.1)).count();
                format!("{} / {stood} / {rich}", rows.len())
            };
            let month = |m: &str| {
                cell(pick(coins, false, |(c, g)| {
                    !c.major() && g.d == i && g.down == down && month_of(g.t) == m
                }))
            };
            let _ = writeln!(
                s,
                "| {} | {} | {} | {} | {} | {} |",
                d * 100.0,
                if down { "down" } else { "up" },
                month("2026-10"),
                month("2026-11"),
                month("2026-12"),
                cell(pick(coins, false, |(c, g)| c.major()
                    && g.d == i
                    && g.down == down)),
            );
        }
    }
}

fn per_coin(s: &mut String, coins: &[Coin]) {
    let _ = writeln!(s, "\n## Coin by coin\n\n| coin | price step % (median of days' gaps) | days | prints | $ a day, thousands | gaps 0.3 / 0.5 / 1 / 2 | 0.5 stood down / up | 0.5 stood 500 $+: Oct / Nov / Dec | gate share % |\n|---|---|---|---|---|---|---|---|---|");
    let gate_all = gate_set(coins, false).len();
    for c in coins {
        let read = c.days.iter().filter(|d| d.cause == "read").count();
        let prints: usize = c.days.iter().map(|d| d.prints).sum();
        let usd: f64 = c.days.iter().map(|d| d.usd).sum();
        let count = |k: &dyn Fn(&Gap) -> bool| c.gaps.iter().filter(|g| k(g)).count();
        let tick = median(
            &mut c
                .gaps
                .iter()
                .map(|g| c.c.tick / g.price * 100.0)
                .collect::<Vec<_>>(),
        );
        let rich = |m: &str| count(&|g| g.d == 1 && g.stood() && money(g) && month_of(g.t) == m);
        let mine = count(&|g| g.d == 1 && g.stood() && money(g));
        let _ = writeln!(
            s,
            "| {} | {} | {read} | {prints} | {:.0} | {} / {} / {} / {} | {} / {} | {} / {} / {} | {} |",
            c.c.usdc,
            tick.map_or("-".into(), |t| format!("{t:.4}")),
            usd / n(read.max(1)) / 1e3,
            count(&|g| g.d == 0),
            count(&|g| g.d == 1),
            count(&|g| g.d == 2),
            count(&|g| g.d == 3),
            count(&|g| g.d == 1 && g.stood() && g.down),
            count(&|g| g.d == 1 && g.stood() && !g.down),
            rich("2026-10"),
            rich("2026-11"),
            rich("2026-12"),
            if c.c.major() { "apart".into() } else { pct(mine, gate_all) },
        );
    }
}

fn step_hours_sticks(s: &mut String, coins: &[Coin]) {
    let _ = writeln!(s, "\n## Fine and coarse price step (BTC and ETH apart)\n\n| D % | step | gaps | stood | stood 500 $+ | coins | $ median of stood |\n|---|---|---|---|---|---|---|");
    for (i, d) in DS.iter().enumerate() {
        for fine in [true, false] {
            let rows = pick(coins, false, |(c, g)| {
                !c.major() && g.d == i && (c.tick / g.price < 1e-4) == fine
            });
            let stood: Vec<G> = rows.iter().copied().filter(|x| x.1.stood()).collect();
            let usd = sorted(stood.iter().map(|x| x.1.usd).collect());
            let _ = writeln!(
                s,
                "| {} | {} | {} | {} | {} | {} | {:.0} |",
                d * 100.0,
                if fine { "fine (< 0.01 %)" } else { "coarse" },
                rows.len(),
                stood.len(),
                stood.iter().filter(|x| money(x.1)).count(),
                counts(&stood, |(c, _)| c.usdc.clone()).len(),
                at(&usd, 50).unwrap_or(0.0)
            );
        }
    }
    let _ = writeln!(s, "\n## Hours (UTC), stood with 500 $+, BTC and ETH apart\n\n| hour | 0.3 % | 0.5 % | 1 % | 2 % |\n|---|---|---|---|---|");
    for h in 0..24 {
        let cell = |i: usize| {
            pick(coins, false, |(c, g)| {
                !c.major() && g.d == i && g.stood() && money(g) && hour(g.t) % 24 == h
            })
            .len()
        };
        let _ = writeln!(
            s,
            "| {h} | {} | {} | {} | {} |",
            cell(0),
            cell(1),
            cell(2),
            cell(3)
        );
    }
    let _ = writeln!(s, "\n## A USDT stick of 5 % in the same second (the 1 000 ms before the gap), BTC and ETH apart\n\n| D % | stick | gaps | stood | stood 500 $+ |\n|---|---|---|---|---|");
    for (i, d) in DS.iter().enumerate() {
        for stick in [true, false] {
            let rows = pick(coins, false, |(c, g)| {
                !c.major() && g.d == i && g.stick5 == stick
            });
            let stood = rows.iter().filter(|x| x.1.stood()).count();
            let rich = rows.iter().filter(|x| x.1.stood() && money(x.1)).count();
            let _ = writeln!(
                s,
                "| {} | {} | {} | {stood} | {rich} |",
                d * 100.0,
                if stick { "yes" } else { "no" },
                rows.len()
            );
        }
    }
}

fn deep_first(s: &mut String, coins: &[Coin]) {
    let _ = writeln!(s, "\n## The other kind: the deep one went first (BTC and ETH apart)\n\n$ at D or farther printed later than the lag after the USDT move began.\n\n| D % | gaps | with a move found | all their $ | $ later than 4 ms | 8 ms | 20 ms | gaps with 500 $+ later than 20 ms |\n|---|---|---|---|---|---|---|---|");
    for (i, d) in DS.iter().enumerate() {
        let rows = pick(coins, false, |(c, g)| !c.major() && g.d == i && !g.stood());
        let sum = |k: usize| rows.iter().filter_map(|x| x.1.late.get(k)).sum::<f64>();
        let _ = writeln!(
            s,
            "| {} | {} | {} | {:.0} | {:.0} | {:.0} | {:.0} | {} |",
            d * 100.0,
            rows.len(),
            rows.iter().filter(|x| x.1.moved_at.is_some()).count(),
            rows.iter().map(|x| x.1.usd).sum::<f64>(),
            sum(0),
            sum(1),
            sum(2),
            rows.iter()
                .filter(|x| x.1.late.get(2).is_some_and(|&v| v >= 500.0))
                .count(),
        );
    }
}

fn attack(s: &mut String, coins: &[Coin]) {
    let base = gate_set(coins, false);
    let all = base.len();
    let _ = writeln!(s, "\n## The attack on the gate's set ({all} gaps)\n");
    let count = |k: &dyn Fn(G) -> bool| base.iter().filter(|&&x| k(x)).count();
    let _ = writeln!(
        s,
        "- One aggTrades row only: {} ({} %).",
        count(&|x| x.1.rows == 1),
        pct(count(&|x| x.1.rows == 1), all)
    );
    let _ = writeln!(
        s,
        "- USDT range reached D/4 inside the 100 ms although its ends did not: {}.",
        count(&|x| x.1.range_hit)
    );
    let _ = writeln!(
        s,
        "- In the first 7 days after the USDC listing: {}.",
        count(&|(c, g)| g.t < c.onboard_ms + 7 * 86_400_000)
    );
    let off = sorted(base.iter().map(|x| (x.1.sd - 1.0).abs() * 1e4).collect());
    let few = count(&|x| x.1.sd_n < 10);
    let _ = writeln!(s, "- Standing difference at these gaps, |sd - 1| bps: median {:.1}, worst tenth {:.1}, max {:.1}; under 10 samples in its 5 minutes: {few}.", at(&off, 50).unwrap_or(0.0), at(&off, 90).unwrap_or(0.0), at(&off, 100).unwrap_or(0.0));
    let days = counts(&base, |(_, g)| day_of(g.t));
    let mut list: Vec<(&i64, &usize)> = days.iter().collect();
    list.sort_by(|a, b| b.1.cmp(a.1));
    let shown: Vec<String> = list
        .iter()
        .take(5)
        .map(|(d, k)| format!("{} {k}", date_of_day(**d)))
        .collect();
    let _ = writeln!(
        s,
        "- Days with a gap: {} of 79; the top five: {}.",
        days.len(),
        shown.join(", ")
    );
    if let Some((h, k)) = top(&counts(&base, |(_, g)| hour(g.t))) {
        let in_it: Vec<G> = base.iter().copied().filter(|x| hour(x.1.t) == h).collect();
        let _ = writeln!(
            s,
            "- Top hour: {} {:02}:00 UTC, {k} gaps ({} %) on {} coins.",
            date_of_day(h.div_euclid(24)),
            h.rem_euclid(24),
            pct(k, all),
            counts(&in_it, |(c, _)| c.usdc.clone()).len()
        );
    }
    let minutes = counts(&base, |(_, g)| g.t.div_euclid(60_000));
    let _ = writeln!(
        s,
        "- Distinct minutes with a gap: {}; distinct coin-days: {}.",
        minutes.len(),
        counts(&base, |(c, g)| (c.usdc.clone(), day_of(g.t))).len()
    );
    let by = counts(&base, |(c, _)| c.usdc.clone());
    let mut list: Vec<(&String, &usize)> = by.iter().collect();
    list.sort_by(|a, b| b.1.cmp(a.1));
    let shown: Vec<String> = list
        .iter()
        .take(8)
        .map(|(c, k)| format!("{c} {k}"))
        .collect();
    let _ = writeln!(s, "- Top coins: {}.", shown.join(", "));
}

fn left_out(s: &mut String, contracts: &[Contract], coins: &[Coin]) {
    let _ = writeln!(s, "\n## Left out, each with its cause\n\n### Contracts\n");
    let mut causes: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for c in contracts {
        causes.entry(&c.cause).or_default().push(&c.usdc);
    }
    for (cause, list) in &causes {
        let _ = writeln!(
            s,
            "- {cause}: {} ({}).",
            list.len(),
            if *cause == "ok" {
                "counted".into()
            } else {
                list.join(", ")
            }
        );
    }
    let _ = writeln!(s, "\n### Coin-days (79 a kept contract; `coin_days.tsv`)\n");
    let mut days: BTreeMap<&str, (usize, f64)> = BTreeMap::new();
    let mut off_tick = 0;
    for c in coins {
        for d in &c.days {
            let e = days.entry(d.cause).or_default();
            e.0 += 1;
            e.1 += d.usd;
            off_tick += d.off_tick;
        }
    }
    for (cause, (k, usd)) in &days {
        let _ = writeln!(
            s,
            "- {cause}: {k} coin-days, $ {:.0} million of USDC prints.",
            usd / 1e6
        );
    }
    let _ = writeln!(s, "- Prints whose price is no multiple of today's tickSize: {off_tick} (the step column is today's).");
    let total: u64 = coins.iter().map(|c| c.left.prints).sum();
    let no_usdt: u64 = coins.iter().map(|c| c.left.no_usdt_prints).sum();
    let no_sd: u64 = coins.iter().map(|c| c.left.no_sd_prints).sum();
    let sd_usd: f64 = coins.iter().map(|c| c.left.no_sd_usd).sum();
    let usd: f64 = coins.iter().map(|c| c.left.usd).sum();
    let share = |k: u64| {
        100.0 * f(i64::try_from(k).unwrap_or(0)) / f(i64::try_from(total.max(1)).unwrap_or(1))
    };
    let _ = writeln!(s, "\n### Prints\n\n- Fed to the count: {total} rows, $ {:.0} million.\n- No USDT print yet at their moment: {no_usdt}.\n- No sample of the standing difference in the 5 minutes before: {no_sd} rows ({:.3} %), $ {:.1} million ({:.3} %); the «carried» row of the gate reads them.", usd / 1e6, share(no_sd), sd_usd / 1e6, 100.0 * sd_usd / usd.max(1.0));
    for (i, d) in DS.iter().enumerate() {
        let k: u64 = coins.iter().filter_map(|c| c.left.early.get(i)).sum();
        let v: f64 = coins.iter().filter_map(|c| c.left.early_usd.get(i)).sum();
        let _ = writeln!(s, "- D = {} %: at D or farther after their gap had ended and before 10 s of quiet, in no gap: {k} rows, $ {v:.0}.", d * 100.0);
    }
}

pub fn report(contracts: &[Contract], coins: &[Coin]) -> String {
    let mut s = String::from(
        "# TK-1125 H-564: USDC against USDT, a blind count, 1 October - 18 December 2026\n\n",
    );
    gate(&mut s, coins);
    by_d(&mut s, coins);
    months_and_ways(&mut s, coins);
    per_coin(&mut s, coins);
    step_hours_sticks(&mut s, coins);
    deep_first(&mut s, coins);
    attack(&mut s, coins);
    left_out(&mut s, contracts, coins);
    s
}
