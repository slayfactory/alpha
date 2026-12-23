//! The two readings of `trades.tsv`. `blind`: counts, lateness and the sd of the net % with its mean hidden; it prints no $ and no
//! mean. `look`: $ and net % by cell and split (a look, no word).

use super::sim::{cells, class, median};
use crate::wickentry::bybit::price::worst_quarter;
use crate::wickentry::otherex::deposit::{grant, Held, DEPOSIT};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Taker fee, each way (В-269).
const FEE: f64 = 0.00035;
const DAY_MS: i64 = 86_400_000;
/// The critic's six days: 13, 16, 19, 22, 25 and 28 November.
const SIX: [i64; 6] = [20_770, 20_773, 20_776, 20_779, 20_782, 20_785];
/// The lot under which an order is a row apart.
const SMALL_USD: f64 = 100.0;
/// The floor of the word: this many times sd² (sd in %) trades of 100 $ and more.
const FLOOR: f64 = 87.0;

#[derive(clap::Args, Debug)]
pub struct Args {
    /// the directory `lagtake run` wrote
    #[arg(long)]
    pub out: PathBuf,
}

/// One row of `trades.tsv`.
#[derive(Clone, Debug, Default)]
pub struct Trade {
    pub cell: String,
    pub coin: String,
    pub day: i64,
    pub t: i64,
    pub dir: f64,
    pub mv: f64,
    pub arrive: i64,
    pub kind: String,
    pub usd: f64,
    pub px: f64,
    pub how: String,
    pub x: i64,
    pub out: f64,
    pub model: f64,
    pub mfe: f64,
    pub mae: f64,
    pub stale: bool,
    pub since: i64,
    pub came: bool,
    pub bn_in: f64,
    pub bn_out: f64,
    pub used: f64,
    pub fine: bool,
    /// the net return of its own size, a fraction, fees in; NaN without a fill
    pub net: f64,
}

impl Trade {
    #[must_use]
    pub fn filled(&self) -> bool {
        self.kind == "window" || self.kind == "quote"
    }

    fn usd_net(&self) -> f64 {
        self.usd * self.net
    }

    fn hold(&self) -> i64 {
        self.x - self.arrive
    }
}

/// The net of a round trip at `px` and `out`, both fees in.
#[must_use]
pub fn net(dir: f64, px: f64, out: f64) -> f64 {
    dir * (out / px - 1.0) - FEE * (1.0 + out / px)
}

fn parse(text: &str) -> Result<Vec<Trade>> {
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
    let at = |n: &str| {
        head.iter()
            .position(|x| *x == n)
            .with_context(|| format!("no column {n}"))
    };
    let [cell, coin, day, t, dir, mv, arrive, kind, usd, px] = [
        at("cell")?,
        at("coin")?,
        at("day")?,
        at("t")?,
        at("dir")?,
        at("move")?,
        at("arrive")?,
        at("kind")?,
        at("usd")?,
        at("px")?,
    ];
    let [how, x, out, model, mfe, mae, stale, since, came, bn_in] = [
        at("how")?,
        at("x")?,
        at("out")?,
        at("model")?,
        at("mfe")?,
        at("mae")?,
        at("stale")?,
        at("since")?,
        at("came")?,
        at("bn_in")?,
    ];
    let [bn_out, used, fine] = [at("bn_out")?, at("used")?, at("fine")?];
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let s = |i: usize| {
                f.get(i)
                    .copied()
                    .with_context(|| format!("a short row: {l}"))
            };
            let num = |i: usize| -> Result<f64> { Ok(s(i)?.parse()?) };
            let int = |i: usize| -> Result<i64> { Ok(s(i)?.parse()?) };
            Ok(Trade {
                cell: s(cell)?.into(),
                coin: s(coin)?.into(),
                day: int(day)?,
                t: int(t)?,
                dir: num(dir)?,
                mv: num(mv)?,
                arrive: int(arrive)?,
                kind: s(kind)?.into(),
                usd: num(usd)?,
                px: num(px)?,
                how: s(how)?.into(),
                x: int(x)?,
                out: num(out)?,
                model: num(model)?,
                mfe: num(mfe)?,
                mae: num(mae)?,
                stale: s(stale)? == "1",
                since: int(since)?,
                came: s(came)? == "1",
                bn_in: num(bn_in)?,
                bn_out: num(bn_out)?,
                used: num(used)?,
                fine: s(fine)? == "1",
                net: f64::NAN,
            })
        })
        .collect()
}

/// Read the trades and price each filled one: an exit without a print of our side takes its model price less the mean gap of the
/// worst quarter of the cell's exits that had one (PS-1513). Returns the number of those.
fn read(dir: &Path) -> Result<(Vec<Trade>, usize)> {
    let path = dir.join("trades.tsv");
    let text =
        std::fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
    let mut v = parse(&text)?;
    let mut gaps: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for r in v.iter().filter(|r| r.filled() && r.out.is_finite()) {
        gaps.entry(r.cell.clone())
            .or_default()
            .push(r.dir * (r.model - r.out) / r.model);
    }
    let worst: BTreeMap<String, f64> = gaps
        .into_iter()
        .map(|(k, mut g)| (k, worst_quarter(&mut g)))
        .collect();
    let mut priceless = 0;
    for r in v.iter_mut().filter(|r| r.filled()) {
        if !r.out.is_finite() {
            priceless += 1;
            r.out = r.model * (1.0 - r.dir * worst.get(&r.cell).copied().unwrap_or(0.0));
        }
        r.net = net(r.dir, r.px, r.out);
    }
    Ok((v, priceless))
}

fn sd(v: &[f64]) -> f64 {
    if v.len() < 2 {
        return f64::NAN;
    }
    let n = v.len() as f64;
    let m = v.iter().sum::<f64>() / n;
    (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (n - 1.0)).sqrt()
}

fn quantile(mut v: Vec<f64>, q: f64) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(f64::total_cmp);
    v[((v.len() - 1) as f64 * q).round() as usize]
}

fn count(v: &[&Trade], f: impl Fn(&Trade) -> bool) -> usize {
    v.iter().filter(|r| f(r)).count()
}

const BLIND: &str = "days\tcell\torders\tfirst_of_60s\tcontracts\tfilled_5ms\tfilled_quote\tno_trade_worse\tno_trade_silent\tgot_100\tgot_500\tbybit_came_half\tlargest_coin\tits_orders\tlargest_day\tits_orders_day";

fn blind_row(out: &mut String, days: &str, cell: &str, v: &[&Trade]) -> Result<()> {
    let mut coins: BTreeMap<&str, usize> = BTreeMap::new();
    let mut by_day: BTreeMap<i64, usize> = BTreeMap::new();
    for r in v {
        *coins.entry(&r.coin).or_default() += 1;
        *by_day.entry(r.day).or_default() += 1;
    }
    let top = coins.iter().max_by_key(|x| x.1);
    let day = by_day.iter().max_by_key(|x| x.1);
    writeln!(
        out,
        "{days}\t{cell}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        v.len(),
        count(v, |r| r.since > 60_000),
        coins.len(),
        count(v, |r| r.kind == "window"),
        count(v, |r| r.kind == "quote"),
        count(v, |r| r.kind == "worse"),
        count(v, |r| r.kind == "silent"),
        count(v, |r| r.usd >= SMALL_USD),
        count(v, |r| r.usd >= 500.0 - 1e-6),
        count(v, |r| r.came),
        top.map_or("-", |x| x.0),
        top.map_or(0, |x| *x.1),
        day.map_or_else(|| "-".into(), |x| date(*x.0)),
        day.map_or(0, |x| *x.1),
    )?;
    Ok(())
}

fn date(day: i64) -> String {
    chrono::DateTime::from_timestamp_millis(day * DAY_MS)
        .map_or_else(|| day.to_string(), |d| d.format("%m-%d").to_string())
}

fn lateness(text: &str) -> Result<String> {
    let mut rows: Vec<(usize, f64, f64)> = Vec::new();
    for l in text.lines().skip(1) {
        let f: Vec<&str> = l.split('\t').collect();
        let get = |i: usize| f.get(i).copied().with_context(|| format!("short: {l}"));
        rows.push((get(3)?.parse()?, get(4)?.parse()?, get(5)?.parse()?));
    }
    let mut out = String::from(
        "feed\tprints_in_24ms\tbursts\tmeasured\tmedian_ms\tp90_ms\tp99_ms\tover_1ms\tover_5ms\n",
    );
    for (feed, pick) in [("binance", 1usize), ("bybit", 2)] {
        for (name, k) in [
            ("all", None),
            ("under 100", Some(0)),
            ("100-1000", Some(1)),
            ("over 1000", Some(2)),
        ] {
            let of: Vec<&(usize, f64, f64)> = rows
                .iter()
                .filter(|r| k.is_none_or(|k| class(r.0) == k))
                .collect();
            let v: Vec<f64> = of
                .iter()
                .map(|r| if pick == 1 { r.1 } else { r.2 })
                .filter(|x| x.is_finite())
                .collect();
            writeln!(
                out,
                "{feed}\t{name}\t{}\t{}\t{:.2}\t{:.2}\t{:.1}\t{}\t{}",
                of.len(),
                v.len(),
                median(v.clone()).unwrap_or(f64::NAN),
                quantile(v.clone(), 0.9),
                quantile(v.clone(), 0.99),
                v.iter().filter(|&&x| x > 1.0).count(),
                v.iter().filter(|&&x| x > 5.0).count(),
            )?;
        }
    }
    Ok(out)
}

pub fn blind(a: &Args) -> Result<()> {
    let (v, _) = read(&a.out)?;
    let mut counts = format!("{BLIND}\n");
    let mut six = format!("{BLIND}\n");
    for c in cells() {
        let all: Vec<&Trade> = v.iter().filter(|r| r.cell == c.name).collect();
        blind_row(&mut counts, "13-30", c.name, &all)?;
        let some: Vec<&Trade> = all
            .iter()
            .copied()
            .filter(|r| SIX.contains(&r.day))
            .collect();
        blind_row(&mut six, "six", c.name, &some)?;
    }
    let mut days = format!("{BLIND}\n");
    for name in ["measured", "flat"] {
        let used: BTreeSet<i64> = v.iter().map(|r| r.day).collect();
        for d in used {
            let of: Vec<&Trade> = v.iter().filter(|r| r.cell == name && r.day == d).collect();
            blind_row(&mut days, &date(d), name, &of)?;
        }
    }
    let mut spread = String::from("cell\ttrades_100_and_more\tsd_of_net_pct\tfloor_trades\n");
    for name in ["measured", "flat"] {
        let nets: Vec<f64> = v
            .iter()
            .filter(|r| r.cell == name && r.filled() && r.usd >= SMALL_USD)
            .map(|r| r.net * 100.0)
            .collect();
        let s = sd(&nets);
        writeln!(
            spread,
            "{name}\t{}\t{s:.3}\t{:.0}",
            nets.len(),
            (FLOOR * s * s).ceil()
        )?;
    }
    let mut used = String::from("cell\torders\tunder_1ms\t1_to_5ms\tover_5ms\n");
    {
        let name = "measured";
        let of: Vec<&Trade> = v.iter().filter(|r| r.cell == name).collect();
        writeln!(
            used,
            "{name}\t{}\t{}\t{}\t{}",
            of.len(),
            count(&of, |r| r.used < 1.0),
            count(&of, |r| r.used >= 1.0 && r.used <= 5.0),
            count(&of, |r| r.used > 5.0),
        )?;
    }
    let late = lateness(&std::fs::read_to_string(a.out.join("bursts.tsv"))?)?;
    for (name, body) in [
        ("blind-cells.tsv", &counts),
        ("blind-six.tsv", &six),
        ("blind-days.tsv", &days),
        ("blind-sd.tsv", &spread),
        ("blind-used.tsv", &used),
        ("blind-lateness.tsv", &late),
    ] {
        std::fs::write(a.out.join(name), body)?;
        if name != "blind-days.tsv" {
            println!("== {name}\n{body}");
        }
    }
    Ok(())
}

const STATS: &str = "cell\tsplit\ttrades\tmean_net_pct\tusd\tpct_of_500\twon_pct\tmean_won_over_lost\tplus_over_minus\tworst_usd\tworst_pct\tdeepest_fall_usd\tsharpe\ttrades_a_day\tlongest_ms\thalf_ms\tover_1s\tshare_1s\tover_10s\tshare_10s\tover_1min\tshare_1min\tmfe_med_pct\tmfe_max_pct\tmae_med_pct\tmae_min_pct\texit_a\texit_b\texit_c\texit_open\tstale_a";

/// One line of the figures of some filled trades over `days` days.
fn stats(
    out: &mut String,
    cell: &str,
    split: &str,
    v: &[&Trade],
    days: &BTreeSet<i64>,
) -> Result<()> {
    let n = v.len();
    let usd: f64 = v.iter().map(|r| r.usd_net()).sum();
    let wins: Vec<f64> = v.iter().map(|r| r.net).filter(|&x| x > 0.0).collect();
    let losses: Vec<f64> = v.iter().map(|r| r.net).filter(|&x| x <= 0.0).collect();
    let mean = |x: &[f64]| x.iter().sum::<f64>() / x.len() as f64;
    let plus: f64 = v.iter().map(|r| r.usd_net()).filter(|&x| x > 0.0).sum();
    let minus: f64 = -v
        .iter()
        .map(|r| r.usd_net())
        .filter(|&x| x <= 0.0)
        .sum::<f64>();
    let worst = v.iter().min_by(|a, b| a.usd_net().total_cmp(&b.usd_net()));
    let mut by_exit: Vec<&&Trade> = v.iter().collect();
    by_exit.sort_by_key(|r| r.x);
    let (mut sum, mut peak, mut fall) = (0.0_f64, 0.0_f64, 0.0_f64);
    for r in by_exit {
        sum += r.usd_net();
        peak = peak.max(sum);
        fall = fall.max(peak - sum);
    }
    let daily: Vec<f64> = days
        .iter()
        .map(|&d| v.iter().filter(|r| r.day == d).map(|r| r.usd_net()).sum())
        .collect();
    let sharpe = mean(&daily) / sd(&daily) * 365.0_f64.sqrt();
    let held = |ms: i64| {
        let of: Vec<&&Trade> = v.iter().filter(|r| r.hold() > ms).collect();
        (of.len(), of.iter().map(|r| r.usd_net()).sum::<f64>() / usd)
    };
    let (s1, s10, s60) = (held(1_000), held(10_000), held(60_000));
    let pct = |f: fn(&Trade) -> f64| -> Vec<f64> { v.iter().map(|r| f(r) * 100.0).collect() };
    let exit = |h: &str| v.iter().filter(|r| r.how == h).count();
    writeln!(
        out,
        "{cell}\t{split}\t{n}\t{:.3}\t{usd:.2}\t{:.2}\t{:.1}\t{:.2}\t{:.2}\t{:.2}\t{:.3}\t{fall:.2}\t{sharpe:.2}\t{:.2}\t{}\t{:.0}\t{}\t{:.2}\t{}\t{:.2}\t{}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{}\t{}\t{}\t{}\t{}",
        v.iter().map(|r| r.net).sum::<f64>() / n as f64 * 100.0,
        usd / DEPOSIT * 100.0,
        wins.len() as f64 / n as f64 * 100.0,
        mean(&wins) / -mean(&losses),
        plus / minus,
        worst.map_or(0.0, |r| r.usd_net()),
        worst.map_or(0.0, |r| r.net * 100.0),
        n as f64 / days.len() as f64,
        v.iter().map(|r| r.hold()).max().unwrap_or(0),
        quantile(v.iter().map(|r| r.hold() as f64).collect(), 0.5),
        s1.0,
        s1.1,
        s10.0,
        s10.1,
        s60.0,
        s60.1,
        quantile(pct(|r| r.mfe), 0.5),
        quantile(pct(|r| r.mfe), 1.0),
        quantile(pct(|r| r.mae), 0.5),
        quantile(pct(|r| r.mae), 0.0),
        exit("a"),
        exit("b"),
        exit("c"),
        exit("o"),
        v.iter().filter(|r| r.stale).count(),
    )?;
    Ok(())
}

/// The trades of one cell that one 500 $ deposit takes, first come.
pub(super) fn granted<'a>(v: &[&'a Trade]) -> Vec<&'a Trade> {
    let lots: Vec<Held> = v
        .iter()
        .map(|r| Held {
            grid: 0,
            t_in: r.arrive,
            t_out: r.x,
            coin: r.coin.clone(),
            job: String::new(),
            pos: r.t.to_string(),
            size: r.usd,
        })
        .collect();
    let took = grant(&lots, |_| true);
    v.iter()
        .zip(took)
        .filter_map(|(r, t)| t.then_some(*r))
        .collect()
}

/// The coin or day that adds the most $.
fn top<K: Ord + Clone>(v: &[&Trade], key: impl Fn(&Trade) -> K) -> Option<K> {
    let mut sum: BTreeMap<K, f64> = BTreeMap::new();
    for r in v {
        *sum.entry(key(r)).or_default() += r.usd_net();
    }
    sum.into_iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|x| x.0)
}

type Split = (&'static str, fn(&Trade) -> bool);

const SPLITS: [Split; 19] = [
    ("long", |r| r.dir > 0.0),
    ("short", |r| r.dir < 0.0),
    ("got under 100 $", |r| r.usd < SMALL_USD),
    ("got 100-499 $", |r| {
        r.usd >= SMALL_USD && r.usd < 500.0 - 1e-6
    }),
    ("got 500 $", |r| r.usd >= 500.0 - 1e-6),
    ("filled in 5 ms", |r| r.kind == "window"),
    ("filled by the quote rule", |r| r.kind == "quote"),
    ("first of 60 s", |r| r.since > 60_000),
    ("within 60 s of the one before", |r| r.since <= 60_000),
    ("Bybit made half the gap in 1 s", |r| r.came),
    ("Bybit did not", |r| !r.came),
    ("fine step", |r| r.fine),
    ("coarse step", |r| !r.fine),
    ("move under 3.5 %", |r| r.mv.abs() < 0.035),
    ("move 3.5-5 %", |r| r.mv.abs() >= 0.035 && r.mv.abs() < 0.05),
    ("move 5 % and more", |r| r.mv.abs() >= 0.05),
    ("lateness under 1 ms", |r| r.used < 1.0),
    ("lateness 1-5 ms", |r| r.used >= 1.0 && r.used <= 5.0),
    ("lateness over 5 ms", |r| r.used > 5.0),
];

pub fn look(a: &Args) -> Result<()> {
    let (v, priceless) = read(&a.out)?;
    let days: BTreeSet<i64> = (20_770..=20_787).collect();
    let mut cells_out = format!("{STATS}\n");
    let mut splits = format!("{STATS}\n");
    let mut by_day = format!("{STATS}\n");
    let mut missed = String::from("cell\tfilled\ttaken_by_the_500_deposit\n");
    for c in cells().iter().filter(|c| !c.critic) {
        let all: Vec<&Trade> = v
            .iter()
            .filter(|r| r.cell == c.name && r.filled())
            .collect();
        let dep = granted(&all);
        writeln!(missed, "{}\t{}\t{}", c.name, all.len(), dep.len())?;
        stats(&mut cells_out, c.name, "one deposit", &dep, &days)?;
        stats(&mut cells_out, c.name, "every fill", &all, &days)?;
        let coin = top(&all, |r| r.coin.clone());
        let day = top(&all, |r| r.day);
        if let Some(coin) = coin {
            let rest: Vec<&Trade> = all.iter().copied().filter(|r| r.coin != coin).collect();
            stats(
                &mut cells_out,
                c.name,
                &format!("without {coin}"),
                &granted(&rest),
                &days,
            )?;
        }
        if let Some(day) = day {
            let rest: Vec<&Trade> = all.iter().copied().filter(|r| r.day != day).collect();
            stats(
                &mut cells_out,
                c.name,
                &format!("without {}", date(day)),
                &granted(&rest),
                &days,
            )?;
        }
        if c.name != "measured" && c.name != "flat" {
            continue;
        }
        for (name, keep) in SPLITS {
            let of: Vec<&Trade> = all.iter().copied().filter(|r| keep(r)).collect();
            stats(&mut splits, c.name, name, &of, &days)?;
        }
        for h in ["a", "b", "c", "o"] {
            let of: Vec<&Trade> = all.iter().copied().filter(|r| r.how == h).collect();
            stats(&mut splits, c.name, &format!("exit {h}"), &of, &days)?;
        }
        // the same trigger as a taker on Binance itself: the gap pays, or the move
        let there: Vec<Trade> = all
            .iter()
            .filter(|r| r.bn_in.is_finite() && r.bn_out.is_finite())
            .map(|r| Trade {
                net: net(r.dir, r.bn_in, r.bn_out),
                ..(*r).clone()
            })
            .collect();
        let there: Vec<&Trade> = there.iter().collect();
        stats(&mut splits, c.name, "the same on Binance", &there, &days)?;
        for &d in &days {
            let of: Vec<&Trade> = dep.iter().copied().filter(|r| r.day == d).collect();
            stats(&mut by_day, c.name, &date(d), &of, &BTreeSet::from([d]))?;
        }
    }
    for (name, body) in [
        ("look-cells.tsv", &cells_out),
        ("look-splits.tsv", &splits),
        ("look-days.tsv", &by_day),
        ("look-deposit.tsv", &missed),
    ] {
        std::fs::write(a.out.join(name), body)?;
        println!("{name} written");
    }
    println!("exits priced by the model (no print of our side within 1 s): {priceless}");
    Ok(())
}
