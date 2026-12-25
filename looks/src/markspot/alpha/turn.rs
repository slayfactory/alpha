//! Who turns first in a blow (open half only) and the counts over our lots. Way of a source = its price against its own last one before the blow's
//! first moving print (a lot: before 60 s before the send), signed the blow's way, in shares of the futures' way at the first print 5 % away (a lot:
//! at the send). «Nobody traded» and «traded, did not go» are two cells. No money of any lot is read.

use super::mark::alpha_tape;
use super::{
    fut_prints, is_open, last_at, lots as read_lots, parts, plan, require_open, traded, Part,
};
use crate::markspot::read::{self, Series};
use crate::markspot::{mark_rows, Args, FUT, HOUR_MS};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};

const AFTER: [i64; 8] = [0, 100, 250, 500, 1_000, 2_000, 5_000, 10_000];
const BLOW: f64 = 0.05;

/// A blow of `marks25.tsv` on a coin with an Alpha part, to 18 December.
pub struct Blow {
    pub coin: String,
    /// the blow's way, +1 up
    pub dir: f64,
    pub t0: i64,
    /// the price before it
    pub from: f64,
}

impl Blow {
    /// The first futures print 5 % and more from `from` the blow's way: (ms, way there).
    pub fn first_beyond(&self) -> Option<(i64, f64)> {
        let (t, p) = fut_prints(&self.coin, self.t0, self.t0 + 120_000);
        first_beyond(&t, &p, self.from * 1e8, self.dir)
    }
}

/// The first print 5 % and more from `from` the way `dir`.
pub fn first_beyond(t: &[i64], p: &[f64], from: f64, dir: f64) -> Option<(i64, f64)> {
    t.iter()
        .zip(p)
        .map(|(&t, &p)| (t, dir * (p / from - 1.0)))
        .find(|x| x.1 >= BLOW - 1e-9)
}

pub fn blows(a: &Args, coins: &BTreeMap<String, Part>) -> Result<Vec<Blow>> {
    let text = std::fs::read_to_string(&a.blows)?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().context("empty")?.split('\t').collect();
    let col = |n: &str| head.iter().position(|x| *x == n).context(n.to_string());
    let (cs, cd, ct, cr, ce, cst) = (
        col("coin")?,
        col("sd")?,
        col("t0")?,
        col("ref")?,
        col("ext")?,
        col("status")?,
    );
    let mut out = Vec::new();
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        if f[cst] != "ok" || !coins.contains_key(f[cs]) {
            continue;
        }
        let (from, ext): (f64, f64) = (f[cr].parse()?, f[ce].parse()?);
        let t0: i64 = f[ct].parse()?;
        if (ext / from - 1.0).abs() < BLOW || !(super::OCT1_MS..super::LAST_MS).contains(&t0) {
            continue;
        }
        let sd: f64 = f[cd].parse()?;
        out.push(Blow {
            coin: f[cs].to_string(),
            dir: -sd.signum(),
            t0,
            from,
        });
    }
    out.sort_by(|a, b| a.coin.cmp(&b.coin).then(a.t0.cmp(&b.t0)));
    Ok(out)
}

/// The sources of one coin: (venue, weight, tape, hours).
struct Sources {
    list: Vec<(String, Series, BTreeSet<i64>)>,
}

fn sources(a: &Args, part: &Part, plan: &super::Plan, hours: &[i64]) -> Sources {
    let mut list = Vec::new();
    let rows = mark_rows(a, &part.coin);
    let (px, had) = alpha_tape(a, part, &rows);
    if let Some(px) = px {
        list.push((super::ALPHA.to_string(), px, had));
    }
    if let Some(src) = plan.sources.get(&part.coin) {
        let spot: Vec<_> = src.iter().filter(|s| s.venue != FUT).cloned().collect();
        let notes = Default::default();
        for s in read::load(a, &part.coin, &spot, hours, &rows, &notes) {
            // a cross pair is a second tape of its venue: the main pair alone speaks here
            if !s.cross {
                list.push((s.venue, s.px, s.had));
            }
        }
    }
    Sources { list }
}

#[derive(Default, Clone)]
struct Cell {
    /// blows with the source on tape and a price before the blow
    n: usize,
    silent: usize,
    share: Vec<f32>,
}

impl Cell {
    fn line(&self) -> String {
        let mut v = self.share.clone();
        v.sort_by(f32::total_cmp);
        let q = |p: f64| {
            v.get(((v.len().max(1) - 1) as f64 * p) as usize)
                .copied()
                .unwrap_or(f32::NAN)
        };
        let part = |f: &dyn Fn(f32) -> bool| {
            100.0 * v.iter().filter(|x| f(**x)).count() as f64 / v.len().max(1) as f64
        };
        format!(
            "{}\t{:.1}\t{}\t{:.2}\t{:.2}\t{:.2}\t{:.1}\t{:.1}",
            self.n,
            100.0 * self.silent as f64 / self.n.max(1) as f64,
            v.len(),
            q(0.25),
            q(0.5),
            q(0.75),
            part(&|x| x < 1.0 / 3.0),
            part(&|x| x >= 2.0 / 3.0)
        )
    }
}

const HEAD: &str = "blows on tape\tnobody traded since the blow began, of 100\ttraded\tshare of the futures' way p25\tp50\tp75\ttraded and under 1/3, of 100\t2/3 and more";

pub fn run(a: &Args) -> Result<()> {
    let coins = parts(a)?;
    let plan = plan(a)?;
    let all: Vec<Blow> = blows(a, &coins)?
        .into_iter()
        .filter(|b| is_open(b.t0))
        .collect();
    // (venue, τ) -> cell; the second map: the same on blows where Alpha is on tape, so that venues are compared on one set
    let mut cells: BTreeMap<(String, usize), Cell> = Default::default();
    let mut same: BTreeMap<(String, usize), Cell> = Default::default();
    let (mut read_n, mut no_print) = (0usize, 0usize);
    let mut cache: Option<(String, Sources)> = None;
    for b in &all {
        require_open(b.t0)?;
        let part = &coins[&b.coin];
        if cache.as_ref().is_none_or(|c| c.0 != b.coin) {
            let hours: Vec<i64> = all
                .iter()
                .filter(|x| x.coin == b.coin)
                .map(|x| x.t0.div_euclid(HOUR_MS))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            cache = Some((b.coin.clone(), sources(a, part, &plan, &hours)));
        }
        let Some((_, src)) = &cache else { continue };
        let (ft, fp) = fut_prints(&b.coin, b.t0 - 1_000, b.t0 + 140_000);
        let from_t0 = ft.partition_point(|&t| t < b.t0);
        let Some((first, way)) = first_beyond(&ft[from_t0..], &fp[from_t0..], b.from * 1e8, b.dir)
        else {
            no_print += 1;
            continue;
        };
        read_n += 1;
        let futures: Series = ft.iter().copied().zip(fp.iter().copied()).collect();
        let h = b.t0.div_euclid(HOUR_MS);
        let with_alpha = src
            .list
            .iter()
            .any(|x| x.0 == super::ALPHA && x.2.contains(&h));
        for (k, &after) in AFTER.iter().enumerate() {
            let t = first + after;
            let tapes = std::iter::once((FUT, &futures)).chain(
                src.list
                    .iter()
                    .filter(|x| x.2.contains(&h))
                    .map(|x| (x.0.as_str(), &x.1)),
            );
            for (venue, px) in tapes {
                // the futures' way starts from the blow's own price before it
                let start = if venue == FUT {
                    b.from * 1e8
                } else {
                    // Alpha's tape holds the trade before each window; another venue's holds chosen hours only
                    let fresh_enough = |x: &(f64, i64)| venue == super::ALPHA || x.1 <= 600_000;
                    let Some((p, _)) = last_at(px, b.t0 - 1).filter(fresh_enough) else {
                        continue;
                    };
                    p
                };
                let spoke = traded(px, b.t0 - 1, t);
                let share = last_at(px, t).map(|x| b.dir * (x.0 / start - 1.0) / way);
                let put = |m: &mut BTreeMap<(String, usize), Cell>| {
                    let c = m.entry((venue.to_string(), k)).or_default();
                    c.n += 1;
                    match share {
                        Some(s) if spoke => c.share.push(s as f32),
                        _ => c.silent += 1,
                    }
                };
                put(&mut cells);
                if with_alpha {
                    put(&mut same);
                }
            }
        }
    }
    let mut s = format!(
        "blows of 5 % + on coins with a part, open half: {}, read {read_n}, no print 5 % away {no_print}\n",
        all.len()
    );
    for (title, m) in [
        ("every blow where the source is on tape", &cells),
        ("only blows with Alpha on tape", &same),
    ] {
        s.push_str(&format!(
            "{title}\nsource\tms after the first print 5 % away\t{HEAD}\n"
        ));
        for ((venue, k), c) in m {
            s.push_str(&format!("{venue}\t{}\t{}\n", AFTER[*k], c.line()));
        }
    }
    super::write(a, "turn.txt", &s)
}

/// One book's counts and the coin-days of its lots with a fresh Alpha under a third.
type Counted = ([usize; 9], BTreeSet<(String, i64)>);

/// Counts over our lots, the open half: how many with Alpha heard in the 5 s before the send, how many of those with Alpha under a third of the
/// futures' way of the last minute.
pub fn lots(a: &Args) -> Result<()> {
    let coins = parts(a)?;
    let mut all = read_lots(a)?;
    all.sort_by(|a, b| a.coin.cmp(&b.coin).then(a.send.cmp(&b.send)));
    let mut s = String::from("book\tlots (open half)\ton coins with an Alpha part\twith an Alpha hour\tAlpha traded in the last 5 s\tfutures' way of 60 s under 1 %\tfresh, way 1 % +\tof them Alpha under 1/3 of the futures' way\tof them Alpha 2/3 and more\tnot fresh, way 1 % +\n");
    let mut cache: Option<(String, Option<Series>, BTreeSet<i64>)> = None;
    let mut counts: BTreeMap<&str, Counted> = Default::default();
    for l in &all {
        if !is_open(l.send) || l.send >= super::LAST_MS {
            continue;
        }
        require_open(l.send)?;
        let (c, coin_days) = counts.entry(l.book).or_default();
        c[0] += 1;
        let Some(part) = coins.get(&l.coin) else {
            continue;
        };
        c[1] += 1;
        if cache.as_ref().is_none_or(|x| x.0 != l.coin) {
            let rows = mark_rows(a, &l.coin);
            let (px, had) = alpha_tape(a, part, &rows);
            // a coin without mark rows: the unit is the multiple of the part
            let px = px.or_else(|| {
                rows.is_empty().then(|| {
                    read::tape(a, super::ALPHA, &part.vsym)
                        .0
                        .iter()
                        .map(|x| (x.0, x.1 * part.mult * 1e8))
                        .collect()
                })
            });
            cache = Some((l.coin.clone(), px, had));
        }
        let Some((_, Some(px), had)) = &cache else {
            continue;
        };
        let hours = [(l.send - 60_000), l.send].map(|t| t.div_euclid(HOUR_MS));
        if !hours.iter().all(|h| had.contains(h)) {
            continue;
        }
        c[2] += 1;
        let fresh = traded(px, l.send - 5_000, l.send);
        c[3] += usize::from(fresh);
        let (ft, fp) = fut_prints(&l.coin, l.send - 180_000, l.send + 1);
        let fut: Series = ft.iter().copied().zip(fp.iter().copied()).collect();
        let (Some(f0), Some(f1)) = (last_at(&fut, l.send - 60_000), last_at(&fut, l.send)) else {
            c[4] += 1;
            continue;
        };
        let way = f1.0 / f0.0 - 1.0;
        if way.abs() < 0.01 {
            c[4] += 1;
            continue;
        }
        if !fresh {
            c[8] += 1;
            continue;
        }
        let (Some(a0), Some(a1)) = (last_at(px, l.send - 60_000), last_at(px, l.send)) else {
            continue;
        };
        c[5] += 1;
        let share = (a1.0 / a0.0 - 1.0) / way;
        c[6] += usize::from(share < 1.0 / 3.0);
        c[7] += usize::from(share >= 2.0 / 3.0);
        if share < 1.0 / 3.0 {
            coin_days.insert((l.coin.clone(), l.send.div_euclid(crate::markspot::DAY_MS)));
        }
    }
    let mut under = String::new();
    for (book, (c, days)) in &counts {
        s.push_str(&format!(
            "{book}\t{}\n",
            c.map(|x| x.to_string()).join("\t")
        ));
        under.push_str(&format!(
            "{book}: fresh and under 1/3 in {} coin-days\n",
            days.len()
        ));
    }
    s.push_str(&under);
    super::write(a, "lots.txt", &s)
}
