//! TK-1127 / H-579 (`alpha-look bybit-close`): the last minutes of a contract Bybit takes off, against the index average it
//! settles at. Seen days only (parked after item 1); files by `tools/p42/tk1127/bybit_close_fetch.sh`.

use crate::notices::utc;
use alpha::wickwalk::num::{f64_from_i64, f64_from_usize};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const SEC: i64 = 1_000;
const MIN: i64 = 60_000;
/// $ of one taker order
const ORDER: f64 = 500.0;
/// taker fee, at the entry and at the settlement
const FEE: f64 = 0.000_55;

#[derive(clap::Args)]
pub struct Args {
    /// `symbol <TAB> T_utc` of the seen contracts
    #[arg(long)]
    pub list: PathBuf,
    /// the fetched files
    #[arg(long)]
    pub files: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
}

struct Print {
    t: i64,
    p: f64,
    q: f64,
    buy: bool,
    /// filled against a retail-only order: an API taker cannot reach it
    rpi: bool,
}

struct Contract {
    sym: String,
    end: i64,
    tape: Vec<Print>,
    /// minute start -> close of the index
    index: BTreeMap<i64, f64>,
}

#[derive(Clone, Copy)]
struct Entry {
    at: i64,
    side: f64,
    gap: f64,
    fill: f64,
    usd_in: f64,
    pnl: f64,
    /// taker notional of our side in the 30 s after the signal
    printed: f64,
    mfe: f64,
    mae: f64,
}

fn load(files: &Path, sym: &str, end: i64) -> Result<Contract> {
    let path = files.join(format!("{sym}.tape.csv"));
    let text = std::fs::read_to_string(&path).with_context(|| path.display().to_string())?;
    let mut tape = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split(',').collect();
        let [t, _, side, q, p, ..] = f.as_slice() else {
            anyhow::bail!("{sym}: a short line");
        };
        let (s, frac) = t.split_once('.').unwrap_or((t, ""));
        let ms: i64 = format!("{frac:0<3}")
            .chars()
            .take(3)
            .collect::<String>()
            .parse()?;
        tape.push(Print {
            t: s.parse::<i64>()? * SEC + ms,
            p: p.parse()?,
            q: q.parse()?,
            buy: *side == "Buy",
            rpi: f.get(10).is_some_and(|x| x.trim() == "1"),
        });
    }
    tape.sort_by_key(|p| p.t);
    let path = files.join(format!("{sym}.index.json"));
    let json: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(&path).with_context(|| path.display().to_string())?,
    )?;
    let rows = json
        .pointer("/result/list")
        .and_then(serde_json::Value::as_array)
        .context("index list")?;
    let mut index = BTreeMap::new();
    for r in rows {
        let at = |i: usize| {
            r.get(i)
                .and_then(serde_json::Value::as_str)
                .context("index field")
        };
        index.insert(at(0)?.parse()?, at(4)?.parse()?);
    }
    Ok(Contract {
        sym: sym.into(),
        end,
        tape,
        index,
    })
}

/// The mean close of the 30 minutes before `end`; all 30 or nothing.
fn average(c: &Contract) -> Option<f64> {
    let v: Vec<f64> = c
        .index
        .range(c.end - 30 * MIN..c.end)
        .map(|x| *x.1)
        .collect();
    (v.len() == 30).then(|| v.iter().sum::<f64>() / 30.0)
}

/// At the moment `at`: the closed minutes of the average, the rest at the last closed index.
fn expected(c: &Contract, at: i64) -> Option<f64> {
    let last = *c.index.range(..=at - MIN).next_back()?.1;
    let known: Vec<f64> = c
        .index
        .range(c.end - 30 * MIN..c.end)
        .filter(|x| x.0 + MIN <= at)
        .map(|x| *x.1)
        .collect();
    let rest = 30.0 - f64_from_usize(known.len());
    Some((known.iter().sum::<f64>() + rest * last) / 30.0)
}

/// The signal at `at`: the side and the gap, from the last print of the side opposite to ours.
fn signal(c: &Contract, at: i64, rpi_too: bool) -> Option<(f64, f64)> {
    let f = expected(c, at)?;
    let upto = c.tape.partition_point(|p| p.t <= at);
    let past = c.tape.get(..upto)?;
    let last = |buy: bool| {
        past.iter()
            .rev()
            .find(|p| p.buy == buy && (rpi_too || !p.rpi))
            .map(|p| p.p)
    };
    let long = last(false).map(|p| (1.0, f / p - 1.0));
    let short = last(true).map(|p| (-1.0, p / f - 1.0));
    [long, short]
        .into_iter()
        .flatten()
        .max_by(|a, b| a.1.total_cmp(&b.1))
}

/// A taker order of `ORDER` $ walking the printed volume of our side from `at + 1 s`, settled at the average.
fn fill(c: &Contract, at: i64, side: f64, gap: f64, rpi_too: bool) -> Option<Entry> {
    let settle = average(c)?;
    let buy = side > 0.0;
    let ours = |p: &&Print| p.buy == buy && (rpi_too || !p.rpi);
    let from = c.tape.partition_point(|p| p.t < at + SEC);
    let (mut usd, mut qty, mut done) = (0.0, 0.0, at);
    for p in c
        .tape
        .get(from..)?
        .iter()
        .take_while(|p| p.t < c.end)
        .filter(ours)
    {
        let take = (p.q * p.p).min(ORDER - usd);
        usd += take;
        qty += take / p.p;
        done = p.t;
        if usd >= ORDER - 1e-9 {
            break;
        }
    }
    if qty <= 0.0 {
        return None;
    }
    let price = usd / qty;
    let after = c
        .tape
        .iter()
        .filter(|p| p.t > done && p.t < c.end)
        .map(|p| side * (p.p / price - 1.0));
    let (mfe, mae) = after.fold((0.0_f64, 0.0_f64), |(a, b), x| (a.max(x), b.min(x)));
    let printed = c
        .tape
        .iter()
        .filter(ours)
        .filter(|p| p.t > at && p.t <= at + 30 * SEC)
        .map(|p| p.p * p.q)
        .sum();
    let pnl = side * qty * (settle - price) - FEE * usd - FEE * qty * settle;
    Some(Entry {
        at,
        side,
        gap,
        fill: price,
        usd_in: usd,
        pnl,
        printed,
        mfe,
        mae,
    })
}

/// Every 10 s from `T - window` to `T - 10 s`: the first signal of the contract, or the first of every minute.
fn entries(c: &Contract, gap: f64, window: i64, each_minute: bool, rpi_too: bool) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    let mut minutes = BTreeSet::new();
    let mut at = c.end - window * MIN;
    while at <= c.end - 10 * SEC {
        let minute = (c.end - at - 1) / MIN;
        if !minutes.contains(&minute) {
            if let Some((side, g)) = signal(c, at, rpi_too).filter(|x| x.1 >= gap) {
                if let Some(e) = fill(c, at, side, g, rpi_too) {
                    out.push(e);
                    minutes.insert(minute);
                    if !each_minute {
                        break;
                    }
                }
            }
        }
        at += 10 * SEC;
    }
    out
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

const ROW_HEAD: &str = "gap_pct\tlast_min\tentries_per\tentries\tcontracts\tcontracts_above\thours\thours_above\tsum_usd\tworst_contract_usd\tusd_per_hour\twin_pct_of_entries\tprinted_30s_med_usd\tprinted_30s_min_usd\tsum_usd_without_best_hour\n";

fn row(all: &[Contract], gap: f64, window: i64, each_minute: bool, rpi_too: bool) -> String {
    let mut by_hour: BTreeMap<i64, f64> = BTreeMap::new();
    let mut by_coin: Vec<f64> = Vec::new();
    let mut list = Vec::new();
    for c in all {
        let e = entries(c, gap, window, each_minute, rpi_too);
        if e.is_empty() {
            continue;
        }
        let sum: f64 = e.iter().map(|x| x.pnl).sum();
        by_coin.push(sum);
        *by_hour.entry(c.end).or_default() += sum;
        list.extend(e);
    }
    let sum: f64 = by_coin.iter().sum();
    let worst = by_coin.iter().copied().fold(0.0_f64, f64::min);
    let best_hour = by_hour.values().copied().fold(0.0_f64, f64::max);
    let above = |v: &mut dyn Iterator<Item = f64>| v.filter(|x| *x > 0.0).count();
    let hours = by_hour.len();
    format!(
        "{}\t{window}\t{}\t{}\t{}\t{}\t{hours}\t{}\t{sum:+.1}\t{worst:+.1}\t{:+.1}\t{:.0}\t{:.0}\t{:.0}\t{:+.1}\n",
        gap * 100.0,
        if each_minute { "minute" } else { "contract" },
        list.len(),
        by_coin.len(),
        above(&mut by_coin.iter().copied()),
        above(&mut by_hour.values().copied()),
        sum / f64_from_usize(hours.max(1)),
        100.0 * f64_from_usize(above(&mut list.iter().map(|e| e.pnl))) / f64_from_usize(list.len().max(1)),
        median(list.iter().map(|e| e.printed).collect()),
        list.iter().map(|e| e.printed).fold(f64::INFINITY, f64::min),
        sum - best_hour,
    )
}

pub fn run(a: &Args) -> Result<String> {
    std::fs::create_dir_all(&a.out)?;
    let list = std::fs::read_to_string(&a.list).with_context(|| a.list.display().to_string())?;
    let mut all = Vec::new();
    let mut cover = String::from("coin\tT_utc\tprints\trpi_prints\tlast_print_before_T_s\tprints_after_T\tindex_minutes_of_30\tavg_index\n");
    for line in list.lines().filter(|l| !l.is_empty()) {
        let (sym, t) = line.split_once('\t').context("symbol, T")?;
        let end = chrono::NaiveDateTime::parse_from_str(t.trim(), "%Y-%m-%dT%H:%M")?
            .and_utc()
            .timestamp_millis();
        // the days the brief allows: 1.10 - 18.12.2026
        anyhow::ensure!(
            ("2026-10-01".."2026-12-19").contains(&t.get(..10).unwrap_or_default()),
            "{sym}: {t} is closed"
        );
        let c = load(&a.files, sym, end)?;
        let last = c
            .tape
            .iter()
            .rfind(|p| p.t < end)
            .map_or(-1, |p| (end - p.t) / SEC);
        let _ = writeln!(
            cover,
            "{sym}\t{t}\t{}\t{}\t{last}\t{}\t{}\t{}",
            c.tape.len(),
            c.tape.iter().filter(|p| p.rpi).count(),
            c.tape.iter().filter(|p| p.t >= end).count(),
            c.index.range(end - 30 * MIN..end).count(),
            average(&c).map_or_else(|| "-".into(), |x| format!("{x:.8}")),
        );
        all.push(c);
    }
    let mut rows = String::from(ROW_HEAD);
    for each_minute in [false, true] {
        for gap in [0.01, 0.015, 0.02, 0.03] {
            for window in [10, 5, 3, 1] {
                rows.push_str(&row(&all, gap, window, each_minute, true));
            }
        }
    }
    let mut no_rpi = String::from(ROW_HEAD);
    for gap in [0.01, 0.015, 0.02, 0.03] {
        no_rpi.push_str(&row(&all, gap, 5, false, false));
    }
    let mut named = String::from("coin\tT_utc\tsec_before_T\tside\tgap_pct\tfill\tsettle_avg\tusd_in\tnet_pct\tmfe_pct\tmae_pct\tprinted_30s_usd\tnet_usd\n");
    for c in &all {
        for e in entries(c, 0.01, 5, false, true) {
            let _ = writeln!(
                named,
                "{}\t{}\t{}\t{}\t{:.2}\t{}\t{:.8}\t{:.0}\t{:+.2}\t{:+.2}\t{:+.2}\t{:.0}\t{:+.2}",
                c.sym,
                utc(c.end),
                f64_from_i64((c.end - e.at) / SEC),
                if e.side > 0.0 { "long" } else { "short" },
                e.gap * 100.0,
                e.fill,
                average(c).unwrap_or_default(),
                e.usd_in,
                100.0 * e.pnl / e.usd_in,
                e.mfe * 100.0,
                e.mae * 100.0,
                e.printed,
                e.pnl,
            );
        }
    }
    for (name, text) in [
        ("cover.tsv", &cover),
        ("rows.tsv", &rows),
        ("rows-no-rpi.tsv", &no_rpi),
        ("named.tsv", &named),
    ] {
        std::fs::write(a.out.join(name), text)?;
    }
    Ok(format!("{} contracts\n{rows}\nwithout RPI prints (window 5, one per contract)\n{no_rpi}\nnamed (gap 1 %, last 5 min)\n{named}", all.len()))
}
