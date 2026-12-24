//! TK-1125 / H-548: against the mark's wave, once it has passed (`alpha-look mark-fade`; page `kb/task/TK-1125/mark-fade-draft.md`).
//! Three stages, in the page's order: `open` reproduces the critic's lots of the open half, `blind` counts the closed half without a
//! price move of it, `read` reads both halves once with every row of the page.

pub mod book;
mod day;
mod lots;
mod rec;
mod report;
mod stats;
#[cfg(test)]
mod tests;

use self::day::Day;
use self::rec::{block, in_days, is_open, Blow, Rec, CLOSING_MS};
use super::rows::{self, Mark};
use super::{gone, DAY_MS, DROPPED, FIRST_DAY, LAST_DAY};
use alpha::wickentry::blowlist::grid_step;
use alpha::wickentry::tape::CoinTape;
use anyhow::{anyhow, Context, Result};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug, clap::ValueEnum)]
pub enum Stage {
    Open,
    Blind,
    Read,
}

pub struct Args {
    pub marks: PathBuf,
    pub more: PathBuf,
    pub tape: PathBuf,
    pub blows: PathBuf,
    /// `p0` … `p750` with the `rr-lots.tsv` of cell 3404: the live lots beside ours
    pub lots: PathBuf,
    /// the critic's lots of the open half (`mark-fade-ref.sh`)
    pub reference: PathBuf,
    pub out: PathBuf,
    pub stage: Stage,
    pub threads: usize,
}

/// What was cut or lost on the way, by the half (0 open, 1 closed).
#[derive(Default, Clone, Copy)]
pub struct Counts {
    /// rows of the store on the days of the half
    pub rows: usize,
    pub hours: usize,
    pub gap: usize,
    pub far: usize,
    /// rows of 1 % and more, not reset
    pub big: usize,
    /// of them in the last half hour before a delisting
    pub closing: usize,
    /// coin-days with rows to read and no tape
    pub no_tape: usize,
    /// rows of 1 % and more with no print in the second before them (or in the day's first 11 s)
    pub no_print: usize,
}

impl Counts {
    fn add(&mut self, o: &Counts) {
        self.rows += o.rows;
        self.hours += o.hours;
        self.gap += o.gap;
        self.far += o.far;
        self.big += o.big;
        self.closing += o.closing;
        self.no_tape += o.no_tape;
        self.no_print += o.no_print;
    }
}

pub fn half(day: i64) -> usize {
    usize::from(!is_open(day))
}

/// The rows of both stores, one a stamp, the first store first.
pub fn merged(mut first: Vec<Mark>, second: Vec<Mark>) -> Vec<Mark> {
    first.extend(second);
    first.sort_by_key(|m| m.t);
    first.dedup_by_key(|m| m.t);
    first
}

fn marks(a: &Args, coin: &str) -> Vec<Mark> {
    merged(
        rows::load(&a.marks, coin).unwrap_or_default(),
        rows::load(&a.more, coin).unwrap_or_default(),
    )
}

fn coins(a: &Args) -> Result<Vec<String>> {
    let mut set = BTreeSet::new();
    for dir in [&a.marks, &a.more] {
        for e in std::fs::read_dir(dir).with_context(|| dir.display().to_string())? {
            let name = e?.file_name().to_string_lossy().into_owned();
            if let Some(c) = name.strip_suffix(".mk") {
                if c != DROPPED {
                    set.insert(c.to_string());
                }
            }
        }
    }
    Ok(set.into_iter().collect())
}

/// The list of blows by coin: every line, the deep ones marked.
fn blows(path: &Path) -> Result<HashMap<String, Vec<Blow>>> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut out: HashMap<String, Vec<Blow>> = HashMap::new();
    for line in text.lines().skip(1) {
        let cell: Vec<&str> = line.split('\t').collect();
        let get = |i: usize| cell.get(i).copied().context("a short line of the blows");
        let (r, e): (f64, f64) = (get(3)?.parse()?, get(4)?.parse()?);
        out.entry(get(0)?.to_string()).or_default().push(Blow {
            t0: get(2)?.parse()?,
            te: get(6)?.parse()?,
            deep: get(5)? == "ok" && (e / r - 1.0).abs() >= 0.05,
            way: -get(1)?.parse::<f64>()?,
        });
    }
    for v in out.values_mut() {
        v.sort_by_key(|b| b.t0);
    }
    Ok(out)
}

fn load_day(tape: &mut CoinTape, d: i64) -> Day {
    let (slice, usd, sell) = tape.slice_usd_bm(d * DAY_MS, (d + 1) * DAY_MS, d * DAY_MS);
    Day {
        t: slice.t,
        p: slice.pe8.iter().map(|&x| super::f(x) / 1e8).collect(),
        usd,
        sell,
    }
}

/// The price step of the day before as the live rule takes it (`blowlist::grid_step`), else of the day itself.
fn price_step(tape: &mut CoinTape, d: i64) -> (f64, bool) {
    let before = tape.slice((d - 1) * DAY_MS, d * DAY_MS, (d - 1) * DAY_MS);
    let mut step = grid_step(&before.pe8);
    let own = step == 0;
    if own {
        step = grid_step(&tape.slice(d * DAY_MS, (d + 1) * DAY_MS, d * DAY_MS).pe8);
    }
    (super::f(step) / 1e8, own)
}

struct Coin {
    recs: Vec<Rec>,
    counts: [Counts; 2],
}

fn coin_pass(a: &Args, blows: &[Blow], index: u32, coin: &str) -> Coin {
    let mut got = Coin {
        recs: Vec::new(),
        counts: [Counts::default(); 2],
    };
    let v = marks(a, coin);
    if v.len() < 3 {
        return got;
    }
    let steps = rec::steps(&v);
    let closing_from = gone(&a.tape, coin).map_or(i64::MAX, |t| t - CLOSING_MS);
    let days = |d: i64| in_days(d) && (a.stage != Stage::Open || is_open(d));
    let mut hour = i64::MIN;
    for (m, s) in v.iter().zip(&steps) {
        let d = m.t.div_euclid(DAY_MS);
        if !days(d) {
            continue;
        }
        let Some(c) = got.counts.get_mut(half(d)) else {
            continue;
        };
        c.rows += 1;
        let h = m.t.div_euclid(super::HOUR_MS);
        c.hours += usize::from(h != hour);
        hour = h;
        if s.reset {
            c.gap += usize::from(s.gap);
            c.far += usize::from(!s.gap);
        } else if s.moved.abs() >= 1.0 {
            c.big += 1;
            c.closing += usize::from(m.t >= closing_from);
        }
    }
    let want = rec::wanted(&v, &steps, blows, closing_from, &days);
    let mut tape = CoinTape::with_last_day(&a.tape, coin, LAST_DAY);
    for (d, js) in want {
        let big = |j: usize| {
            steps
                .get(j)
                .is_some_and(|s| s.moved.abs() >= 1.0 && !s.reset)
        };
        let day = load_day(&mut tape, d);
        if day.t.is_empty() {
            if let Some(c) = got.counts.get_mut(half(d)) {
                c.no_tape += 1;
                c.no_print += js.keys().filter(|&&j| big(j)).count();
            }
            continue;
        }
        let step = price_step(&mut tape, d);
        let win = rec::windows(&day, d, blows);
        for (&j, &kind) in &js {
            let Some((m, &s)) = v.get(j).zip(steps.get(j)) else {
                continue;
            };
            let size = s.moved.abs();
            let inside = win.iter().any(|w| (w.0..=w.1).contains(&m.t));
            if !inside && kind == 0 && size < 1.0 && s.debt.abs() < 0.3 {
                continue;
            }
            // only the rows of the rules and the quiet seconds of their zero are kept
            if (0.05..1.0).contains(&size) {
                continue;
            }
            match rec::record(&day, d, index, m, s, step) {
                Some(mut r) => {
                    r.closing = m.t >= closing_from;
                    got.recs.push(r);
                }
                None => {
                    if let Some(c) = got.counts.get_mut(half(d)) {
                        c.no_print += usize::from(big(j));
                    }
                }
            }
        }
    }
    got
}

/// Everything read: the records in the order of coin, day, row.
pub struct Read {
    pub coins: Vec<String>,
    pub recs: Vec<Rec>,
    pub counts: [Counts; 2],
    pub blows: HashMap<String, Vec<Blow>>,
}

impl Read {
    pub fn name(&self, coin: u32) -> &str {
        usize::try_from(coin)
            .ok()
            .and_then(|i| self.coins.get(i))
            .map_or("?", String::as_str)
    }
}

fn read(a: &Args) -> Result<Read> {
    let coins = coins(a)?;
    let blows = blows(&a.blows)?;
    let threads = a.threads.max(1);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let none = Vec::new();
    let mut parts: Vec<(usize, Coin)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(coin) = coins.get(i) else {
                            break mine;
                        };
                        let index = u32::try_from(i).unwrap_or(u32::MAX);
                        let of_coin = blows.get(coin).unwrap_or(&none);
                        mine.push((i, coin_pass(a, of_coin, index, coin)));
                    }
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().map_err(|_| anyhow!("a coin's thread fell")))
            .collect::<Result<Vec<_>>>()
            .map(|v| v.into_iter().flatten().collect())
    })?;
    parts.sort_by_key(|p| p.0);
    let mut recs = Vec::new();
    let mut counts = [Counts::default(); 2];
    for (_, c) in parts {
        recs.extend(c.recs);
        for (sum, one) in counts.iter_mut().zip(&c.counts) {
            sum.add(one);
        }
    }
    Ok(Read {
        coins,
        recs,
        counts,
        blows,
    })
}

/// The distinct coins, coin-days and 3-day blocks of a set of rows.
pub fn spread<'a>(recs: impl Iterator<Item = &'a Rec>) -> (usize, usize, usize) {
    let (mut c, mut cd, mut b) = (HashSet::new(), HashSet::new(), HashSet::new());
    for r in recs {
        let d = r.s.div_euclid(DAY_MS);
        c.insert(r.coin);
        cd.insert((r.coin, d));
        b.insert(block(d));
    }
    (c.len(), cd.len(), b.len())
}

pub fn run(a: &Args) -> Result<String> {
    std::fs::create_dir_all(&a.out).with_context(|| a.out.display().to_string())?;
    let data = read(a)?;
    let text = match a.stage {
        Stage::Open => report::open(a, &data)?,
        Stage::Blind => report::blind(a.threads, &data),
        Stage::Read => report::full(a, &data)?,
    };
    let name = match a.stage {
        Stage::Open => "open.txt",
        Stage::Blind => "blind.txt",
        Stage::Read => "read.txt",
    };
    std::fs::write(a.out.join(name), &text).with_context(|| name.to_string())?;
    Ok(format!(
        "{} records from day {FIRST_DAY} to {LAST_DAY} -> {}",
        data.recs.len(),
        a.out.join(name).display()
    ))
}
