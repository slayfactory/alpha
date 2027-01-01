//! The stored 4 ms lots by how late their send's news was heard (the vendor's stamps, where days with them are stored): is
//! there a lateness after which a lot loses. And the lots of the minutes in which many coins send at once.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use alpha::wickwalk::num::f64_from_usize;
use alpha_rows::table::{Lot, Stream, Table};
use anyhow::{ensure, Context, Result};

use super::sends::{days, late_ms, news, DAY_MS};
use super::{pct, quantile, sorted};

/// The lateness classes: from each edge to the next, ms.
pub const EDGES: [f64; 6] = [0.0, 4.0, 5.0, 8.0, 16.0, f64::INFINITY];
/// A minute with sends of this many coins and more.
const BUSY: [usize; 3] = [3, 5, 10];
/// The grids of the tables: every sum is a quarter of theirs.
const GRIDS: f64 = 4.0;

/// The lot's $ at its stored size, capped as the table's own.
fn usd(l: &Lot) -> (f64, f64) {
    let size = l.base();
    (l.pieces(size, false).iter().map(|p| p.pnl).sum(), size)
}

#[derive(Default)]
struct Sum {
    n: usize,
    won: usize,
    usd: f64,
    out: f64,
    bps: Vec<f64>,
}

impl Sum {
    fn take(&mut self, l: &Lot) {
        let (pnl, size) = usd(l);
        self.n += 1;
        self.won += usize::from(pnl > 0.0);
        self.usd += pnl;
        self.out += size;
        self.bps.push(1e4 * pnl / size);
    }

    fn print(self, name: &str) {
        println!(
            "{name}\tlots {:.1}\t$ {:.1}\tof each $ sent, bps {:.1}\tlot's bps half {:.1}\twon {:.0}%",
            f64_from_usize(self.n) / GRIDS,
            self.usd / GRIDS,
            1e4 * self.usd / self.out,
            quantile(&sorted(self.bps), 0.5),
            pct(self.won, self.n),
        );
    }
}

pub fn class(late: f64) -> usize {
    EDGES
        .windows(2)
        .position(|w| matches!(w, [a, b] if late >= *a && late < *b))
        .unwrap_or(0)
}

/// The minutes in which sends of `k` coins and more were made, by these lots.
pub fn busy<'l>(lots: impl Iterator<Item = &'l Lot>, k: usize) -> HashSet<i64> {
    let mut by: HashMap<i64, HashSet<&str>> = HashMap::new();
    for l in lots {
        by.entry(l.send.div_euclid(60_000))
            .or_default()
            .insert(l.coin.as_str());
    }
    by.into_iter()
        .filter(|x| x.1.len() >= k)
        .map(|x| x.0)
        .collect()
}

fn streams(l: &Lot) -> &'static str {
    match l.stream {
        Stream::V4 => "version 4",
        Stream::S | Stream::C => "sticks",
    }
}

pub fn run(dir: &Path, paths: &[PathBuf]) -> Result<()> {
    ensure!(!paths.is_empty(), "no tables");
    let mut lots: Vec<Lot> = Vec::new();
    for p in paths {
        let t = Table::read(p)?;
        ensure!(t.flight == 4, "{}: not a 4 ms table", p.display());
        // sticks of the candidates only: the order that lives longer than C's 40 ms is no lot of it
        lots.extend(
            t.lots
                .into_iter()
                .filter(|l| l.stream == Stream::V4 || l.wait() <= 40),
        );
    }
    let mut by_day: BTreeMap<i64, Vec<i64>> = BTreeMap::new();
    for l in &lots {
        by_day
            .entry(l.send.div_euclid(DAY_MS))
            .or_default()
            .push(l.send);
    }
    for v in by_day.values_mut() {
        v.sort_unstable();
    }
    let tapes = days(dir, &by_day).context("the days")?;
    let mut sums: BTreeMap<(&str, usize), Sum> = BTreeMap::new();
    let mut heard: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for l in &lots {
        let Some(day) = tapes.get(&l.send.div_euclid(DAY_MS)) else {
            continue;
        };
        let count = heard.entry(streams(l)).or_default();
        count.0 += 1;
        let Some(own) = day.get(&l.coin).and_then(|t| news(t, l.send)) else {
            continue;
        };
        count.1 += 1;
        sums.entry((streams(l), class(late_ms(own))))
            .or_default()
            .take(l);
    }
    println!(
        "lots by the news' lateness at their send, days with arrival stamps {} (sums are a quarter of the four grids)",
        tapes.len()
    );
    for (name, (on_days, with)) in &heard {
        println!("{name}\tlots on those days {on_days}\twith the coin's day stored {with}");
    }
    for ((name, c), sum) in sums {
        let (a, b) = (EDGES.get(c), EDGES.get(c + 1));
        if let (Some(a), Some(b)) = (a, b) {
            sum.print(&format!("{name}\t{a} - {b} ms"));
        }
    }
    println!("the lots of the busy minutes, every table given");
    let mut all = Sum::default();
    for l in &lots {
        all.take(l);
    }
    all.print("all lots");
    for k in BUSY {
        let minutes = busy(lots.iter(), k);
        let mut here = Sum::default();
        for l in lots
            .iter()
            .filter(|l| minutes.contains(&l.send.div_euclid(60_000)))
        {
            here.take(l);
        }
        here.print(&format!(
            "sends of {k}+ coins in the minute ({} minutes)",
            minutes.len()
        ));
    }
    Ok(())
}
