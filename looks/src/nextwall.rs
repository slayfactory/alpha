//! TK-1125 / H-543 step T5 and H-551 (`alpha-look next-wall`; owner «возможно ускорение марк прайса это и есть наш взлом?»,
//! «как взять палку ближе к ее концу, иссяканию ее инерции»): can an order stand at the NEXT wall of the exchange instead of the
//! present one. A blind count: marks and tape of the blows of 5 % and more, what was known at the decision (the first print within 2 %
//! of the wall + 4 ms), and the rows that came after. No money, no fill. Note: `kb/task/TK-1125/next-wall.md`.

mod after;
mod h551;
mod report;
mod second;

#[cfg(test)]
mod tests;

use crate::markspot::{self, read::load};
use alpha::wickentry::book::tsv;
use alpha::wickentry::tape::CoinTape;
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

pub(crate) const DAY_MS: i64 = 86_400_000;
/// 1 October and 18 December 2026: no day after the second is read
pub(crate) const FIRST_DAY: i64 = 20_727;
pub(crate) const LAST_DAY: i64 = 20_805;
const DROPPED: &str = "LYNUSDT";
const BLOW_PCT: f64 = 5.0;
/// % of the price short of the wall
const NEAR_WALL: f64 = -2.0;
/// the decision: the print + this
const REACT_MS: i64 = 4;
/// a mark row is received this long after its stamp
const LAG_MS: i64 = 95;
/// a row older than this, or a hole this long between two rows, is no row
const STALE_MS: i64 = 1_500;
const REACH_MS: i64 = 10_000;
/// the futures' price that the next row carries: this long before its nominal stamp
const FUT_LEAD_MS: i64 = 950;
/// % a row: the mark's cap, and the index's limit an update
pub(crate) const CAP: f64 = 3.0;
pub(crate) const INDEX_LIMIT: f64 = 5.0;
/// steps in % that count as «exactly»
const EXACT: f64 = 0.001;
/// the last half hour before a settlement of a delisting (09:00 UTC, within 5 minutes)
const SETTLE_MS: i64 = 9 * 3_600_000;
const SLACK_MS: i64 = 300_000;
const SHUT_MS: i64 = 30 * 60_000;

#[derive(clap::Args)]
pub struct Args {
    /// the ends of the blows of 2.5 % and more (`who-blow/marks25.tsv`)
    #[arg(long)]
    pub ends: PathBuf,
    /// the prints beyond the wall of the blows of 8 % and more (`wall-beyond.tsv`): names the 75 at the wall
    #[arg(long)]
    pub beyond: PathBuf,
    /// the exchange's bound of every coin (`exinfo-20261222.json`)
    #[arg(long)]
    pub exinfo: PathBuf,
    /// the directories of the mark rows (`<coin>.mk`)
    #[arg(long, num_args = 1.., required = true)]
    pub marks: Vec<PathBuf>,
    /// our futures' weight in each coin's index (`mark-mechanics/stored/coins.tsv`)
    #[arg(long)]
    pub weights: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    pub tape: PathBuf,
    /// the spot study's work directory (`sources.tsv`, `hours.tsv`)
    #[arg(long)]
    pub spot_work: PathBuf,
    /// the spot venues' tapes it fetched
    #[arg(long)]
    pub spot_tape: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value_t = 2)]
    pub threads: usize,
}

/// One row of the vendor's one-second mark stream.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Mark {
    pub t: i64,
    pub mark: f64,
    pub index: f64,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Print {
    pub t: i64,
    pub p: f64,
    /// the buyer was the maker: a sell
    pub bm: bool,
}

pub(crate) fn f(x: i64) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let y = x as f64;
    y
}

pub(crate) fn n(x: usize) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let y = x as f64;
    y
}

/// The rows of one coin from every directory, sorted by stamp, one row a stamp, 1 October - 18 December.
pub(crate) fn marks(dirs: &[PathBuf], coin: &str) -> Vec<Mark> {
    let mut out = Vec::new();
    for dir in dirs {
        let raw = std::fs::read(dir.join(format!("{coin}.mk"))).unwrap_or_default();
        for r in raw.chunks_exact(24) {
            let word = |at: usize| {
                r.get(at..at + 8)
                    .and_then(|x| <[u8; 8]>::try_from(x).ok())
                    .map(i64::from_le_bytes)
            };
            if let (Some(t), Some(mark), Some(index)) = (word(0), word(8), word(16)) {
                let day = t.div_euclid(DAY_MS);
                if (FIRST_DAY..=LAST_DAY).contains(&day) && mark > 0 && index > 0 {
                    out.push(Mark {
                        t,
                        mark: f(mark) / 1e8,
                        index: f(index) / 1e8,
                    });
                }
            }
        }
    }
    out.sort_by_key(|m| m.t);
    out.dedup_by_key(|m| m.t);
    out
}

/// The last row stamped at or before `t`, not stale.
fn row_at(rows: &[Mark], t: i64) -> Option<usize> {
    let k = rows.partition_point(|r| r.t <= t).checked_sub(1)?;
    (t - rows.get(k)?.t <= STALE_MS).then_some(k)
}

/// The row `k` if the one before it is the second before.
pub(crate) fn pair(rows: &[Mark], k: usize) -> Option<(Mark, Mark)> {
    let (a, b) = (*rows.get(k.checked_sub(1)?)?, *rows.get(k)?);
    (b.t - a.t <= STALE_MS).then_some((a, b))
}

/// % by which `b` is past `a`, signed.
pub(crate) fn step(a: f64, b: f64) -> f64 {
    (b / a - 1.0) * 100.0
}

/// The way of a step that stands at `limit` exactly, `None` for any other step.
pub(crate) fn held(a: f64, b: f64, limit: f64) -> Option<f64> {
    let s = step(a, b);
    ((s.abs() - limit).abs() <= EXACT).then(|| s.signum())
}

/// The decision: the first print of the stick's own aggressors within 2 % of the wall of its second, from the blow to its full extreme.
/// `up` is the stick's way. Returns the moment of the decision (the print + 4 ms).
pub(crate) fn decision(
    tape: &[Print],
    rows: &[Mark],
    sd: i8,
    (t0, until): (i64, i64),
    bound: f64,
) -> Option<i64> {
    let up = -f64::from(sd);
    tape.iter()
        .filter(|q| q.bm == (sd > 0) && q.t >= t0 && q.t <= until)
        .find(|q| {
            row_at(rows, q.t)
                .and_then(|k| rows.get(k))
                .is_some_and(|r| up * step(r.mark * (1.0 + up * bound), q.p) > NEAR_WALL)
        })
        .map(|q| q.t + REACT_MS)
}

/// What was known at a moment from the rows received by then.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Known {
    /// the last row received
    pub r: usize,
    /// (a): the cap's catch-up, the least size of the next row the stick's way and of the next two, %
    pub a: Option<(f64, f64)>,
    /// (b): the index of that row stepped 5 % the stick's way
    pub b: bool,
    /// the mark of that row stepped 3 % the stick's way
    pub capped: bool,
    /// ms from the decision to the stamp of the row after it
    pub left: Option<i64>,
}

pub(crate) fn known(rows: &[Mark], t: i64, up: f64) -> Option<Known> {
    let r = row_at(rows, t - LAG_MS)?;
    let (prev, last) = pair(rows, r)?;
    let capped = held(prev.mark, last.mark, CAP) == Some(up);
    let gap = up * step(last.mark, last.index);
    let two = ((1.0 + CAP / 100.0).powi(2) - 1.0) * 100.0;
    Some(Known {
        r,
        a: (capped && gap > 0.0).then(|| (gap.min(CAP), gap.min(two))),
        b: held(prev.index, last.index, INDEX_LIMIT) == Some(up),
        capped,
        left: rows
            .get(r + 1)
            .filter(|x| x.t - last.t <= STALE_MS)
            .map(|x| x.t - t),
    })
}

/// The rows that came: the mark's move the stick's way, from the last received row to the next one and to the one after, %.
pub(crate) fn came(rows: &[Mark], r: usize, up: f64) -> (Option<f64>, Option<f64>) {
    let Some(base) = rows.get(r) else {
        return (None, None);
    };
    let at = |k: usize| {
        let (before, x) = pair(rows, k)?;
        (before.t - base.t <= STALE_MS).then(|| up * step(base.mark, x.mark))
    };
    let one = at(r + 1);
    (one, one.and(at(r + 2)))
}

/// (c): the step the futures' own price alone expects of the next mark row, the stick's way, % (the formula of F2: today's weight x
/// the change of the futures' gap to the index held at 5 %, then the last ratio mark / index of a row not at the cap, then the cap).
pub(crate) fn expected(
    rows: &[Mark],
    r: usize,
    weight: f64,
    (now, was): (f64, f64),
    up: f64,
) -> Option<f64> {
    let (_, last) = pair(rows, r)?;
    let gap = |p: f64| (p / last.index - 1.0).clamp(-0.05, 0.05);
    let index = last.index * (1.0 + weight * (gap(now) - gap(was)));
    expected_mark(rows, r, index, up)
}

/// The step an expected index makes of the next mark row, the stick's way, %: the last ratio mark / index of a row not at the cap,
/// then the cap.
pub(crate) fn expected_mark(rows: &[Mark], r: usize, index: f64, up: f64) -> Option<f64> {
    let (prev, last) = pair(rows, r)?;
    let free = if held(prev.mark, last.mark, CAP).is_some() {
        prev
    } else {
        last
    };
    let mark =
        (index * free.mark / free.index).clamp(last.mark * (1.0 - CAP / 100.0), last.mark * 1.03);
    Some(up * step(last.mark, mark))
}

/// Did a print of the stick's own side come to `line` within 10 s after `t`.
pub(crate) fn reached(tape: &[Print], sd: i8, t: i64, line: f64) -> bool {
    let up = -f64::from(sd);
    tape.iter()
        .filter(|q| q.bm == (sd > 0) && q.t > t && q.t <= t + REACH_MS)
        .any(|q| up * (q.p - line) >= 0.0)
}

#[derive(Clone, Debug)]
pub(crate) struct Blow {
    pub coin: String,
    pub sd: i8,
    pub t0: i64,
    until: i64,
    bound: f64,
    /// the price the blow is measured from
    from: f64,
}

#[derive(Clone, Debug)]
pub(crate) struct Event {
    pub blow: Blow,
    /// the moment of the decision
    pub t: i64,
    pub known: Option<Known>,
    pub came: (Option<f64>, Option<f64>),
    pub expect: Option<f64>,
    /// came to the wall of the step known (a) within 10 s; `None` without (a)
    pub new_wall: Option<bool>,
    /// came 0.5 % past the wall of the last received row within 10 s
    pub past_half: Option<bool>,
    /// one of the 75 of 8 % and more at the wall itself
    pub at_wall: bool,
    /// the wall of the last received row
    pub wall: f64,
    /// the rows received after the decision while the stick was alive
    pub moments: Vec<second::Moment>,
    /// the last ms of the stick
    pub end: i64,
    /// the decision falls inside an earlier event's stick of the same coin and side
    pub same_stick: bool,
    /// 5 % and more already at the decision
    pub five_at_touch: bool,
}

/// The counts of blows lost on the way to an event, in the order of the tests.
#[derive(Default, Clone, Copy, Debug)]
pub(crate) struct Funnel {
    pub no_marks: usize,
    pub tape_not_whole: usize,
    pub not_near: usize,
    pub delisting: usize,
    pub same_moment: usize,
}

struct Coin {
    events: Vec<Event>,
    funnel: Funnel,
}

/// The settlement of a delisting: the last print of the coin within 5 minutes of 09:00 of its last day.
fn settled(tape: &mut CoinTape) -> Option<i64> {
    let (day, t) = (FIRST_DAY..=LAST_DAY).rev().find_map(|d| {
        let s = tape.slice(d * DAY_MS, (d + 1) * DAY_MS, d * DAY_MS);
        s.t.last().map(|&t| (d, t))
    })?;
    let at = day * DAY_MS + SETTLE_MS;
    ((t - at).abs() <= SLACK_MS).then_some(at)
}

fn prints(tape: &mut CoinTape, from: i64, to: i64, need: i64) -> (Vec<Print>, bool) {
    let (s, _, bm) = tape.slice_usd_bm(from, to, need);
    let v =
        s.t.iter()
            .zip(&s.pe8)
            .zip(&bm)
            .map(|((&t, &p), &bm)| Print {
                t,
                p: f(p) / 1e8,
                bm,
            })
            .collect();
    (v, s.ok)
}

/// The coin's spot tapes of its index, `None` for a coin the spot study did not choose.
fn spot(a: &Args, name: &str, rows: &[Mark]) -> Option<second::Spot> {
    let look = markspot::Args {
        stage: "read".into(),
        work: a.spot_work.clone(),
        constituents: PathBuf::new(),
        blows: PathBuf::new(),
        mark: PathBuf::new(),
        tape: a.spot_tape.clone(),
        lag: None,
        threads: 1,
        plan: PathBuf::new(),
        live: PathBuf::new(),
        wave: PathBuf::new(),
        only: Vec::new(),
        dex: Default::default(),
        dex_out: Default::default(),
    };
    let list: Vec<markspot::Source> = markspot::sources(&look)
        .ok()?
        .remove(name)?
        .into_iter()
        .filter(|s| s.venue != markspot::FUT)
        .collect();
    let hours = markspot::hours(&look).ok()?.remove(name)?;
    let scaled: Vec<(i64, f64, f64)> = rows
        .iter()
        .map(|r| (r.t, r.mark * 1e8, r.index * 1e8))
        .collect();
    let notes = std::sync::Mutex::new(Vec::new());
    let srcs = load(&look, name, &list, &hours, &scaled, &notes);
    Some(second::Spot {
        srcs,
        hours: hours.into_iter().collect(),
    })
}

/// The last price at or before `t`.
fn price_at(tape: &[Print], t: i64) -> Option<f64> {
    let k = tape.partition_point(|q| q.t <= t).checked_sub(1)?;
    tape.get(k).map(|q| q.p)
}

fn event(
    b: &Blow,
    t: i64,
    rows: &[Mark],
    tape: &[Print],
    weight: Option<f64>,
    at_wall: bool,
) -> Event {
    let up = -f64::from(b.sd);
    let k = known(rows, t, up);
    let mut e = Event {
        blow: b.clone(),
        t,
        known: k,
        came: (None, None),
        expect: None,
        new_wall: None,
        past_half: None,
        at_wall,
        wall: f64::NAN,
        moments: Vec::new(),
        end: t,
        same_stick: false,
        five_at_touch: false,
    };
    let Some(k) = k else { return e };
    let Some(last) = rows.get(k.r) else { return e };
    e.came = came(rows, k.r, up);
    e.wall = last.mark * (1.0 + up * b.bound);
    e.new_wall =
        k.a.map(|(one, _)| reached(tape, b.sd, t, e.wall * (1.0 + up * one / 100.0)));
    e.past_half = Some(reached(tape, b.sd, t, e.wall * (1.0 + up * 0.005)));
    let now = price_at(tape, t.min(last.t + 1_000 - FUT_LEAD_MS));
    let was = price_at(tape, last.t - FUT_LEAD_MS);
    if let (Some(w), Some(now), Some(was)) = (weight.filter(|w| *w > 0.0), now, was) {
        e.expect = expected(rows, k.r, w, (now, was), up);
    }
    e
}

fn coin(
    a: &Args,
    name: &str,
    list: &[Blow],
    weight: Option<f64>,
    five: &BTreeSet<(i8, i64)>,
) -> Coin {
    let rows = marks(&a.marks, name);
    let mut tape = CoinTape::with_last_day(a.tape.clone(), name, LAST_DAY);
    let mut out = Coin {
        events: Vec::new(),
        funnel: Funnel::default(),
    };
    if rows.is_empty() {
        out.funnel.no_marks = list.len();
        return out;
    }
    let gone = settled(&mut tape);
    let mut seen: BTreeSet<(i8, i64)> = BTreeSet::new();
    let spot = spot(a, name, &rows);
    for b in list {
        // a minute before for the futures' price, 14 s after for the last moment's next wall
        let (v, ok) = prints(&mut tape, b.t0 - 60_000, b.until + REACH_MS + 4_000, b.t0);
        out.funnel.tape_not_whole += usize::from(!ok);
        let Some(t) = decision(&v, &rows, b.sd, (b.t0, b.until), b.bound) else {
            out.funnel.not_near += 1;
            continue;
        };
        if gone.is_some_and(|g| t >= g - SHUT_MS && t < g + SLACK_MS) {
            out.funnel.delisting += 1;
            continue;
        }
        if !seen.insert((b.sd, t)) {
            out.funnel.same_moment += 1;
            continue;
        }
        let mut e = event(b, t, &rows, &v, weight, five.contains(&(b.sd, b.t0)));
        let touch = t - REACT_MS;
        e.end = second::alive_end(&v, b.sd, touch);
        e.moments = second::moments(&second::Stick {
            rows: &rows,
            tape: &v,
            sd: b.sd,
            bound: b.bound,
            from: b.from,
            t0: b.t0,
            touch: t,
            end: e.end,
            weight,
            spot: spot.as_ref(),
        });
        e.five_at_touch = v.iter().any(|q| {
            q.bm == (b.sd > 0)
                && q.t >= b.t0
                && q.t <= touch
                && -f64::from(b.sd) * step(b.from, q.p) >= 5.0
        });
        out.events.push(e);
    }
    same_sticks(&mut out.events);
    out
}

/// Marks the events whose decision falls in the 10 s after an earlier one's of the same side (one coin's events).
pub(crate) fn same_sticks(events: &mut [Event]) {
    events.sort_by_key(|e| (e.blow.sd, e.t));
    let mut last: Option<(i8, i64)> = None;
    for e in events {
        e.same_stick = last.is_some_and(|(sd, t)| sd == e.blow.sd && e.t <= t + second::ALIVE_MS);
        if !e.same_stick {
            last = Some((e.blow.sd, e.t));
        }
    }
}

type ByCoin = BTreeMap<String, Vec<Blow>>;

/// (blows by coin, all of 5 % and more, of them dropped by name, without a bound)
fn blows(a: &Args) -> Result<(ByCoin, [usize; 3])> {
    let text = std::fs::read_to_string(&a.exinfo).context("exinfo")?;
    let all: BTreeMap<String, Vec<String>> = serde_json::from_str(&text)?;
    let bounds: HashMap<String, f64> = all
        .into_iter()
        .filter_map(|(sym, v)| Some((sym, v.first()?.parse().ok()?)))
        .collect();
    let (head, lines) = tsv::open(&a.ends)?;
    let at = tsv::places(&head, ["coin", "sd", "t0", "ref", "ext", "status", "t_e"])?;
    let mut out: BTreeMap<String, Vec<Blow>> = BTreeMap::new();
    let mut count = [0usize; 3];
    for line in lines {
        let line = line?;
        let [sym, sd, t0, from, ext, status, t_e] = tsv::fields(&line, &at)?;
        if status != "ok" {
            continue;
        }
        let (from, ext): (f64, f64) = (tsv::parse(from)?, tsv::parse(ext)?);
        let t0: i64 = tsv::parse(t0)?;
        if (ext / from - 1.0).abs() * 100.0 < BLOW_PCT
            || !(FIRST_DAY..=LAST_DAY).contains(&t0.div_euclid(DAY_MS))
        {
            continue;
        }
        let [every, named, unbounded] = &mut count;
        *every += 1;
        if sym == DROPPED {
            *named += 1;
            continue;
        }
        let Some(&bound) = bounds.get(sym) else {
            *unbounded += 1;
            continue;
        };
        let end: i64 = t_e.parse().unwrap_or(t0);
        out.entry(sym.to_string()).or_default().push(Blow {
            coin: sym.to_string(),
            from,
            sd: tsv::parse(sd)?,
            t0,
            until: end.max(t0 + 1_000),
            bound,
        });
    }
    for v in out.values_mut() {
        v.sort_by_key(|b| (b.t0, b.sd));
    }
    Ok((out, count))
}

/// The 75 of `wall-five`: coin -> (side, blow).
fn at_wall(path: &Path) -> Result<HashMap<String, BTreeSet<(i8, i64)>>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["sym", "sd", "t_blow", "max_d_0"])?;
    let mut out: HashMap<String, BTreeSet<(i8, i64)>> = HashMap::new();
    for line in lines {
        let line = line?;
        let [sym, sd, t0, over] = tsv::fields(&line, &at)?;
        if sym != DROPPED && over.parse::<f64>().is_ok_and(|x| x > -0.1) {
            out.entry(sym.to_string())
                .or_default()
                .insert((tsv::parse(sd)?, tsv::parse(t0)?));
        }
    }
    Ok(out)
}

fn weights(path: &Path) -> Result<HashMap<String, f64>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["sym", "weight"])?;
    let mut out = HashMap::new();
    for line in lines {
        let line = line?;
        let [sym, w] = tsv::fields(&line, &at)?;
        if let Ok(w) = w.parse() {
            out.insert(sym.to_string(), w);
        }
    }
    Ok(out)
}

/// `work` over the jobs, `threads` at a time; the results in the order of the jobs.
pub(crate) fn each<T: Sync, R: Send>(
    jobs: &[T],
    threads: usize,
    work: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(job) = jobs.get(i) else { break };
                let r = work(job);
                if let Ok(mut o) = out.lock() {
                    o.push((i, r));
                }
            });
        }
    });
    let mut all = out.into_inner().unwrap_or_default();
    all.sort_by_key(|x| x.0);
    all.into_iter().map(|x| x.1).collect()
}

pub fn run(a: &Args) -> Result<String> {
    std::fs::create_dir_all(&a.out)?;
    // a missing spot directory is loud: (d) would be silently empty
    std::fs::metadata(a.spot_work.join("sources.tsv")).context("spot sources.tsv")?;
    std::fs::metadata(a.spot_work.join("hours.tsv")).context("spot hours.tsv")?;
    std::fs::metadata(&a.spot_tape).context("spot tapes")?;
    let (blows, [every, named, unbounded]) = blows(a)?;
    let five = at_wall(&a.beyond)?;
    let weight = weights(&a.weights)?;
    let jobs: Vec<(String, Vec<Blow>)> = blows.into_iter().collect();
    let none = BTreeSet::new();
    let done = each(&jobs, a.threads, |(name, list)| {
        coin(
            a,
            name,
            list,
            weight.get(name).copied(),
            five.get(name).unwrap_or(&none),
        )
    });
    let mut events = Vec::new();
    let mut lost = Funnel::default();
    for c in done {
        events.extend(c.events);
        lost.no_marks += c.funnel.no_marks;
        lost.tape_not_whole += c.funnel.tape_not_whole;
        lost.not_near += c.funnel.not_near;
        lost.delisting += c.funnel.delisting;
        lost.same_moment += c.funnel.same_moment;
    }
    let listed: usize = five.values().map(BTreeSet::len).sum();
    let mut out = format!(
        "blows of 5 % and more {every}; dropped: LYNUSDT {named}, the last half hour before a delisting {}; no bound {unbounded}, no mark rows {}, never within 2 % of the wall {}, the same moment as another blow {}; tapes not whole {}\nevents {}; of the {listed} at the wall in wall-beyond.tsv found among them {}\n\n",
        lost.delisting,
        lost.no_marks,
        lost.not_near,
        lost.same_moment,
        lost.tape_not_whole,
        events.len(),
        events.iter().filter(|e| e.at_wall).count(),
    );
    out.push_str(&report::tables(a, &events)?);
    out.push_str(&after::tables(a, &events)?);
    out.push_str(&h551::run(a)?);
    std::fs::write(a.out.join("words.txt"), &out).context("words.txt")?;
    Ok(out)
}
