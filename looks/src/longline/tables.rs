//! The tables of H-610 and H-611. A lot's $ is a quarter of its grid's, so a sum is one 500 $ deposit's.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use alpha::wickentry::tape::DAY_MS;
use anyhow::{ensure, Context, Result};
use chrono::NaiveDate;

use super::deal::{apart, deal, Extra, Memory, Rule, QUIET};
use super::{real, Args, Study};
use crate::fastturn::money::{count, stats, Stats, GMT4, R_USD};
use crate::riskset::lots::{Lot, HOUR_MS};
use crate::riskset::money::{trade, Trade};
use crate::stepchange::stats::of_sum;

const CAPS: [usize; 5] = [1, 2, 3, 5, usize::MAX];

struct Row<'a> {
    trades: Vec<Trade<'a>>,
    /// (outside the list, the lot's place in the study)
    meta: Vec<(bool, usize)>,
}

impl<'a> Row<'a> {
    fn of(s: &Study, rule: &Rule, lots: &'a [Lot], two: bool) -> Row<'a> {
        let dealt = if two {
            apart(s, rule, lots)
        } else {
            deal(s, rule, lots)
        };
        let (trades, meta) = dealt
            .into_iter()
            .map(|d| (d.trade, (d.extra, d.at)))
            .unzip();
        Row { trades, meta }
    }

    fn stats(&self, s: &Study) -> Stats {
        stats(&s.cases, &self.trades)
    }

    /// The stats of one side of the row as dealt (`0` = both).
    fn side(&self, s: &Study, sd: i8) -> Stats {
        if sd == 0 {
            return self.stats(s);
        }
        let v: Vec<Trade> = self
            .trades
            .iter()
            .filter(|t| t.l.sd.signum() == sd)
            .cloned()
            .collect();
        stats(&s.cases, &v)
    }

    /// $ and lots of the part outside the list.
    fn extra(&self) -> (f64, f64) {
        let v: Vec<f64> = self
            .trades
            .iter()
            .zip(&self.meta)
            .filter(|(_, m)| m.0)
            .map(|(t, _)| t.pnl / 4.0)
            .collect();
        (v.iter().sum(), count(v.len()) / 4.0)
    }
}

pub(super) fn months(s: &Stats) -> String {
    let v: Vec<String> = s
        .months
        .iter()
        .map(|(m, x)| format!("{}:{x:.0}", m % 100))
        .collect();
    v.join(" ")
}

fn name(cap: usize) -> String {
    if cap == usize::MAX {
        "none".into()
    } else {
        cap.to_string()
    }
}

fn quiet() -> Rule {
    Rule {
        extra: Extra::Range(QUIET),
        ..Rule::LIVE
    }
}

/// The K of the assembly: none, by the evening before, and with the earlier range's coarsenings beside.
const KS: [Option<Memory>; 3] = [None, Some(Memory::Evening), Some(Memory::EveningCarried)];

/// The assembly: K, Z, the take of half, the quiet long line with a cap on it.
fn assembled(k: Option<Memory>, z: bool, t: bool, q: bool, cap: usize) -> Rule {
    Rule {
        kept: k,
        z,
        take: t,
        extra: if q { Extra::Range(QUIET) } else { Extra::None },
        cap,
        ..Rule::LIVE
    }
}

/// `Ke` = K by the evening before, `Kc` = the same with the carried coarsenings, `Kb` = K at the blow (the step-change page's).
fn label(k: Option<Memory>, z: bool, t: bool, q: bool) -> String {
    let k = k.map(|m| match m {
        Memory::Blow => "Kb",
        Memory::Evening => "Ke",
        Memory::BlowCarried => "Kbc",
        Memory::EveningCarried => "Kc",
    });
    let rest = [(z, "Z"), (t, "T"), (q, "Q")];
    let v: Vec<&str> = k
        .into_iter()
        .chain(rest.into_iter().filter_map(|(on, n)| on.then_some(n)))
        .collect();
    if v.is_empty() {
        "live".into()
    } else {
        v.join("+")
    }
}

/// (name, rule, long and short each in its own deposit)
fn rows() -> Vec<(&'static str, Rule, bool)> {
    let long = Rule {
        short: false,
        ..quiet()
    };
    vec![
        ("live", Rule::LIVE, false),
        (
            "quiet long alone",
            Rule {
                alone: true,
                ..long.clone()
            },
            false,
        ),
        ("live + quiet long", quiet(), false),
        (
            "live + all outside long",
            Rule {
                extra: Extra::All,
                ..Rule::LIVE
            },
            false,
        ),
        (
            "live long alone",
            Rule {
                short: false,
                ..Rule::LIVE
            },
            false,
        ),
        (
            "live short alone",
            Rule {
                long: false,
                ..Rule::LIVE
            },
            false,
        ),
        ("live long + quiet long", long, false),
        (
            "quiet short outside alone",
            Rule {
                long: false,
                alone: true,
                quiet_short: Some(QUIET),
                ..Rule::LIVE
            },
            false,
        ),
        (
            "live + quiet long + quiet short",
            Rule {
                quiet_short: Some(QUIET),
                ..quiet()
            },
            false,
        ),
        ("live, two deposits", Rule::LIVE, true),
        ("live + quiet long, two deposits", quiet(), true),
    ]
}

fn offered(s: &Study, rule: &Rule) -> f64 {
    let n = s
        .cases
        .lots
        .iter()
        .zip(&s.info)
        .filter(|(l, i)| rule.class(l, i).is_some() && trade(l, false, rule.take, 0).is_some())
        .count();
    count(n) / 4.0
}

fn rows_table(s: &Study) -> String {
    let mut out = String::from(
        "row\tside\tusd\tfall\ttrades\twon\tr\tworst\tminus\toutside_usd\toutside_lots\toffered\tmonths\n",
    );
    for (n, rule, two) in rows() {
        let row = Row::of(s, &rule, &s.cases.lots, two);
        let (usd, lots) = row.extra();
        for (sd, side) in [(0, "all"), (1, "long"), (-1, "short")] {
            let x = row.side(s, sd);
            if x.trades == 0.0 {
                continue;
            }
            let tail = if sd == 0 {
                format!("{usd:.1}\t{lots:.2}\t{:.2}", offered(s, &rule))
            } else {
                "\t\t".into()
            };
            let _ = writeln!(
                out,
                "{n}\t{side}\t{:.2}\t{:.2}\t{:.2}\t{:.1}\t{:.3}\t{:.1}\t{:.1}\t{tail}\t{}",
                x.usd,
                x.fall,
                x.trades,
                x.won,
                x.r(),
                x.worst,
                x.minus,
                months(&x),
            );
        }
    }
    out
}

fn borders_table(s: &Study) -> String {
    let mut out = String::from(
        "border\tusd\tfall\ttrades\toutside_usd\toutside_lots\toutside_r\talone_usd\talone_fall\talone_lots\tmonths\talone_months\n",
    );
    let mut all: Vec<(String, Extra)> = [0.10, 0.15, 0.20, 0.25, 0.30, 0.40]
        .into_iter()
        .map(|b| (format!("range < {:.0} %", b * 100.0), Extra::Range(b)))
        .collect();
    all.push(("no border".into(), Extra::All));
    all.extend(
        [5.0, 10.0, 20.0, 50.0]
            .into_iter()
            .map(|b| (format!("day before $ < {b:.0} M"), Extra::Vol(b * 1e6))),
    );
    for (n, extra) in all {
        let both = Rule {
            extra,
            ..Rule::LIVE
        };
        let alone = Rule {
            alone: true,
            short: false,
            ..both.clone()
        };
        let b = Row::of(s, &both, &s.cases.lots, false);
        let a = Row::of(s, &alone, &s.cases.lots, false);
        let (x, y) = (b.stats(s), a.stats(s));
        let (usd, lots) = b.extra();
        let _ = writeln!(
            out,
            "{n}\t{:.2}\t{:.2}\t{:.2}\t{usd:.1}\t{lots:.2}\t{:.3}\t{:.2}\t{:.2}\t{:.2}\t{}\t{}",
            x.usd,
            x.fall,
            x.trades,
            usd / lots / R_USD,
            y.usd,
            y.fall,
            y.trades,
            months(&x),
            months(&y),
        );
    }
    out
}

fn caps_table(s: &Study) -> String {
    let mut out = String::from("cap\tusd\tfall\ttrades\toutside_usd\toutside_lots\tmonths\n");
    for cap in CAPS {
        let row = Row::of(s, &Rule { cap, ..quiet() }, &s.cases.lots, false);
        let x = row.stats(s);
        let (usd, lots) = row.extra();
        let _ = writeln!(
            out,
            "{}\t{:.2}\t{:.2}\t{:.2}\t{usd:.1}\t{lots:.2}\t{}",
            name(cap),
            x.usd,
            x.fall,
            x.trades,
            months(&x)
        );
    }
    out
}

fn at(date: (i32, u32, u32), hour: i64, minute: i64) -> Result<i64> {
    let d = NaiveDate::from_ymd_opt(date.0, date.1, date.2).context("no such day")?;
    let midnight = d.and_hms_opt(0, 0, 0).context("no midnight")?;
    Ok(midnight.and_utc().timestamp_millis() + hour * HOUR_MS + minute * 60_000)
}

/// Row less live, $: by 3-day blocks and by coins.
fn units(s: &Study, row: &Row, live: &Row) -> (BTreeMap<i64, f64>, BTreeMap<String, f64>) {
    let days = i64::try_from(s.cases.days).unwrap_or(0);
    let mut blocks: BTreeMap<i64, f64> = (0..(days + 2) / 3).map(|b| (b, 0.0)).collect();
    let mut coins: BTreeMap<String, f64> = BTreeMap::new();
    for (sign, r) in [(1.0, row), (-1.0, live)] {
        for t in &r.trades {
            let block = ((t.l.t_in + GMT4).div_euclid(DAY_MS) - s.cases.first) / 3;
            *blocks.entry(block).or_default() += sign * t.pnl / 4.0;
            *coins.entry(t.l.coin.clone()).or_default() += sign * t.pnl / 4.0;
        }
    }
    (blocks, coins)
}

fn compare_table(s: &Study) -> Result<String> {
    let mut out = String::from(
        "row\tusd\tfall\tdiff\tblocks_lo\tblocks_hi\tcoins_lo\tcoins_hi\tbest_coins\tdiff_less_best\tusd_less_best\tdiff_less_0512\tusd_less_0512\tdiff_less_2310\tusd_less_2310\tdiff_months\n",
    );
    let evening = vec![(at((2026, 10, 23), 19, 55)?, at((2026, 10, 24), 1, 30)?)];
    let fifth = vec![(
        at((2026, 12, 5), 0, 0)? - GMT4,
        at((2026, 12, 6), 0, 0)? - GMT4,
    )];
    let live = Row::of(s, &Rule::LIVE, &s.cases.lots, false);
    let mut all: Vec<(String, Rule, bool)> = rows()
        .into_iter()
        .skip(1)
        .map(|(n, r, two)| (n.to_string(), r, two))
        .collect();
    for k in [
        Memory::Blow,
        Memory::Evening,
        Memory::BlowCarried,
        Memory::EveningCarried,
    ] {
        let alone = assembled(Some(k), false, false, false, usize::MAX);
        all.push((label(Some(k), false, false, false), alone, false));
    }
    for (z, t) in [(true, false), (false, true)] {
        let one = assembled(None, z, t, false, usize::MAX);
        all.push((label(None, z, t, false), one, false));
    }
    // the take with the quiet line, without Z
    for k in KS {
        for cap in [2, usize::MAX] {
            all.push((
                format!("{} cap {}", label(k, false, true, true), name(cap)),
                assembled(k, false, true, true, cap),
                false,
            ));
        }
    }
    for k in [Memory::Evening, Memory::EveningCarried] {
        let three = assembled(Some(k), true, true, false, usize::MAX);
        all.push((label(Some(k), true, true, false), three, false));
        for cap in CAPS {
            for two in [false, true] {
                let on = if two { ", two deposits" } else { "" };
                all.push((
                    format!("{} cap {}{on}", label(Some(k), true, true, true), name(cap)),
                    assembled(Some(k), true, true, true, cap),
                    two,
                ));
            }
        }
    }
    for (n, rule, two) in all {
        let row = Row::of(s, &rule, &s.cases.lots, two);
        let (x, base) = (row.stats(s), live.stats(s));
        let (blocks, coins) = units(s, &row, &live);
        let (bl, bh) = of_sum(&blocks);
        let (cl, ch) = of_sum(&coins);
        let mut best: Vec<(&String, &f64)> = coins.iter().collect();
        best.sort_by(|a, b| b.1.total_cmp(a.1));
        let best: Vec<String> = best.iter().take(3).map(|c| c.0.clone()).collect();
        let _ = write!(
            out,
            "{n}\t{:.2}\t{:.2}\t{:.2}\t{bl:.0}\t{bh:.0}\t{cl:.0}\t{ch:.0}\t{}",
            x.usd,
            x.fall,
            x.usd - base.usd,
            best.join(" ")
        );
        // the row and live lose the same coins and spans
        for (banned, spans) in [
            (best.clone(), Vec::new()),
            (Vec::new(), fifth.clone()),
            (Vec::new(), evening.clone()),
        ] {
            let cut = |r: &Rule| Rule {
                banned: banned.clone(),
                out: spans.clone(),
                ..r.clone()
            };
            let a = Row::of(s, &cut(&rule), &s.cases.lots, two).stats(s);
            let b = Row::of(s, &cut(&Rule::LIVE), &s.cases.lots, false).stats(s);
            let _ = write!(out, "\t{:.2}\t{:.2}", a.usd - b.usd, a.usd);
        }
        let mut diff = x.months.clone();
        for (m, v) in &base.months {
            *diff.entry(*m).or_default() -= v;
        }
        let diff = Stats {
            months: diff,
            ..Stats::default()
        };
        let _ = writeln!(out, "\t{}", months(&diff));
    }
    Ok(out)
}

fn assembly_table(s: &Study) -> String {
    let mut out = String::from(
        "levers\tcap\tdeposits\tside\tusd\tfall\ttrades\twon\tr\toutside_usd\tusd_at_live_fall\tmonths\n",
    );
    let live = Row::of(s, &Rule::LIVE, &s.cases.lots, false).stats(s);
    for bits in 0..24_usize {
        let k = KS.get(bits / 8).copied().flatten();
        let [z, t, q] = [1, 2, 4].map(|b| bits & b != 0);
        let caps: &[usize] = if q { &CAPS } else { &[usize::MAX] };
        for &cap in caps {
            for two in [false, true] {
                let row = Row::of(s, &assembled(k, z, t, q, cap), &s.cases.lots, two);
                for (sd, side) in [(0, "all"), (1, "long"), (-1, "short")] {
                    let x = row.side(s, sd);
                    let tail = if sd == 0 {
                        format!("{:.1}\t{:.1}", row.extra().0, x.usd * live.fall / x.fall)
                    } else {
                        "\t".into()
                    };
                    let _ = writeln!(
                        out,
                        "{}\t{}\t{}\t{side}\t{:.2}\t{:.2}\t{:.2}\t{:.1}\t{:.3}\t{tail}\t{}",
                        label(k, z, t, q),
                        name(cap),
                        if two { 2 } else { 1 },
                        x.usd,
                        x.fall,
                        x.trades,
                        x.won,
                        x.r(),
                        months(&x),
                    );
                }
            }
        }
    }
    out
}

/// The groups the why and the thin-coin tables are read by: places of lots of the fine step's other side.
fn groups(s: &Study) -> Vec<(&'static str, Vec<usize>)> {
    let names = [
        "quiet long outside",
        "loud long outside",
        "quiet short outside",
        "loud short outside",
        "list long",
        "list short",
    ];
    let mut out: Vec<(&'static str, Vec<usize>)> = names.iter().map(|&n| (n, Vec::new())).collect();
    for (k, (l, i)) in s.cases.lots.iter().zip(&s.info).enumerate() {
        if i.broken || trade(l, false, false, 0).is_none() {
            continue;
        }
        let side = usize::from(l.sd < 0);
        let g = if l.fine {
            4 + side
        } else {
            let Some(range) = i.range else {
                continue;
            };
            2 * side + usize::from(range >= QUIET)
        };
        if let Some(v) = out.get_mut(g) {
            v.1.push(k);
        }
    }
    out
}

fn quantile(mut v: Vec<f64>, q: usize) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len().saturating_sub(1) * q / 100)
        .copied()
        .unwrap_or(f64::NAN)
}

/// (lots, $, R) of the lots at these places, each at its own result, no deposit.
fn plain(s: &Study, at: &[usize]) -> (f64, f64, f64) {
    let v: Vec<f64> = at
        .iter()
        .filter_map(|&k| s.cases.lots.get(k))
        .filter_map(|l| trade(l, false, false, 0))
        .map(|t| t.pnl)
        .collect();
    let usd: f64 = v.iter().sum();
    (
        count(v.len()) / 4.0,
        usd / 4.0,
        usd / count(v.len()) / R_USD,
    )
}

fn why_table(s: &Study) -> String {
    let mut out = String::from(
        "group\tlots\tusd\tr\tcoins\tblow_med\tmfe_med\tmae_med\tdelay_med\tbtc_down_lots\tbtc_down_r\tbtc_flat_lots\tbtc_flat_r\tbtc_up_lots\tbtc_up_r\n",
    );
    for (n, at) in groups(s) {
        let (lots, usd, r) = plain(s, &at);
        let coins: BTreeSet<&str> = at
            .iter()
            .filter_map(|&k| s.cases.lots.get(k))
            .map(|l| l.coin.as_str())
            .collect();
        let med = |f: &dyn Fn(usize) -> Option<f64>| {
            quantile(at.iter().filter_map(|&k| f(k)).collect(), 50)
        };
        let blow = med(&|k| s.info.get(k).map(|i| i.blow_pct));
        let mfe = med(&|k| s.info.get(k).map(|i| i.mfe));
        let mae = med(&|k| s.info.get(k).map(|i| i.mae));
        let delay = med(&|k| {
            s.info
                .get(k)
                .map(|i| alpha::wickwalk::num::f64_from_i64(i.delay))
        });
        let _ = write!(
            out,
            "{n}\t{lots:.2}\t{usd:.1}\t{r:.3}\t{}\t{blow:.2}\t{mfe:.2}\t{mae:.2}\t{delay:.0}",
            coins.len()
        );
        // the minute of BTC the blow fell in
        for (lo, hi) in [
            (f64::NEG_INFINITY, -0.002),
            (-0.002, 0.002),
            (0.002, f64::INFINITY),
        ] {
            let part: Vec<usize> = at
                .iter()
                .copied()
                .filter(|&k| {
                    s.info
                        .get(k)
                        .and_then(|i| i.btc)
                        .is_some_and(|b| b > lo && b <= hi)
                })
                .collect();
            let (lots, _, r) = plain(s, &part);
            let _ = write!(out, "\t{lots:.2}\t{r:.3}");
        }
        out.push('\n');
    }
    out
}

/// Long against short on the coins that had a quiet lot outside the list on both sides.
fn sides_table(s: &Study) -> String {
    let groups = groups(s);
    let at = |g: usize| groups.get(g).map_or(&[][..], |g| g.1.as_slice());
    let coins = |g: usize| -> BTreeSet<&str> {
        at(g)
            .iter()
            .filter_map(|&k| s.cases.lots.get(k))
            .map(|l| l.coin.as_str())
            .collect()
    };
    let both: BTreeSet<&str> = coins(0).intersection(&coins(2)).copied().collect();
    let mut out = String::from("side\tshared_coins\tlots\tusd\tr\n");
    for (g, side) in [(0, "long"), (2, "short")] {
        let part: Vec<usize> = at(g)
            .iter()
            .copied()
            .filter(|&k| {
                s.cases
                    .lots
                    .get(k)
                    .is_some_and(|l| both.contains(l.coin.as_str()))
            })
            .collect();
        let (lots, usd, r) = plain(s, &part);
        let _ = writeln!(out, "{side}\t{}\t{lots:.2}\t{usd:.1}\t{r:.3}", both.len());
    }
    out
}

fn real_table(s: &Study, thin: &[real::Thin]) -> String {
    let mut out = String::from(
        "group\tlots\twith_book\tfits_book\tfits_book_usd\tother_usd\tsize_over_depth_med\tsize_over_depth_p90\tcost_bps_mean\tcost_bps_med\tcost_bps_p90\ttick_of_stop_med\ttick_of_stop_p90\twith_tape\tpast_fits\tpast_10x\tpast_short_usd\tfirst_ms_lots\tfirst_ms_usd\tfirst_ms_r\tlater_lots\tlater_usd\tlater_r\n",
    );
    for (n, at) in groups(s) {
        let (mut ratio, mut cost, mut tick) = (Vec::new(), Vec::new(), Vec::new());
        let (mut fits, mut fits_usd, mut other_usd) = (0_usize, 0.0, 0.0);
        let (mut taped, mut past, mut ten, mut short_usd) = (0_usize, 0_usize, 0_usize, 0.0);
        let (mut first, mut later) = (Vec::new(), Vec::new());
        for &k in &at {
            let (Some(l), Some(i), Some(t)) = (s.cases.lots.get(k), s.info.get(k), thin.get(k))
            else {
                continue;
            };
            let usd = l.size * l.net / 4.0;
            cost.push((i.model - l.net) * 1e4);
            tick.push(l.step / l.p_in / l.stop_share());
            if let Some(d) = t.depth {
                ratio.push(l.size / d);
                if l.size <= d {
                    fits += 1;
                    fits_usd += usd;
                } else {
                    other_usd += usd;
                }
            }
            if let Some(p) = t.past {
                taped += 1;
                if p >= l.size {
                    past += 1;
                } else {
                    short_usd += usd;
                }
                ten += usize::from(p >= 10.0 * l.size);
            }
            if i.wait <= 1 {
                first.push(k);
            } else {
                later.push(k);
            }
        }
        let (lots, _, _) = plain(s, &at);
        let mean = cost.iter().sum::<f64>() / count(cost.len());
        let (a, b) = (plain(s, &first), plain(s, &later));
        let _ = writeln!(
            out,
            "{n}\t{lots:.2}\t{:.2}\t{:.2}\t{fits_usd:.1}\t{other_usd:.1}\t{:.4}\t{:.3}\t{mean:.1}\t{:.1}\t{:.1}\t{:.3}\t{:.3}\t{:.2}\t{:.2}\t{:.2}\t{short_usd:.1}\t{:.2}\t{:.1}\t{:.3}\t{:.2}\t{:.1}\t{:.3}",
            count(ratio.len()) / 4.0,
            count(fits) / 4.0,
            quantile(ratio.clone(), 50),
            quantile(ratio, 90),
            quantile(cost.clone(), 50),
            quantile(cost, 90),
            quantile(tick.clone(), 50),
            quantile(tick, 90),
            count(taped) / 4.0,
            count(past) / 4.0,
            count(ten) / 4.0,
            a.0,
            a.1,
            a.2,
            b.0,
            b.1,
            b.2,
        );
    }
    out
}

/// The quiet line at a smaller lot and at twice the cost of its exits.
fn size_table(s: &Study) -> String {
    let mut out = String::from("row\tcap\tusd\tfall\toutside_usd\tmonths\n");
    for (n, size, twice) in [
        ("lot 100 $ max", Some(100.0), false),
        ("lot 250 $ max", Some(250.0), false),
        ("lot 500 $ max", None, false),
        ("twice the exit's cost", None, true),
        ("twice the cost, lot 100 $", Some(100.0), true),
    ] {
        for cap in [3, usize::MAX] {
            let rule = Rule {
                size,
                twice,
                cap,
                ..quiet()
            };
            let copy = rule.lots(s);
            let row = Row::of(s, &rule, copy.as_deref().unwrap_or(&s.cases.lots), false);
            let x = row.stats(s);
            let _ = writeln!(
                out,
                "{n}\t{}\t{:.2}\t{:.2}\t{:.1}\t{}",
                name(cap),
                x.usd,
                x.fall,
                row.extra().0,
                months(&x)
            );
        }
    }
    out
}

/// The days that offer the most quiet lots at once, without a cap and with 3.
fn evenings_table(s: &Study) -> String {
    let rule = quiet();
    let day = |l: &Lot| (l.t_in + GMT4).div_euclid(DAY_MS);
    let mut offered: BTreeMap<i64, usize> = BTreeMap::new();
    for (l, i) in s.cases.lots.iter().zip(&s.info) {
        if rule.class(l, i) == Some(true) {
            *offered.entry(day(l)).or_default() += 1;
        }
    }
    let rows: Vec<Row> = [usize::MAX, 3]
        .into_iter()
        .map(|cap| Row::of(s, &Rule { cap, ..quiet() }, &s.cases.lots, false))
        .collect();
    let mut most: Vec<(i64, usize)> = offered.into_iter().collect();
    most.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut out = String::from("day_gmt4\toffered\ttaken\tusd\ttaken_cap3\tusd_cap3\n");
    for (d, n) in most.into_iter().take(12) {
        let date = chrono::DateTime::from_timestamp_millis(d * DAY_MS)
            .map(|t| t.date_naive().to_string())
            .unwrap_or_default();
        let _ = write!(out, "{date}\t{:.2}", count(n) / 4.0);
        for row in &rows {
            let v: Vec<f64> = row
                .trades
                .iter()
                .zip(&row.meta)
                .filter(|(t, m)| m.0 && day(t.l) == d)
                .map(|(t, _)| t.pnl / 4.0)
                .collect();
            let _ = write!(
                out,
                "\t{:.2}\t{:.1}",
                count(v.len()) / 4.0,
                v.iter().sum::<f64>()
            );
        }
        out.push('\n');
    }
    out
}

fn counts(s: &Study) -> String {
    let n = |f: &dyn Fn(&Lot, &super::Info) -> bool| {
        s.cases
            .lots
            .iter()
            .zip(&s.info)
            .filter(|(l, i)| f(l, i))
            .count()
    };
    let coins: BTreeSet<&str> = s.cases.lots.iter().map(|l| l.coin.as_str()).collect();
    format!(
        "what\tn\nlots read (4 grids)\t{}\ncoins\t{}\nbroken\t{}\nfine step\t{}\nfine by K of the evening before\t{}\noutside the list, no day before\t{}\nno book at the exit's charge said by the loader\t{}\n",
        s.cases.lots.len(),
        coins.len(),
        n(&|_, i| i.broken),
        n(&|l, i| !i.broken && l.fine),
        n(&|_, i| !i.broken && i.k[1]),
        n(&|l, i| !i.broken && !l.fine && i.range.is_none()),
        s.cases.said.replace(['\t', '\n'], " "),
    )
}

pub fn write(s: &Study, a: &Args) -> Result<()> {
    let [usd, lots, fall] = a.gate[..] else {
        anyhow::bail!("the gate is `usd lots fall`");
    };
    let live = Row::of(s, &Rule::LIVE, &s.cases.lots, false).stats(s);
    ensure!(
        (live.usd - usd).abs() < 0.06
            && (live.trades - lots).abs() < 0.001
            && (live.fall - fall).abs() < 0.06,
        "live is {:.3} $ / {:.2} lots / fall {:.3}, the gate asks {usd} / {lots} / {fall}",
        live.usd,
        live.trades,
        live.fall
    );
    let thin = real::read(s, &a.store, &a.tape)?;
    std::fs::create_dir_all(&a.out)?;
    for (name, text) in [
        ("counts", counts(s)),
        ("rows", rows_table(s)),
        ("borders", borders_table(s)),
        ("caps", caps_table(s)),
        ("compare", compare_table(s)?),
        ("assembly", assembly_table(s)),
        ("why", why_table(s)),
        ("sides", sides_table(s)),
        ("real", real_table(s, &thin)),
        ("size", size_table(s)),
        ("evenings", evenings_table(s)),
    ] {
        let path = a.out.join(format!("{name}.tsv"));
        std::fs::write(&path, text).with_context(|| format!("write {}", path.display()))?;
    }
    println!(
        "live {:.2} $ / {:.2} lots / fall {:.2}; tables in {}",
        live.usd,
        live.trades,
        live.fall,
        a.out.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levers_are_named_in_turn() {
        assert_eq!(label(None, false, false, false), "live");
        assert_eq!(label(Some(Memory::Evening), false, true, true), "Ke+T+Q");
        assert_eq!(name(usize::MAX), "none");
    }

    #[test]
    fn the_evening_is_five_hours_and_35_minutes() {
        let span = at((2026, 10, 24), 1, 30).unwrap_or(0) - at((2026, 10, 23), 19, 55).unwrap_or(0);
        assert_eq!(span, 335 * 60_000);
    }
}
