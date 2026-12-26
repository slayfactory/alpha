//! Part B, items 6 and 7: how late the last print of the send's ms reached Tokyo (as `feed-lateness.md`), and how old the last change of
//! the book and of the best quotes was at the send. No outcome is read.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::tsv;
use alpha::wickentry::tape::ROOT;
use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::{extend_last_day_to_month, CoinTape};
use anyhow::{Context, Result};

use super::data::{self, Arrival, Quote};
use super::live;
use super::stats;

/// (coin, day) -> (send ms, price): live's sends first, live's moments of every stick second.
type Sends = BTreeMap<(String, i64), [Vec<(i64, i64)>; 2]>;

/// The last print of `(ts - 24, ts]` in the file's order, ms from its exchange ms to its arrival.
pub fn lateness(arrivals: &[Arrival], ts: i64) -> Option<f64> {
    arrivals
        .iter()
        .rfind(|a| a.t <= ts && a.t > ts - 24)
        .map(|a| f64_from_i64(a.loc - a.t * 1_000) / 1_000.0)
}

/// The ms since the last of `changes` (exchange ms, arrival µs) that a machine can have at `ts`: by the exchange's clock, and among
/// those arrived by `arrived`.
pub fn ages(changes: &[(i64, i64)], ts: i64, arrived: Option<i64>) -> (Option<f64>, Option<f64>) {
    let by_clock = changes
        .iter()
        .filter(|c| c.0 <= ts)
        .map(|c| c.0)
        .max()
        .map(|t| f64_from_i64(ts - t));
    let by_arrival = arrived.and_then(|loc| {
        changes
            .iter()
            .filter(|c| c.1 <= loc)
            .map(|c| c.0)
            .max()
            .map(|t| f64_from_i64(loc - t * 1_000) / 1_000.0)
    });
    (by_clock, by_arrival)
}

#[derive(Default)]
struct Rows {
    late: Vec<f64>,
    /// by the exchange's clock, then by arrival: the whole book, the best quotes
    age: [Vec<f64>; 4],
}

impl Rows {
    fn late_row(&self) -> String {
        let v = stats::finite_sorted(self.late.iter().copied());
        let q = |p: f64| stats::quantile(&v, p);
        let over = v.len() - v.partition_point(|x| *x <= 4.0);
        format!(
            "{} | {:.1} | {:.1} | {:.1} | {:.0}",
            v.len(),
            q(0.5),
            q(0.75),
            q(0.9),
            100.0 * alpha::wickwalk::num::f64_from_usize(over)
                / alpha::wickwalk::num::f64_from_usize(v.len())
        )
    }
}

fn crowd(n: usize) -> &'static str {
    match n {
        0..=9 => "1 - 9",
        10..=99 => "10 - 99",
        100..=999 => "100 - 999",
        _ => "1 000 +",
    }
}

fn changes_of(path: &Path) -> Result<Vec<(i64, i64)>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(path)?;
    text.lines()
        .map(|l| {
            let (t, loc) = l.split_once('\t').context("a short depth row")?;
            Ok((t.parse()?, loc.parse()?))
        })
        .collect()
}

pub fn run(
    marks_tsv: &Path,
    orders_tsv: &Path,
    quotes: &Path,
    ticks: Option<&Path>,
    out: &Path,
    days: fn(i64) -> bool,
) -> Result<()> {
    extend_last_day_to_month(1_798_761_600_000);
    let ticks = ticks.map_or_else(|| ROOT.into(), Path::to_path_buf);
    // (coin, send) -> who: live's orders once, then live's moments of every stick
    let mut sends: Sends = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for o in live::orders(orders_tsv, days)? {
        if seen.insert((o.coin.clone(), o.t_send)) {
            let e = sends
                .entry((o.coin.clone(), data::day_of(o.t_send)))
                .or_default();
            // the print that called the order: the price is not asked for, the arrival is that of the send's ms
            e[0].push((o.t_send, 0));
        }
    }
    let (head, lines) = tsv::open(marks_tsv)?;
    let at = tsv::places(&head, ["coin", "kind", "ts", "p"])?;
    for line in lines {
        let line = line?;
        if line.is_empty() {
            continue;
        }
        let [coin, kind, ts, p] = tsv::fields(&line, &at)?;
        let ts: i64 = ts.parse()?;
        if kind == "2" && days(data::day_of(ts)) {
            sends
                .entry((coin.to_string(), data::day_of(ts)))
                .or_default()[1]
                .push((ts, p.parse()?));
        }
    }
    let mut tapes: HashMap<String, CoinTape> = HashMap::new();
    let mut table: BTreeMap<(usize, &'static str), Rows> = BTreeMap::new();
    for ((coin, day), who) in &sends {
        let date = data::date_of(*day)?;
        let load = |ext: &str| quotes.join(format!("{coin}-{date}.{ext}"));
        let arrivals = if load("tr").exists() {
            data::read_arrivals(&load("tr"))?
        } else {
            Vec::new()
        };
        let q: Vec<Quote> = if load("q").exists() {
            data::read_quotes(&load("q"))?
        } else {
            Vec::new()
        };
        let best: Vec<(i64, i64)> = q.iter().map(|x| (x.t / 1_000, x.loc)).collect();
        let depth = changes_of(&load("dp"))?;
        let tape = tapes
            .entry(coin.clone())
            .or_insert_with(|| CoinTape::new(&ticks, coin));
        for (set, sends) in who.iter().enumerate() {
            for &(ts, p) in sends {
                let prints = data::tape(tape, ts - 23, ts + 1);
                let late = lateness(&arrivals, ts);
                // the arrival of the bounce print: by its price for a moment, else the last of the ms
                let arrived = arrivals
                    .iter()
                    .filter(|a| a.t == ts && (p == 0 || a.p == p))
                    .map(|a| a.loc)
                    .next();
                let (bc, ba) = ages(&depth, ts, arrived);
                let (qc, qa) = ages(&best, ts, arrived);
                for class in ["all", crowd(prints.len())] {
                    let r = table.entry((set, class)).or_default();
                    r.late.extend(late);
                    for (slot, v) in r.age.iter_mut().zip([bc, ba, qc, qa]) {
                        slot.extend(v);
                    }
                }
            }
        }
    }
    let names = ["live's sends", "live's moments of all sticks"];
    let mut t = "## Lateness of the last print of the send's ms in Tokyo, ms\n\n| sends | prints in 24 ms | n | half | 75 % | 90 % | of 100 over 4 ms |\n|---|---|---|---|---|---|---|\n".to_string();
    for ((set, class), r) in &table {
        writeln!(
            t,
            "| {} | {class} | {} |",
            names.get(*set).copied().unwrap_or(""),
            r.late_row()
        )?;
    }
    t.push_str("\n## Age of the last change at the send, ms (counts only)\n\n| sends | what | clock | n | half | 90 % |\n|---|---|---|---|---|---|\n");
    for ((set, class), r) in &table {
        if *class != "all" {
            continue;
        }
        for (i, (what, clock)) in [
            ("whole book", "exchange"),
            ("whole book", "Tokyo, arrived"),
            ("best quotes", "exchange"),
            ("best quotes", "Tokyo, arrived"),
        ]
        .iter()
        .enumerate()
        {
            let v = stats::finite_sorted(r.age.get(i).into_iter().flatten().copied());
            writeln!(
                t,
                "| {} | {what} | {clock} | {} | {:.1} | {:.1} |",
                names.get(*set).copied().unwrap_or(""),
                v.len(),
                stats::quantile(&v, 0.5),
                stats::quantile(&v, 0.9)
            )?;
        }
    }
    std::fs::write(out.join("late.md"), t)?;
    Ok(())
}
