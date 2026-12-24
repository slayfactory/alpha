//! `new-highs before-wall-stand`: step 0 of H-537's second page, blind: can the order before the wall stand there. One pass of the order machine per coin in eight settings (the mark known later, our messages
//! slower, arming only near the wall), then over all coins at the ms of every fill: what rests, what a budget of notional would have kept, what was printed beyond our price. Places 1.5 and 0.5 %, the true
//! wall; no R and no $ of a result.

use super::exits::FEES;
use super::machine::{Ends, Machine, Msg, Tape, CANCEL, MOVE, SEND, STOP_BEHIND};
use super::read::{gcd, TapeEnds};
use super::{parallel, symbols, PLACES, VARIANTS};
use crate::wickentry::newhighs::bound::num;
use crate::wickentry::newhighs::event::DAY_MS;
use crate::wickentry::newhighs::tables::bounds;
use crate::wickentry::newhighs::tsv;
use crate::wickentry::newhighs::wall_stream::Marks;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, usize_from_f64};
use crate::wickwalk::tape::{CoinTape, ROOT};
use anyhow::{Context, Result};
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::path::PathBuf;

const PAD_MS: i64 = 3_600_000;
/// 1 October - 18 December.
const DAYS: f64 = 79.0;
/// The robot decides on what it knew this long before a fill: its message needs as long to arrive.
const DECIDE_MS: i64 = 4;
/// Notional that may rest and stand, $: 2x, 5x, 10x of the 500 $ deposit.
const BUDGETS: [f64; 3] = [1_000.0, 2_500.0, 5_000.0];
/// The exchange's message limits: in 10 s and in a minute.
const LIMITS: [(i64, usize); 2] = [(10_000, 300), (60_000, 1_200)];
/// The places of the page, as indices of `PLACES`: 1.5 % and 0.5 %.
const ON: [usize; 2] = [0, 1];
const SNAPSHOT: usize = 30;

/// One setting of the machine.
struct Run {
    name: &'static str,
    known: i64,
    flight: i64,
    within: Option<f64>,
    /// priced from the mark store of the wider hours
    wide: bool,
}

const fn run_of(name: &'static str, known: i64, flight: i64) -> Run {
    Run {
        name,
        known,
        flight,
        within: None,
        wide: false,
    }
}

const fn near_run(name: &'static str, share: f64) -> Run {
    Run {
        name,
        known: 95,
        flight: 4,
        within: Some(share),
        wide: true,
    }
}

/// The first is step 0 of the page before it, unchanged.
const RUNS: [Run; 8] = [
    run_of("mark +95 ms, flight 4 ms", 95, 4),
    run_of("flight 20 ms", 95, 20),
    run_of("flight 100 ms", 95, 100),
    run_of("mark +250 ms", 250, 4),
    run_of("mark +500 ms", 500, 4),
    near_run("armed within 3 %", 0.03),
    near_run("armed within 5 %", 0.05),
    near_run("armed within 8 %", 0.08),
];
/// The runs of the flight and the mark table, and those of the arming table.
const TIMED: std::ops::Range<usize> = 0..5;
const ARMED: [usize; 4] = [0, 5, 6, 7];

#[derive(clap::Args, Debug)]
pub struct StandArgs {
    #[arg(long)]
    pub symbols: PathBuf,
    #[arg(long)]
    pub exinfo: PathBuf,
    /// the mark store of step 0
    #[arg(long)]
    pub mark: PathBuf,
    /// the mark store with the hours within 8 % of the wall added, for the arming runs
    #[arg(long)]
    pub mark_wide: PathBuf,
    /// `lots.tsv` of `before-wall-exits`: the exit time and the size of every stored fill
    #[arg(long)]
    pub lots: PathBuf,
    #[arg(long, default_value = ROOT)]
    pub root: PathBuf,
    #[arg(long, default_value_t = 20_727)]
    pub first_day: i64,
    #[arg(long, default_value_t = 20_805)]
    pub last_day: i64,
    #[arg(long, default_value_t = 5)]
    pub threads: usize,
    #[arg(long)]
    pub out: PathBuf,
}

/// A fill of a run.
#[derive(Clone, Debug)]
struct Fill {
    coin: usize,
    place: usize,
    sd: i8,
    t: i64,
    /// the stop was touched before our stop order could stand
    early: bool,
    /// $ printed beyond our price from the fill to 1 s later
    beyond: f64,
}

/// An order of the first run, from the decision to send it until it is gone.
#[derive(Clone, Copy, Debug)]
struct Span {
    coin: usize,
    place: usize,
    sd: i8,
    from: i64,
    till: i64,
}

/// What a coin gave: by run.
struct Got {
    fills: Vec<Vec<Fill>>,
    msgs: Vec<Vec<Msg>>,
    spans: Vec<Span>,
}

/// The engine's wave and exit, remembered within a day: the runs ask for the same prints.
struct Memo<'a> {
    inner: TapeEnds<'a>,
    wave: HashMap<(usize, i8), i64>,
    exit: HashMap<(usize, i8), i64>,
}

impl Ends for Memo<'_> {
    fn wave(&mut self, k: usize, sd: i8) -> i64 {
        let inner = &mut self.inner;
        *self
            .wave
            .entry((k, sd))
            .or_insert_with(|| inner.wave(k, sd))
    }
    fn exit(&mut self, k: usize, sd: i8) -> i64 {
        let inner = &mut self.inner;
        *self
            .exit
            .entry((k, sd))
            .or_insert_with(|| inner.exit(k, sd))
    }
}

/// The slice of a day with the $ of every print.
struct Day<'a> {
    t: &'a [i64],
    p: &'a [i64],
    usd: &'a [f64],
}

/// Turn what a machine finished into fills (and, for the first run, spans).
fn take(got: &mut Got, run: usize, coin: usize, machine: &mut Machine<'_>, day: &Day<'_>) {
    let flight = machine.wire.flight;
    for o in machine.done.drain(..) {
        let place = o.variant;
        if run == 0 && o.end != super::machine::End::Refused {
            got.spans.push(Span {
                coin,
                place,
                sd: o.sd,
                from: o.arm_t,
                till: o.end_t,
            });
        }
        if o.end != super::machine::End::Filled {
            continue;
        }
        let at = day.t.partition_point(|&x| x < o.end_t);
        let rest = day.t.iter().zip(day.p).zip(day.usd).skip(at);
        let s = i64::from(o.sd);
        // our fill is known `flight` after it, the stop sent then stands `flight` later
        let early = rest
            .clone()
            .take_while(|((&t, _), _)| t < o.end_t + 2 * flight)
            .any(|((_, &p), _)| s * (o.stop - p) >= 0);
        let beyond = rest
            .take_while(|((&t, _), _)| t <= o.end_t + 1_000)
            .filter(|((_, &p), _)| s * (o.price - p) > 0)
            .map(|(_, &usd)| usd)
            .sum();
        if let Some(list) = got.fills.get_mut(run) {
            list.push(Fill {
                coin,
                place,
                sd: o.sd,
                t: o.end_t,
                early,
                beyond,
            });
        }
    }
}

fn coin(a: &StandArgs, index: usize, sym: &str, bound: f64) -> Result<Got> {
    let marks = Marks::load(&a.mark, sym)?;
    let wide = Marks::load(&a.mark_wide, sym)?;
    let mut bounds = vec![None; VARIANTS];
    for (v, slot) in bounds.iter_mut().enumerate() {
        // the true wall's variants are the first ones, by place
        *slot = ON.contains(&v).then_some(bound);
    }
    let mut machines: Vec<Machine<'_>> = RUNS
        .iter()
        .enumerate()
        .map(|(k, r)| {
            let store = if r.wide { &wide } else { &marks };
            let m = Machine::new(store, bounds.clone())
                .timed(r.known, r.flight)
                .armed_within(r.within);
            if ARMED.contains(&k) {
                m.logged()
            } else {
                m
            }
        })
        .collect();
    let mut got = Got {
        fills: vec![Vec::new(); RUNS.len()],
        msgs: vec![Vec::new(); RUNS.len()],
        spans: Vec::new(),
    };
    let mut tape = CoinTape::with_last_day(&a.root, sym, a.last_day);
    for day in a.first_day..=a.last_day {
        let (from, till) = (day * DAY_MS, (day + 1) * DAY_MS);
        let (sl, usd) = tape.slice_usd(from - PAD_MS, till + PAD_MS, from);
        if sl.t.is_empty() {
            continue;
        }
        let tick = sl.pe8.iter().fold(0, |acc, &x| gcd(acc, x)).max(1);
        let prices: Vec<f64> = sl.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
        let mut ends = Memo {
            inner: TapeEnds {
                t: &sl.t,
                p: &prices,
                tick: f64_from_i64(tick) / 1e8,
            },
            wave: HashMap::new(),
            exit: HashMap::new(),
        };
        let data = Day {
            t: &sl.t,
            p: &sl.pe8,
            usd: &usd,
        };
        for (k, m) in machines.iter_mut().enumerate() {
            let slice = Tape {
                t: &sl.t,
                p: &sl.pe8,
                tick,
            };
            m.run(slice, from, till, &mut ends);
            take(&mut got, k, index, m, &data);
        }
    }
    let empty = Day {
        t: &[],
        p: &[],
        usd: &[],
    };
    for (k, m) in machines.iter_mut().enumerate() {
        m.finish((a.last_day + 1) * DAY_MS);
        take(&mut got, k, index, m, &empty);
        if let Some(log) = got.msgs.get_mut(k) {
            *log = m.wire.log.take().unwrap_or_default();
        }
    }
    Ok(got)
}

/// The stored exit and size of a fill, by (coin, place %, fill ms).
type Stored = HashMap<(String, String, i64), (i64, f64)>;

fn stored(path: &std::path::Path) -> Result<Stored> {
    let table = tsv::read(path)?;
    table.require(&["coin", "wall", "place_pct", "rule", "t_in", "t_out", "size"])?;
    Ok(table
        .rows()
        .filter(|r| r.str("wall") == "true" && r.str("rule") == "main")
        .map(|r| {
            (
                (
                    r.str("coin").to_string(),
                    r.str("place_pct").to_string(),
                    r.i("t_in"),
                ),
                (r.i("t_out"), r.f("size").unwrap_or(0.0)),
            )
        })
        .collect())
}

fn place_pct(place: usize) -> String {
    format!("{}", PLACES.get(place).copied().unwrap_or(0.0) * 100.0)
}

/// The size of an order of this place and side, $: 5 $ over its distance to the stop with the fees.
pub(super) fn size_of(place: usize, sd: i8) -> f64 {
    let x = PLACES.get(place).copied().unwrap_or(0.0);
    let dist = (x + STOP_BEHIND) / (1.0 + f64::from(sd) * x);
    (5.0 / (dist + FEES)).min(500.0)
}

/// An order resting at the decision before a fill.
#[derive(Clone, Copy, Debug)]
struct Cand {
    dist: f64,
    from: i64,
    coin: usize,
    sd: i8,
}

/// The fill and everything resting then, the nearest to its wall first.
struct Snap {
    fill: Fill,
    till_out: i64,
    size: f64,
    cands: Vec<Cand>,
}

/// The distance of every queried coin and time: the last print and the fresh mark row known then, side by side.
pub(super) fn quotes(
    mut tape: CoinTape,
    marks: &Marks,
    known_ms: i64,
    times: &[i64],
) -> HashMap<i64, (i64, i64)> {
    let mut sorted = times.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    let mut out = HashMap::new();
    let mut held: Option<(i64, Vec<i64>, Vec<i64>)> = None;
    for &q in &sorted {
        let day = q.div_euclid(DAY_MS);
        if held.as_ref().is_none_or(|h| h.0 != day) {
            let sl = tape.slice(day * DAY_MS - PAD_MS, (day + 1) * DAY_MS, day * DAY_MS);
            held = Some((day, sl.t, sl.pe8));
        }
        let px = held.as_ref().and_then(|(_, t, p)| {
            let n = t.partition_point(|&x| x <= q);
            p.get(n.checked_sub(1)?).copied()
        });
        let known = marks.t.partition_point(|&x| x + known_ms <= q);
        let mark = known.checked_sub(1).and_then(|k| {
            let (&stamp, &mark) = (marks.t.get(k)?, marks.mark.get(k)?);
            let fresh = super::machine::STALE_MS + known_ms;
            (q - stamp <= fresh && mark > 0).then_some(mark)
        });
        out.insert(q, (px.unwrap_or(0), mark.unwrap_or(0)));
    }
    out
}

/// The orders resting at the decision of every fill of the first run, ranked.
fn snapshots(
    a: &StandArgs,
    names: &[String],
    bound: &[f64],
    fills: &[Fill],
    spans: &[Span],
    lots: &Stored,
) -> Result<Vec<Snap>> {
    let live: Vec<Vec<&Span>> = fills
        .iter()
        .map(|f| {
            let at = f.t - DECIDE_MS;
            spans
                .iter()
                .filter(|s| s.place == f.place && s.from <= at && at < s.till)
                .collect()
        })
        .collect();
    let mut wanted: HashMap<usize, Vec<i64>> = HashMap::new();
    for (f, list) in fills.iter().zip(&live) {
        for s in list {
            wanted.entry(s.coin).or_default().push(f.t - DECIDE_MS);
        }
    }
    let items: Vec<(&usize, &Vec<i64>)> = wanted.iter().collect();
    let answers = parallel(&items, a.threads, |&(&coin, times)| {
        let sym = names.get(coin).map_or("", String::as_str);
        let tape = CoinTape::with_last_day(&a.root, sym, a.last_day);
        Marks::load(&a.mark, sym).map(|m| (coin, quotes(tape, &m, super::machine::KNOWN_MS, times)))
    })
    .into_iter()
    .collect::<Result<HashMap<_, _>>>()?;
    let mut out = Vec::with_capacity(fills.len());
    for (f, list) in fills.iter().zip(live) {
        let at = f.t - DECIDE_MS;
        let mut cands: Vec<Cand> = list
            .iter()
            .map(|s| {
                let got = answers.get(&s.coin).and_then(|x| x.get(&at));
                let dist =
                    got.filter(|x| x.0 > 0 && x.1 > 0)
                        .map_or(f64::INFINITY, |&(px, mark)| {
                            let b = bound.get(s.coin).copied().unwrap_or(0.0);
                            let wall = f64_from_i64(mark) * (1.0 - f64::from(s.sd) * b);
                            f64::from(s.sd) * (f64_from_i64(px) - wall) / wall
                        });
                Cand {
                    dist,
                    from: s.from,
                    coin: s.coin,
                    sd: s.sd,
                }
            })
            .collect();
        cands.sort_by(|a, b| {
            a.dist
                .total_cmp(&b.dist)
                .then(a.from.cmp(&b.from))
                .then(a.coin.cmp(&b.coin))
        });
        let key = (
            names.get(f.coin).cloned().unwrap_or_default(),
            place_pct(f.place),
            f.t,
        );
        let &(till_out, size) = lots
            .get(&key)
            .with_context(|| format!("no stored lot for {} {} {}", key.0, key.1, key.2))?;
        out.push(Snap {
            fill: f.clone(),
            till_out,
            size,
            cands,
        });
    }
    Ok(out)
}

/// The rank of the fill's order among what rests (1 = the nearest to its wall).
fn rank(s: &Snap) -> Option<usize> {
    s.cands
        .iter()
        .position(|c| c.coin == s.fill.coin && c.sd == s.fill.sd)
        .map(|k| k + 1)
}

/// Which of the fills (of one place, in time order) a budget keeps: open lots first, then resting orders nearest to their walls while they fit.
fn kept(snaps: &[&Snap], budget: f64) -> Vec<bool> {
    let mut lots: Vec<(i64, i64, f64)> = Vec::new();
    snaps
        .iter()
        .map(|s| {
            let at = s.fill.t - DECIDE_MS;
            let open: f64 = lots
                .iter()
                .filter(|x| x.0 <= at && x.1 > at)
                .map(|x| x.2)
                .sum();
            let mut used = open;
            let mut ok = false;
            for c in &s.cands {
                let own = c.coin == s.fill.coin && c.sd == s.fill.sd;
                let size = if own {
                    s.size
                } else {
                    size_of(s.fill.place, c.sd)
                };
                if used + size > budget {
                    break;
                }
                used += size;
                if own {
                    ok = true;
                    break;
                }
            }
            if ok {
                lots.push((s.fill.t, s.till_out, s.size));
            }
            ok
        })
        .collect()
}

fn at_share(mut v: Vec<f64>, q: f64) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    let k = usize_from_f64((q * f64_from_usize(v.len().saturating_sub(1))).round());
    v.get(k).copied()
}

fn share(part: usize, all: usize) -> Option<f64> {
    (all > 0).then(|| f64_from_usize(part) / f64_from_usize(all))
}

/// (a) and (c): what rests at a fill, what the budgets keep, what was printed beyond.
struct AtFill {
    table: String,
    rows: String,
    top: String,
    printed: String,
}

fn at_fill(names: &[String], snaps: &[Snap]) -> AtFill {
    let mut out = AtFill {
        table: String::from("place_pct\tfills\tresting_med\tresting_p90\tresting_max\tnotional_med\tnotional_p90\tnotional_max\trank_med\trank_p90\tbudget_usd\tkept\tshare\n"),
        rows: String::from("coin\tplace_pct\tsd\tt\tresting\tnotional\trank\tdist_pct\tkept_1000\tkept_2500\tkept_5000\tbeyond_usd\tsize\n"),
        top: String::from("place_pct\tfill_coin\tt\trank\tcoin\tsd\tdist_pct\n"),
        printed: String::from("place_pct\tfills\tbeyond_usd_p10\tbeyond_usd_med\tbeyond_usd_p90\tsize_med\tshare_under_size\n"),
    };
    let name = |k: usize| names.get(k).map_or("", String::as_str);
    for place in ON {
        let pct = place_pct(place);
        let mine: Vec<&Snap> = snaps.iter().filter(|s| s.fill.place == place).collect();
        let notional = |s: &Snap| s.cands.iter().map(|c| size_of(place, c.sd)).sum::<f64>();
        let n: Vec<f64> = mine.iter().map(|s| f64_from_usize(s.cands.len())).collect();
        let usd: Vec<f64> = mine.iter().map(|s| notional(s)).collect();
        let ranks: Vec<f64> = mine
            .iter()
            .filter_map(|s| rank(s).map(f64_from_usize))
            .collect();
        let by_budget: Vec<Vec<bool>> = BUDGETS.iter().map(|&b| kept(&mine, b)).collect();
        for (budget, got) in BUDGETS.iter().zip(&by_budget) {
            let k = got.iter().filter(|&&x| x).count();
            let _ = writeln!(
                out.table,
                "{pct}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{budget}\t{k}\t{}",
                mine.len(),
                num(at_share(n.clone(), 0.5)),
                num(at_share(n.clone(), 0.9)),
                num(at_share(n.clone(), 1.0)),
                num(at_share(usd.clone(), 0.5)),
                num(at_share(usd.clone(), 0.9)),
                num(at_share(usd.clone(), 1.0)),
                num(at_share(ranks.clone(), 0.5)),
                num(at_share(ranks.clone(), 0.9)),
                num(share(k, mine.len())),
            );
        }
        for (i, s) in mine.iter().enumerate() {
            let r = rank(s);
            let dist = r
                .and_then(|r| s.cands.get(r - 1))
                .map(|c| c.dist * 100.0)
                .filter(|d| d.is_finite());
            let is =
                |k: usize| u8::from(by_budget.get(k).and_then(|x| x.get(i)).copied() == Some(true));
            let _ = writeln!(
                out.rows,
                "{}\t{pct}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                name(s.fill.coin),
                s.fill.sd,
                s.fill.t,
                s.cands.len(),
                num(Some(notional(s))),
                r.map_or(String::new(), |r| r.to_string()),
                num(dist),
                is(0),
                is(1),
                is(2),
                num(Some(s.fill.beyond)),
                num(Some(s.size)),
            );
            for (k, c) in s.cands.iter().take(SNAPSHOT).enumerate() {
                let _ = writeln!(
                    out.top,
                    "{pct}\t{}\t{}\t{}\t{}\t{}\t{}",
                    name(s.fill.coin),
                    s.fill.t,
                    k + 1,
                    name(c.coin),
                    c.sd,
                    num(c.dist.is_finite().then_some(c.dist * 100.0)),
                );
            }
        }
        let beyond: Vec<f64> = mine.iter().map(|s| s.fill.beyond).collect();
        let under = mine.iter().filter(|s| s.fill.beyond < s.size).count();
        let _ = writeln!(
            out.printed,
            "{pct}\t{}\t{}\t{}\t{}\t{}\t{}",
            mine.len(),
            num(at_share(beyond.clone(), 0.1)),
            num(at_share(beyond.clone(), 0.5)),
            num(at_share(beyond, 0.9)),
            num(at_share(mine.iter().map(|s| s.size).collect(), 0.5)),
            num(share(under, mine.len())),
        );
    }
    out
}

/// A fill's name across runs.
fn id(f: &Fill) -> (usize, usize, i8, i64) {
    (f.coin, f.place, f.sd, f.t)
}

/// How many fills of the first run have a fill of the other on the same coin and side within 1 s: the same blow taken, maybe at another print.
fn near_in_time(first: &[&Fill], other: &[&Fill]) -> usize {
    let mut by: HashMap<(usize, i8), Vec<i64>> = HashMap::new();
    for f in other {
        by.entry((f.coin, f.sd)).or_default().push(f.t);
    }
    first
        .iter()
        .filter(|f| {
            by.get(&(f.coin, f.sd))
                .is_some_and(|v| v.iter().any(|&t| (t - f.t).abs() <= 1_000))
        })
        .count()
}

/// (d): by place and run, the fills of the first run kept, new ones, and the stops touched before ours could stand.
fn timed_table(fills: &[Vec<Fill>]) -> String {
    let mut out = String::from("place_pct\trun\tfills\tkept_of_first\tshare_kept\tnew\tstop_touched_before_it_stands\tshare\tof_the_kept\tshare_of_kept\tfirst_taken_within_1s\tshare_within_1s\n");
    for place in ON {
        let of = |k: usize| -> Vec<&Fill> {
            fills.get(k).map_or_else(Vec::new, |v| {
                v.iter().filter(|f| f.place == place).collect()
            })
        };
        let base = of(0);
        let first: HashSet<_> = base.iter().map(|f| id(f)).collect();
        for k in TIMED {
            let mine = of(k);
            let same: Vec<&&Fill> = mine.iter().filter(|f| first.contains(&id(f))).collect();
            let early = mine.iter().filter(|f| f.early).count();
            let early_same = same.iter().filter(|f| f.early).count();
            let near = near_in_time(&base, &mine);
            let _ = writeln!(
                out,
                "{}\t{}\t{}\t{}\t{}\t{}\t{early}\t{}\t{early_same}\t{}\t{near}\t{}",
                place_pct(place),
                RUNS.get(k).map_or("", |r| r.name),
                mine.len(),
                same.len(),
                num(share(same.len(), first.len())),
                mine.len() - same.len(),
                num(share(early, mine.len())),
                num(share(early_same, same.len())),
                num(share(near, base.len())),
            );
        }
    }
    out
}

/// The most messages in any window of `span` ms.
fn most_in(times: &[i64], span: i64) -> usize {
    let mut from = 0;
    let mut most = 0;
    for (i, &t) in times.iter().enumerate() {
        while times.get(from).is_some_and(|&x| x <= t - span) {
            from += 1;
        }
        most = most.max(i + 1 - from);
    }
    most
}

/// The messages in the window of `span` ms that ends at `t`.
fn in_window(times: &[i64], t: i64, span: i64) -> usize {
    times.partition_point(|&x| x <= t) - times.partition_point(|&x| x <= t - span)
}

/// (b): by place and arming, the messages a day, the most in 10 s and in a minute, the fills in seconds over the limits and the fills kept.
fn armed_table(fills: &[Vec<Fill>], msgs: &[Vec<Msg>]) -> String {
    let mut out = String::from("place_pct\trun\torders_a_day\tmoves_a_day\tcancels_a_day\tmessages_a_day\tmost_in_10s\tmost_in_60s\tfills\tfills_over_300_in_10s\tfills_over_1200_in_60s\tfills_over_either\tkept_of_first\tshare_kept\tnew\tfirst_taken_within_1s\tshare_within_1s\n");
    for place in ON {
        let of = |k: usize| -> Vec<&Fill> {
            fills.get(k).map_or_else(Vec::new, |v| {
                v.iter().filter(|f| f.place == place).collect()
            })
        };
        let base = of(0);
        let first: HashSet<_> = base.iter().map(|f| id(f)).collect();
        for k in ARMED {
            let log = msgs.get(k).map_or(&[][..], Vec::as_slice);
            let mine: Vec<&Msg> = log.iter().filter(|m| usize::from(m.2) == place).collect();
            let day = |kind: u8| f64_from_usize(mine.iter().filter(|m| m.1 == kind).count()) / DAYS;
            let mut times: Vec<i64> = mine.iter().map(|m| m.0).collect();
            times.sort_unstable();
            let got = of(k);
            let over = |f: &Fill, w: usize| {
                LIMITS
                    .get(w)
                    .is_some_and(|&(span, limit)| in_window(&times, f.t, span) > limit)
            };
            let same = got.iter().filter(|f| first.contains(&id(f))).count();
            let near = near_in_time(&base, &got);
            let _ = writeln!(
                out,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{same}\t{}\t{}\t{near}\t{}",
                place_pct(place),
                RUNS.get(k).map_or("", |r| r.name),
                num(Some(day(SEND))),
                num(Some(day(MOVE))),
                num(Some(day(CANCEL))),
                num(Some(f64_from_usize(mine.len()) / DAYS)),
                most_in(&times, 10_000),
                most_in(&times, 60_000),
                got.len(),
                got.iter().filter(|f| over(f, 0)).count(),
                got.iter().filter(|f| over(f, 1)).count(),
                got.iter().filter(|f| over(f, 0) || over(f, 1)).count(),
                num(share(same, first.len())),
                got.len() - same,
                num(share(near, base.len())),
            );
        }
    }
    out
}

/// The coins' outputs put together, by run.
fn merge(got: Vec<Got>) -> Got {
    let mut all = Got {
        fills: vec![Vec::new(); RUNS.len()],
        msgs: vec![Vec::new(); RUNS.len()],
        spans: Vec::new(),
    };
    for g in got {
        for (a, b) in all.fills.iter_mut().zip(g.fills) {
            a.extend(b);
        }
        for (a, b) in all.msgs.iter_mut().zip(g.msgs) {
            a.extend(b);
        }
        all.spans.extend(g.spans);
    }
    all
}

pub fn run(a: &StandArgs) -> Result<()> {
    let bounds = bounds(&a.exinfo)?;
    let names: Vec<String> = symbols(&a.symbols)?
        .into_iter()
        .filter(|s| bounds.contains_key(s))
        .collect();
    let by_coin: Vec<f64> = names
        .iter()
        .map(|s| bounds.get(s).copied().unwrap_or(0.0))
        .collect();
    let items: Vec<(usize, &String)> = names.iter().enumerate().collect();
    let got: Vec<Got> = parallel(&items, a.threads, |&(k, sym)| {
        coin(a, k, sym, by_coin.get(k).copied().unwrap_or(0.0))
    })
    .into_iter()
    .collect::<Result<_>>()?;
    let all = merge(got);
    let mut first = all.fills.first().cloned().unwrap_or_default();
    first.sort_by_key(|f| (f.t, f.coin, f.place));
    let lots = stored(&a.lots)?;
    let snaps = snapshots(a, &names, &by_coin, &first, &all.spans, &lots)?;
    let at = at_fill(&names, &snaps);
    std::fs::create_dir_all(&a.out).context("out dir")?;
    for (name, text) in [
        ("atfill", &at.table),
        ("fills", &at.rows),
        ("top", &at.top),
        ("printed", &at.printed),
        ("flight", &timed_table(&all.fills)),
        ("arming", &armed_table(&all.fills, &all.msgs)),
    ] {
        std::fs::write(a.out.join(format!("w-{name}.tsv")), text)?;
    }
    for place in ON {
        let n = first.iter().filter(|f| f.place == place).count();
        let same = lots.keys().filter(|k| k.1 == place_pct(place)).count();
        println!("place\t{}\tfills\t{n}\tstored\t{same}", place_pct(place));
    }
    println!(
        "coins\t{}\norders_of_the_first_run\t{}",
        names.len(),
        all.spans.len()
    );
    Ok(())
}
