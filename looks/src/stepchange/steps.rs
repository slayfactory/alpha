//! The steps of a range: every coin's known days, the changes between them, the false ones named, the moment from the prints.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use alpha::wickentry::book::tsv;
use alpha::wickentry::tape::{CoinTape, DAY_MS};
use anyhow::{Context, Result};

use super::moment::moment;

/// The share of the price under which a step is fine (the live rule's filter).
const FINE: f64 = 0.000_1;

pub fn price(e8: i64) -> f64 {
    f64::from(u32::try_from(e8).unwrap_or(u32::MAX)) / 1e8
}

/// A step under 0.01 % of the price; an unknown step (0) is not.
pub fn fine(step_e8: i64, p: f64) -> bool {
    step_e8 > 0 && price(step_e8) / p < FINE
}

fn power_of_ten(mut e8: i64) -> bool {
    if e8 <= 0 {
        return false;
    }
    while e8 % 10 == 0 {
        e8 /= 10;
    }
    e8 == 1
}

/// `coin -> day -> own step x 1e8` of `list/days.tsv`, every day with a row (0 = no step).
pub type Own = BTreeMap<String, BTreeMap<i64, i64>>;

pub fn own_days(path: &Path) -> Result<Own> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["sym", "day", "step_e8"])?;
    let mut out = Own::new();
    for line in lines {
        let line = line?;
        let [sym, day, step] = tsv::fields(&line, &at)?;
        out.entry(sym.to_string())
            .or_default()
            .insert(tsv::parse(day)?, tsv::parse(step)?);
    }
    Ok(out)
}

/// The step the study judged a day by (`ctx-db/*/ticks.tsv`: the day before's).
pub fn study(ctx: &Path) -> Result<HashMap<(String, i64), f64>> {
    let mut out = HashMap::new();
    for block in std::fs::read_dir(ctx).with_context(|| ctx.display().to_string())? {
        let path = block?.path().join("ticks.tsv");
        let text = std::fs::read_to_string(&path).with_context(|| path.display().to_string())?;
        for line in text.lines() {
            let mut f = line.split('\t');
            let (Some(c), Some(d), Some(s)) = (f.next(), f.next(), f.next()) else {
                anyhow::bail!("{}: not `coin day step`: {line}", path.display());
            };
            out.insert((c.to_string(), tsv::parse(d)?), tsv::parse(s)?);
        }
    }
    Ok(out)
}

#[derive(Clone, Debug)]
pub struct Change {
    pub coin: String,
    /// the last day of the old step and the first of the new
    pub day_old: i64,
    pub day_new: i64,
    pub old: i64,
    pub new: i64,
    /// empty = a real change
    pub refused: &'static str,
    /// the first print of the new step, ms, and its price
    pub at: i64,
    pub price: f64,
    pub off_before: f64,
    pub off_after: f64,
}

impl Change {
    pub fn coarser(&self) -> bool {
        self.new > self.old
    }
    /// The change carries the coin across 0.01 % at its own price: `Some(true)` = out of the list.
    pub fn crossed(&self) -> Option<bool> {
        let (a, b) = (fine(self.old, self.price), fine(self.new, self.price));
        (a != b).then_some(a)
    }
}

/// Runs of one step over a coin's known days: (step, first day, last day, known days).
fn runs(days: &BTreeMap<i64, i64>) -> Vec<(i64, i64, i64, usize)> {
    let mut out: Vec<(i64, i64, i64, usize)> = Vec::new();
    for (&d, &s) in days.iter().filter(|x| power_of_ten(*x.1)) {
        match out.last_mut() {
            Some(r) if r.0 == s => (r.2, r.3) = (d, r.3 + 1),
            _ => out.push((s, d, d, 1)),
        }
    }
    out
}

/// The candidate changes of one coin and why a candidate is none; `last` = the range's last day.
fn candidates(coin: &str, days: &BTreeMap<i64, i64>, last: i64) -> Vec<Change> {
    let all = runs(days);
    let ends = days.keys().next_back().copied().unwrap_or(last);
    let change = |a: (i64, i64, i64, usize), b: (i64, i64, i64, usize), refused| Change {
        coin: coin.to_string(),
        day_old: a.2,
        day_new: b.1,
        old: a.0,
        new: b.0,
        refused,
        at: 0,
        price: 0.0,
        off_before: 0.0,
        off_after: 0.0,
    };
    let mut out = Vec::new();
    let mut kept: Option<(i64, i64, i64, usize)> = None;
    let mut i = 0;
    while let Some(&run) = all.get(i) {
        let Some(before) = kept else {
            kept = Some(run);
            i += 1;
            continue;
        };
        if run.0 == before.0 {
            kept = Some((before.0, before.1, run.2, before.3 + run.3));
        } else if run.3 <= 2 && all.get(i + 1).is_some_and(|n| n.0 == before.0) {
            out.push(change(before, run, "blip: back within two days"));
        } else if run.3 == 1 && i + 1 == all.len() && run.2 == ends && ends < last {
            out.push(change(before, run, "settlement: the coin's last day"));
        } else {
            out.push(change(before, run, ""));
            kept = Some(run);
        }
        i += 1;
    }
    out
}

/// Every candidate change of the range with its moment; `hi` = the last day the tape may be read.
pub fn changes(own: &Own, tape: &Path, last: i64, threads: usize) -> Result<Vec<Change>> {
    let coins: Vec<(&String, Vec<Change>)> = own
        .iter()
        .map(|(c, days)| (c, candidates(c, days, last)))
        .filter(|x| !x.1.is_empty())
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut out: Vec<Change> = std::thread::scope(|s| {
        let work: Vec<_> = (0..threads.max(1))
            .map(|_| {
                s.spawn(|| {
                    let mut done = Vec::new();
                    loop {
                        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some((coin, list)) = coins.get(k) else {
                            break done;
                        };
                        let mut tape = CoinTape::with_last_day(tape, coin, last);
                        for c in list {
                            done.push(dated(c.clone(), &mut tape));
                        }
                    }
                })
            })
            .collect();
        work.into_iter()
            .flat_map(|w| w.join().unwrap_or_default())
            .collect()
    });
    out.sort_by(|a, b| (&a.coin, a.day_new).cmp(&(&b.coin, b.day_new)));
    Ok(out)
}

fn dated(mut c: Change, tape: &mut CoinTape) -> Change {
    let mut prints = Vec::new();
    for d in c.day_old..=c.day_new {
        let sl = tape.slice(d * DAY_MS, (d + 1) * DAY_MS, d * DAY_MS);
        if sl.ok {
            prints.extend(sl.t.iter().copied().zip(sl.pe8.iter().copied()));
        }
    }
    match moment(&prints, c.old, c.new) {
        Some(m) => {
            c.at = m.at;
            c.price = prints.get(m.first).map_or(0.0, |p| price(p.1));
            (c.off_before, c.off_after) = (m.before, m.after);
        }
        None if c.refused.is_empty() => c.refused = "mixed days: no jump in the prints",
        None => {}
    }
    c
}

/// The real changes of one coin, in time order, over its first known step.
#[derive(Default, Clone)]
pub struct Line<'a> {
    pub first: i64,
    pub changes: Vec<&'a Change>,
}

impl Line<'_> {
    /// The step in force at `t`.
    pub fn at(&self, t: i64) -> i64 {
        self.changes
            .iter()
            .take_while(|c| c.at <= t)
            .last()
            .map_or(self.first, |c| c.new)
    }
    /// The step K judges by at `t`: the one before the coarsening (the first of coarsenings in a row), else the step in force.
    pub fn kept(&self, t: i64) -> i64 {
        let mut before = None;
        for c in self.changes.iter().take_while(|c| c.at <= t) {
            before = c.coarser().then(|| before.unwrap_or(c.old));
        }
        before.unwrap_or_else(|| self.at(t))
    }
}

/// (the step K judges by, the step of the last known day) on the days before `day` alone: nothing later is looked at.
pub fn evening(days: &BTreeMap<i64, i64>, day: i64) -> (i64, i64) {
    let (mut before, mut now) = (None, 0);
    for (_, &s) in days.range(..day).filter(|x| power_of_ten(*x.1)) {
        if s == now {
            continue;
        }
        if now > 0 {
            before = (s > now).then(|| before.unwrap_or(now));
        }
        now = s;
    }
    (before.unwrap_or(now), now)
}

pub fn lines<'a>(own: &Own, changes: &'a [Change]) -> HashMap<String, Line<'a>> {
    own.iter()
        .map(|(coin, days)| {
            let line = Line {
                first: runs(days).first().map_or(0, |r| r.0),
                changes: changes
                    .iter()
                    .filter(|c| c.refused.is_empty() && &c.coin == coin)
                    .collect(),
            };
            (coin.clone(), line)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn days(steps: &[i64]) -> BTreeMap<i64, i64> {
        (0..).zip(steps.iter().copied()).collect()
    }

    fn said(steps: &[i64], last: i64) -> Vec<(i64, i64, bool)> {
        candidates("A", &days(steps), last)
            .iter()
            .map(|c| (c.old, c.new, c.refused.is_empty()))
            .collect()
    }

    #[test]
    fn a_blip_and_a_settlement_day_are_no_change() {
        assert_eq!(
            said(&[10, 10, 100, 100, 100], 4),
            vec![(10, 100, true)],
            "a step that stays"
        );
        assert_eq!(
            said(&[10, 10, 100, 10, 10], 4),
            vec![(10, 100, false)],
            "a blip"
        );
        assert_eq!(
            said(&[100, 100, 10], 9),
            vec![(100, 10, false)],
            "a settlement"
        );
        assert_eq!(
            said(&[100, 100, 20, 100], 3),
            vec![],
            "a mixed day is skipped"
        );
    }

    #[test]
    fn the_evening_step_sees_no_later_day() {
        let d = days(&[10, 10, 100, 1000, 10]);
        assert_eq!(
            [0, 2, 3, 4, 5].map(|x| evening(&d, x)),
            [(0, 0), (10, 10), (10, 100), (10, 1000), (10, 10)]
        );
    }

    #[test]
    fn k_keeps_the_step_before_the_coarsening() {
        let change = |at, old, new| Change {
            coin: "A".into(),
            day_old: 0,
            day_new: 1,
            old,
            new,
            refused: "",
            at,
            price: 1.0,
            off_before: 0.0,
            off_after: 0.0,
        };
        let all = [
            change(100, 10, 100),
            change(200, 100, 1000),
            change(300, 1000, 10),
        ];
        let line = Line {
            first: 10,
            changes: all.iter().collect(),
        };
        assert_eq!(
            [99, 100, 200, 300].map(|t| (line.at(t), line.kept(t))),
            [(10, 10), (100, 10), (1000, 10), (10, 10)]
        );
    }
}
