//! The tables of the count and the answer of the gate fixed in `kb/task/TK-1125/usdc-pair.md`, read by code.

use super::engine::{f, median, Gap, DS};
use super::rows::{day_of, month_of};
use super::{attack, Coin, Contract, DAY_LAST};
use alpha::breakout::xgrid::xcols::date_of_day;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// A gap with its coin.
pub type G<'a> = (&'a Contract, &'a Gap);

fn n(x: usize) -> f64 {
    f(i64::try_from(x).unwrap_or(i64::MAX))
}

pub fn pct(part: usize, all: usize) -> String {
    if all == 0 {
        "-".into()
    } else {
        format!("{:.1}", 100.0 * n(part) / n(all))
    }
}

/// The value at `q` percent of a sorted slice.
pub fn at(v: &[f64], q: usize) -> Option<f64> {
    v.get(v.len().checked_sub(1)? * q / 100).copied()
}

pub fn sorted(mut v: Vec<f64>) -> Vec<f64> {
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
pub fn gate_set(coins: &[Coin], carried: bool) -> Vec<G<'_>> {
    pick(coins, carried, |(c, g)| {
        g.d == 1 && !c.major() && g.stood() && money(g)
    })
}

pub fn counts<K: Ord>(rows: &[G], key: impl Fn(G) -> K) -> BTreeMap<K, usize> {
    let mut m = BTreeMap::new();
    for &g in rows {
        *m.entry(key(g)).or_insert(0) += 1;
    }
    m
}

pub fn top<K: Ord + Clone>(m: &BTreeMap<K, usize>) -> Option<(K, usize)> {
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

pub fn hour(t: i64) -> i64 {
    t.div_euclid(3_600_000)
}

/// The last two days of a contract whose tape ends before the last day of the count: it stopped trading in the window.
pub fn stopped(coins: &[Coin]) -> BTreeSet<(&str, i64)> {
    let mut out = BTreeSet::new();
    for c in coins {
        let last = c
            .days
            .iter()
            .rev()
            .find(|d| d.cause == "read")
            .map(|d| d.day);
        if let Some(last) = last.filter(|&l| l < DAY_LAST) {
            out.insert((c.c.usdc.as_str(), last));
            out.insert((c.c.usdc.as_str(), last - 1));
        }
    }
    out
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
    let gone = stopped(coins);
    let kept = |x: &G| !gone.contains(&(x.0.usdc.as_str(), day_of(x.1.t)));
    let names: Vec<String> = gone
        .iter()
        .map(|(c, d)| format!("{c} {}", date_of_day(*d)))
        .collect();
    let fine = |x: &G| x.0.tick / x.1.price < 1e-4;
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
                "without the last two days of a contract that stopped trading ({})",
                names.join(", ")
            ),
            base.iter().copied().filter(|x| kept(x)).collect(),
        ),
        (
            "without those days, gaps of one aggTrades row too".into(),
            base.iter()
                .copied()
                .filter(|x| kept(x) && x.1.rows > 1)
                .collect(),
        ),
        (
            "without gaps where the USDT contract had not printed for over 1 s".into(),
            base.iter()
                .copied()
                .filter(|x| x.1.deep_age <= 1_000)
                .collect(),
        ),
        (
            "fine price step alone (< 0.01 %)".into(),
            base.iter().copied().filter(|x| fine(x)).collect(),
        ),
        (
            "coarse price step alone".into(),
            base.iter().copied().filter(|x| !fine(x)).collect(),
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

/// The D table again without the days a stopping contract was dying.
fn without_stopped(s: &mut String, coins: &[Coin]) {
    let gone = stopped(coins);
    let _ = writeln!(s, "\n## The same without the stopped contract's last two days (BTC and ETH apart)\n\n| D % | gaps: all / without | stood: all / without | stood 500 $+: all / without | of the stood without them: $ median | back ms median | never % | USDT came of 100 |\n|---|---|---|---|---|---|---|---|");
    for (i, d) in DS.iter().enumerate() {
        let all = pick(coins, false, |(c, g)| !c.major() && g.d == i);
        let rest: Vec<G> = all
            .iter()
            .copied()
            .filter(|x| !gone.contains(&(x.0.usdc.as_str(), day_of(x.1.t))))
            .collect();
        let stood = |v: &[G]| v.iter().filter(|x| x.1.stood()).count();
        let rich = |v: &[G]| v.iter().filter(|x| x.1.stood() && money(x.1)).count();
        let of: Vec<G> = rest.iter().copied().filter(|x| x.1.stood()).collect();
        let usd = sorted(of.iter().map(|x| x.1.usd).collect());
        let back = sorted(
            of.iter()
                .filter(|x| !x.1.cut)
                .map(|x| x.1.back_ms.map_or(f64::INFINITY, f))
                .collect(),
        );
        let returned = of.iter().filter(|x| x.1.back_ms.is_some()).count();
        let never = of
            .iter()
            .filter(|x| x.1.back_ms.is_none() && !x.1.cut)
            .count();
        let _ = writeln!(
            s,
            "| {} | {} / {} | {} / {} | {} / {} | {:.0} | {:.0} | {} | {} |",
            d * 100.0,
            all.len(),
            rest.len(),
            stood(&all),
            stood(&rest),
            rich(&all),
            rich(&rest),
            at(&usd, 50).unwrap_or(0.0),
            at(&back, 50).unwrap_or(0.0),
            pct(never, back.len()),
            pct(of.iter().filter(|x| x.1.usdt_came).count(), returned),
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

pub fn report(contracts: &[Contract], coins: &[Coin]) -> String {
    let mut s = String::from(
        "# TK-1125 H-564: USDC against USDT, a blind count, 1 October - 18 December 2026\n\n",
    );
    gate(&mut s, coins);
    by_d(&mut s, coins);
    without_stopped(&mut s, coins);
    months_and_ways(&mut s, coins);
    per_coin(&mut s, coins);
    step_hours_sticks(&mut s, coins);
    deep_first(&mut s, coins);
    attack::attack(&mut s, coins);
    attack::left_out(&mut s, contracts, coins);
    s
}
