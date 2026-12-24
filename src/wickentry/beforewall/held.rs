//! `new-highs before-wall-held`: H-537's second page, step 1. The order before the true wall held by one account: the mark row known 250 ms after its stamp, armed within 8 % of the wall, the price step taken
//! from earlier prints only, the size cut to what takers traded at our price or beyond in the second after the fill (the live rule's `fc=100`), the lot walked on the tape, and 2 500 $ (5x of one 500 $ deposit)
//! shared by resting orders and open lots, the nearest to its wall first. The rows beside change one thing each. It writes the lots, the fills for `book walk` and the message counts; the tables are
//! `before-wall-held-read`. The later prints of the cut are what a resting order would have been filled with as they came; nothing is decided by them at the fill.

use super::exits::{close_after, Prints, FEES};
use super::machine::{Ends, Machine, Msg, Order, Tape, STOP_BEHIND};
use super::read::{gcd, TapeEnds};
use super::stand::{quotes, size_of};
use super::{parallel, symbols, PLACES, VARIANTS};
use crate::wickentry::newhighs::bound::num;
use crate::wickentry::newhighs::event::DAY_MS;
use crate::wickentry::newhighs::tables::bounds;
use crate::wickentry::newhighs::wall_stream::Marks;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, i64_from_f64};
use crate::wickwalk::tape::{CoinTape, ROOT};
use anyhow::{Context, Result};
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::path::PathBuf;

const PAD_MS: i64 = 3_600_000;
const FORWARD_MS: i64 = 7_200_000;
/// The robot decides on what it knew this long before a fill.
const DECIDE_MS: i64 = 4;
/// 5x of the 500 $ deposit: resting orders and open lots together.
const BUDGET: f64 = 2_500.0;
const DAYS: f64 = 79.0;
/// A step taken from today's earlier prints needs this many of them at this many prices.
const STEP_PRINTS: usize = 1_000;
const STEP_PRICES: usize = 20;
/// A contract whose last print stands this close to 09:00 UTC left the venue that day.
const SETTLE_MS: i64 = 9 * 3_600_000;
const SETTLE_SLACK_MS: i64 = 300_000;
/// Minutes before the settlement in which a fill is out: the main cell, the row of 60, and nothing.
pub const CUTS: [i64; 3] = [30, 60, 0];
/// The places of the page as indices of `PLACES`: 1.5 % and 0.5 %.
const ON: [usize; 2] = [0, 1];
/// The exchange's message windows.
const WINDOWS: [(i64, usize); 2] = [(10_000, 300), (60_000, 1_200)];

/// One setting of the machine.
pub struct Run {
    pub name: &'static str,
    known: i64,
    flight: i64,
    within: Option<f64>,
    /// the price step from earlier prints only
    earlier_step: bool,
}

const fn held(name: &'static str, known: i64, flight: i64) -> Run {
    Run {
        name,
        known,
        flight,
        within: Some(0.08),
        earlier_step: true,
    }
}

const fn as_before(name: &'static str, known: i64) -> Run {
    Run {
        name,
        known,
        flight: 4,
        within: None,
        earlier_step: false,
    }
}

/// The main cell first; the last two are the gates (step 1 of the first page and the verifier's strict row).
pub const RUNS: [Run; 7] = [
    held("main", 250, 4),
    held("mark 95 ms", 95, 4),
    held("mark 500 ms", 500, 4),
    held("flight 20 ms", 250, 20),
    held("flight 100 ms", 250, 100),
    as_before("gate 95 ms", 95),
    as_before("gate 250 ms", 250),
];
pub const GATE_95: usize = 5;
pub const GATE_250: usize = 6;

#[derive(clap::Args, Debug)]
pub struct HeldArgs {
    #[arg(long)]
    pub symbols: PathBuf,
    #[arg(long)]
    pub exinfo: PathBuf,
    /// the mark store of step 0
    #[arg(long)]
    pub mark: PathBuf,
    /// the mark store with the hours within 8 % of the wall added, for the armed runs
    #[arg(long)]
    pub mark_wide: PathBuf,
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

/// One fill of a run, walked to its exit on the tape.
#[derive(Clone, Debug)]
struct Lot {
    run: usize,
    place: usize,
    coin: usize,
    sd: i8,
    arm: i64,
    t_in: i64,
    price: i64,
    stop: i64,
    how: &'static str,
    t_dec: i64,
    t_out: i64,
    out_px: i64,
    size: f64,
    cut: f64,
    beyond_usd: f64,
    mfe: f64,
    mae: f64,
    beyond_pct: f64,
    fine: bool,
    step: i64,
    prior: bool,
    refused: u32,
}

/// An order from the decision to send it until it is gone.
#[derive(Clone, Copy, Debug)]
struct Span {
    run: usize,
    place: usize,
    coin: usize,
    sd: i8,
    from: i64,
    till: i64,
}

#[derive(Default)]
struct Got {
    lots: Vec<Lot>,
    spans: Vec<Span>,
    msgs: Vec<Msg>,
    /// the coin left the venue: its settlement ms
    gone: Option<(usize, i64)>,
    /// (coin, last day, last print)
    ended: Option<(usize, i64, i64)>,
}

/// The price step known before every print of the slice: the day before's divisor, or today's so far when it is coarser and has enough prints.
pub fn steps(t: &[i64], p: &[i64], from: i64, before: i64) -> Vec<i64> {
    let mut out = Vec::with_capacity(t.len());
    let (mut g, mut n) = (0i64, 0usize);
    let mut seen: HashSet<i64> = HashSet::new();
    for (&t, &p) in t.iter().zip(p) {
        let today = if n >= STEP_PRINTS && seen.len() >= STEP_PRICES {
            g
        } else {
            0
        };
        out.push(before.max(today));
        if t >= from {
            g = gcd(g, p);
            n += 1;
            if seen.len() < STEP_PRICES {
                seen.insert(p);
            }
        }
    }
    out
}

/// The last day of the coin in the store up to `last`, and its last print.
fn ending(tape: &mut CoinTape, first: i64, last: i64) -> Option<(i64, i64)> {
    (first..=last).rev().find_map(|d| {
        let sl = tape.slice(d * DAY_MS, (d + 1) * DAY_MS, d * DAY_MS);
        sl.t.last().map(|&t| (d, t))
    })
}

/// The engine's wave and exit, remembered within a day.
struct Memo<'a> {
    inner: TapeEnds<'a>,
    wave: HashMap<(usize, i8), i64>,
    exit: HashMap<(usize, i8), i64>,
}

impl<'a> Memo<'a> {
    fn new(t: &'a [i64], p: &'a [f64], tick: f64) -> Memo<'a> {
        Memo {
            inner: TapeEnds { t, p, tick },
            wave: HashMap::new(),
            exit: HashMap::new(),
        }
    }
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

/// A day of a coin: the prints with their $ and who was the maker.
struct Day<'a> {
    x: Prints<'a>,
    usd: &'a [f64],
    tick: i64,
}

fn lot_of(run: usize, coin: usize, o: &Order, day: &Day<'_>, exits: &mut Memo<'_>) -> Option<Lot> {
    let x = &day.x;
    let at = x.t.partition_point(|&t| t < o.end_t);
    let k = (at..x.t.len())
        .find(|&i| x.t.get(i) == Some(&o.end_t) && x.p.get(i) == Some(&o.fill_px))?;
    let flight = RUNS.get(run)?.flight;
    let s = f64::from(o.sd);
    let stop = i64_from_f64((f64_from_i64(o.wall) * (1.0 - s * STOP_BEHIND)).round());
    let macd = exits.exit(k, o.sd);
    let out = close_after(x, k, o.sd, stop, macd, None, flight);
    let price = f64_from_i64(o.price);
    let way = |p: i64| s * (f64_from_i64(p) - price) / price;
    let risk = (price - f64_from_i64(stop)).abs() / price + FEES;
    let size = (5.0 / risk).min(500.0);
    // only a taker of the other side can fill a resting order (the live rule's `fc`)
    let traded: f64 =
        x.t.iter()
            .zip(x.p)
            .zip(day.usd.iter().zip(x.bm))
            .skip(at)
            .take_while(|((&t, _), _)| t <= o.end_t + 1_000)
            .filter(|((_, &p), (_, &bm))| bm == (o.sd > 0) && i64::from(o.sd) * (o.price - p) >= 0)
            .map(|(_, (&usd, _))| usd)
            .sum();
    let span = x.p.get(k..=out.j).unwrap_or(&[]);
    let (mfe, mae) = span.iter().fold((0.0f64, 0.0f64), |(hi, lo), &p| {
        (hi.max(way(p)), lo.min(way(p)))
    });
    let step = if o.step > 0 { o.step } else { day.tick };
    Some(Lot {
        run,
        place: o.variant,
        coin,
        sd: o.sd,
        arm: o.arm_t,
        t_in: o.end_t,
        price: o.price,
        stop,
        how: out.how,
        t_dec: out.t_dec,
        t_out: out.t_out,
        out_px: out.px,
        size,
        cut: size.min(traded),
        beyond_usd: traded,
        mfe: mfe * 100.0,
        mae: mae * 100.0,
        beyond_pct: if out.how == "stop" {
            s * f64_from_i64(stop - out.px) / f64_from_i64(stop) * 100.0
        } else {
            0.0
        },
        fine: f64_from_i64(step) / price < 1e-4,
        step,
        prior: o.step > 0,
        refused: o.moves_refused,
    })
}

/// Turn what a machine finished into spans and, on a day with its prints, lots.
fn take(
    got: &mut Got,
    run: usize,
    coin: usize,
    machine: &mut Machine<'_>,
    day: Option<(&Day<'_>, &mut Memo<'_>)>,
) -> Result<()> {
    let mut day = day;
    for o in machine.done.drain(..) {
        if o.end != super::machine::End::Refused {
            got.spans.push(Span {
                run,
                place: o.variant,
                coin,
                sd: o.sd,
                from: o.arm_t,
                till: o.end_t,
            });
        }
        if o.end != super::machine::End::Filled {
            continue;
        }
        let lot = day
            .as_mut()
            .and_then(|(d, e)| lot_of(run, coin, &o, d, e))
            .with_context(|| format!("no print for the fill at {}", o.end_t))?;
        got.lots.push(lot);
    }
    Ok(())
}

fn coin(a: &HeldArgs, index: usize, sym: &str, bound: f64) -> Result<Got> {
    let marks = Marks::load(&a.mark, sym)?;
    let wide = Marks::load(&a.mark_wide, sym)?;
    let mut bounds = vec![None; VARIANTS];
    for (v, slot) in bounds.iter_mut().enumerate() {
        *slot = ON.contains(&v).then_some(bound);
    }
    let mut machines: Vec<Machine<'_>> = RUNS
        .iter()
        .enumerate()
        .map(|(k, r)| {
            let store = if r.within.is_some() { &wide } else { &marks };
            let m = Machine::new(store, bounds.clone())
                .timed(r.known, r.flight)
                .armed_within(r.within);
            if k == 0 {
                m.logged()
            } else {
                m
            }
        })
        .collect();
    let mut got = Got::default();
    let mut tape = CoinTape::with_last_day(&a.root, sym, a.last_day);
    if let Some((day, t)) = ending(&mut tape, a.first_day, a.last_day) {
        let tod = t - day * DAY_MS;
        if day < a.last_day || tod < SETTLE_MS + SETTLE_SLACK_MS {
            got.ended = Some((index, day, t));
        }
        if (tod - SETTLE_MS).abs() <= SETTLE_SLACK_MS {
            got.gone = Some((index, day * DAY_MS + SETTLE_MS));
        }
    }
    for day in a.first_day..=a.last_day {
        let (from, till) = (day * DAY_MS, (day + 1) * DAY_MS);
        let prior = tape.slice((day - 1) * DAY_MS, from, (day - 1) * DAY_MS);
        let before = prior.pe8.iter().fold(0, |acc, &x| gcd(acc, x));
        let (sl, usd, bm) = tape.slice_usd_bm(from - PAD_MS, till + FORWARD_MS, from);
        let n = sl.t.partition_point(|&t| t < till + PAD_MS);
        let (Some(t), Some(p)) = (sl.t.get(..n), sl.pe8.get(..n)) else {
            continue;
        };
        if t.is_empty() {
            continue;
        }
        let tick = p.iter().fold(0, |acc, &x| gcd(acc, x)).max(1);
        let prices: Vec<f64> = sl.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
        let tick_px = f64_from_i64(tick) / 1e8;
        let mut ends = Memo::new(t, prices.get(..n).unwrap_or(&[]), tick_px);
        let mut exits = Memo::new(&sl.t, &prices, tick_px);
        let data = Day {
            x: Prints {
                t: &sl.t,
                p: &sl.pe8,
                bm: &bm,
            },
            usd: &usd,
            tick,
        };
        let earlier = steps(t, p, from, before);
        for (k, (m, r)) in machines.iter_mut().zip(&RUNS).enumerate() {
            if r.earlier_step {
                m.steps.clone_from(&earlier);
            }
            m.run(Tape { t, p, tick }, from, till, &mut ends);
            take(&mut got, k, index, m, Some((&data, &mut exits)))?;
        }
    }
    for (k, m) in machines.iter_mut().enumerate() {
        m.finish((a.last_day + 1) * DAY_MS);
        take(&mut got, k, index, m, None)?;
        if k == 0 {
            got.msgs = m.wire.log.take().unwrap_or_default();
        }
    }
    Ok(got)
}

/// What the budget said of a fill, by the cut of the minutes before a settlement.
#[derive(Clone, Copy, Debug, Default)]
struct Held {
    rank: usize,
    resting: usize,
    kept: [bool; 3],
}

/// Is `t` in the last `minutes` before the coin's settlement?
fn closing(gone: &HashMap<usize, i64>, coin: usize, t: i64, minutes: i64) -> bool {
    minutes > 0
        && gone
            .get(&coin)
            .is_some_and(|&at| t >= at - minutes * 60_000 && t < at + SETTLE_SLACK_MS)
}

struct Cand {
    dist: f64,
    from: i64,
    coin: usize,
    sd: i8,
}

/// What rests at the decision before each lot (of one run and place, in time order), the nearest to its wall first.
fn resting(
    a: &HeldArgs,
    names: &[String],
    bound: &[f64],
    run: &Run,
    lots: &[&Lot],
    spans: &[&Span],
) -> Result<Vec<Vec<Cand>>> {
    let live: Vec<Vec<&&Span>> = lots
        .iter()
        .map(|l| {
            let at = l.t_in - DECIDE_MS;
            spans
                .iter()
                .filter(|s| s.from <= at && at < s.till)
                .collect()
        })
        .collect();
    let mut wanted: HashMap<usize, Vec<i64>> = HashMap::new();
    for (l, list) in lots.iter().zip(&live) {
        for s in list {
            wanted.entry(s.coin).or_default().push(l.t_in - DECIDE_MS);
        }
    }
    let items: Vec<(&usize, &Vec<i64>)> = wanted.iter().collect();
    let store = if run.within.is_some() {
        &a.mark_wide
    } else {
        &a.mark
    };
    let answers = parallel(&items, a.threads, |&(&coin, times)| {
        let sym = names.get(coin).map_or("", String::as_str);
        let tape = CoinTape::with_last_day(&a.root, sym, a.last_day);
        Marks::load(store, sym).map(|m| (coin, quotes(tape, &m, run.known, times)))
    })
    .into_iter()
    .collect::<Result<HashMap<_, _>>>()?;
    Ok(lots
        .iter()
        .zip(live)
        .map(|(l, list)| {
            let at = l.t_in - DECIDE_MS;
            let mut cands: Vec<Cand> = list
                .iter()
                .map(|s| {
                    let dist = answers
                        .get(&s.coin)
                        .and_then(|x| x.get(&at))
                        .filter(|x| x.0 > 0 && x.1 > 0)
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
            cands
        })
        .collect())
}

/// The budget over the lots of one run and place: open lots hold their cut size until their exit, then resting orders are taken nearest first at their planned size while they fit.
fn budget(gone: &HashMap<usize, i64>, lots: &[&Lot], cands: &[Vec<Cand>]) -> Vec<Held> {
    let mut out = vec![Held::default(); lots.len()];
    for (v, &minutes) in CUTS.iter().enumerate() {
        let mut open: Vec<(i64, i64, f64)> = Vec::new();
        for ((l, list), h) in lots.iter().zip(cands).zip(out.iter_mut()) {
            let at = l.t_in - DECIDE_MS;
            let mut list = list.iter().filter(|c| !closing(gone, c.coin, at, minutes));
            let own = |c: &Cand| c.coin == l.coin && c.sd == l.sd;
            if v == 0 {
                h.resting = list.clone().count();
                h.rank = list.clone().position(own).map_or(0, |k| k + 1);
            }
            if closing(gone, l.coin, l.t_in, minutes) {
                continue;
            }
            let mut used: f64 = open
                .iter()
                .filter(|x| x.0 <= at && x.1 > at)
                .map(|x| x.2)
                .sum();
            let ok = list.any(|c| {
                let size = if own(c) {
                    l.size
                } else {
                    size_of(l.place, c.sd)
                };
                used += size;
                used <= BUDGET && own(c)
            });
            if ok {
                open.push((l.t_in, l.t_out, l.cut));
                if let Some(x) = h.kept.get_mut(v) {
                    *x = true;
                }
            }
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

fn place_pct(place: usize) -> String {
    format!("{}", PLACES.get(place).copied().unwrap_or(0.0) * 100.0)
}

struct Texts {
    lots: String,
    walk: String,
    msgs: String,
}

fn texts(
    names: &[String],
    gone: &HashMap<usize, i64>,
    lots: &[Lot],
    held: &[Held],
    msgs: &[Msg],
) -> Texts {
    let mut out = Texts {
        lots: String::from("id\trun\tplace_pct\tcoin\tsd\tarm_ms\tt_in\tprice\tstop\thow\tt_dec\tt_out\tout_px\tsize\tcut\tbeyond_usd\tmfe_pct\tmae_pct\tbeyond_pct\tfine\tstep\tprior\tto_delist_min\tmoves_refused\trank\tresting\tkept\tkept60\tkept_with\tmsgs10\tmsgs60\n"),
        walk: String::from("cell\tphase\tjob\tep\tcoin\tpos\tlot\tsd\trung\tie\twin_d_ms\tt_in_ms\tp_in\tlevel\tcentre\tt_out_ms\tp_out\thow\tnet_bps\tnet_usd\tmfe_bps\tmae_bps\tsize_usd\n"),
        msgs: String::from("place_pct\tmessages\ta_day\tmost_in_10s\tmost_in_60s\n"),
    };
    let times: Vec<Vec<i64>> = ON
        .iter()
        .map(|&place| {
            let mut v: Vec<i64> = msgs
                .iter()
                .filter(|m| usize::from(m.2) == place)
                .map(|m| m.0)
                .collect();
            v.sort_unstable();
            v
        })
        .collect();
    for (place, v) in ON.iter().zip(&times) {
        let _ = writeln!(
            out.msgs,
            "{}\t{}\t{}\t{}\t{}",
            place_pct(*place),
            v.len(),
            num(Some(f64_from_usize(v.len()) / DAYS)),
            most_in(v, 10_000),
            most_in(v, 60_000),
        );
    }
    for (id, (l, h)) in lots.iter().zip(held).enumerate() {
        let name = names.get(l.coin).map_or("", String::as_str);
        let windows = WINDOWS.map(|(span, _)| {
            times.get(l.place).filter(|_| l.run == 0).map_or(0, |v| {
                v.partition_point(|&x| x <= l.t_in) - v.partition_point(|&x| x <= l.t_in - span)
            })
        });
        let to_delist = gone
            .get(&l.coin)
            .filter(|&&at| l.t_in.div_euclid(DAY_MS) == at.div_euclid(DAY_MS))
            .map(|&at| f64_from_i64(at - l.t_in) / 60_000.0);
        let [kept, kept60, kept_with] = h.kept.map(u8::from);
        let run = RUNS.get(l.run).map_or("", |r| r.name);
        let _ = writeln!(
            out.lots,
            "{id}\t{run}\t{}\t{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.4}\t{:.4}\t{:.2}\t{:.4}\t{:.4}\t{:.4}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{kept}\t{kept60}\t{kept_with}\t{}\t{}",
            place_pct(l.place),
            l.sd,
            l.arm,
            l.t_in,
            l.price,
            l.stop,
            l.how,
            l.t_dec,
            l.t_out,
            l.out_px,
            l.size,
            l.cut,
            l.beyond_usd,
            l.mfe,
            l.mae,
            l.beyond_pct,
            u8::from(l.fine),
            l.step,
            u8::from(l.prior),
            num(to_delist),
            l.refused,
            h.rank,
            h.resting,
            windows[0],
            windows[1],
        );
        // the exit taken at the arrival of our order, the book's mended price beside the tape's
        let flight = RUNS.get(l.run).map_or(4, |r| r.flight);
        let arrive = l.t_dec.max(l.t_in + flight) + flight;
        let price = f64_from_i64(l.price) / 1e8;
        let net = f64::from(l.sd) * (f64_from_i64(l.out_px) / 1e8 - price) / price - FEES;
        let how = if l.how == "stop" { 4 } else { 30 };
        let _ = writeln!(
            out.walk,
            "{}\t0\t2026-10\t1\t{name}\t{id}\t1\t{}\t100\t{id}\t{}\t{}\t{price}\t{price}\t{price}\t{arrive}\t{}\t{how}\t{}\t{}\t0.0\t0.0\t{:.6}",
            l.run + 1,
            l.sd,
            l.t_in - 10_000,
            l.t_in,
            f64_from_i64(l.out_px) / 1e8,
            net * 1e4,
            net * l.cut,
            l.cut,
        );
    }
    out
}

pub fn run(a: &HeldArgs) -> Result<()> {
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
    let mut lots = Vec::new();
    let mut spans = Vec::new();
    let mut msgs = Vec::new();
    let mut gone = HashMap::new();
    let mut ended =
        String::from("coin\tlast_day\tlast_print_ms\ttime_of_day_utc_s\tleft_the_venue\n");
    for g in got {
        lots.extend(g.lots);
        spans.extend(g.spans);
        msgs.extend(g.msgs);
        if let Some((k, at)) = g.gone {
            gone.insert(k, at);
        }
        if let Some((k, day, t)) = g.ended {
            let _ = writeln!(
                ended,
                "{}\t{day}\t{t}\t{}\t{}",
                names.get(k).map_or("", String::as_str),
                (t - day * DAY_MS) / 1_000,
                u8::from(g.gone.is_some()),
            );
        }
    }
    lots.sort_by_key(|l| (l.run, l.place, l.t_in, l.coin, l.sd));
    let mut held_of = vec![Held::default(); lots.len()];
    for (k, run) in RUNS.iter().enumerate() {
        for place in ON {
            let mine: Vec<&Lot> = lots
                .iter()
                .filter(|l| l.run == k && l.place == place)
                .collect();
            let orders: Vec<&Span> = spans
                .iter()
                .filter(|s| s.run == k && s.place == place)
                .collect();
            let cands = resting(a, &names, &by_coin, run, &mine, &orders)?;
            let got = budget(&gone, &mine, &cands);
            let start = lots.partition_point(|l| (l.run, l.place) < (k, place));
            for (slot, h) in held_of.iter_mut().skip(start).zip(got) {
                *slot = h;
            }
            println!(
                "run\t{}\tplace\t{}\tfills\t{}\torders\t{}",
                run.name,
                place_pct(place),
                mine.len(),
                orders.len()
            );
        }
    }
    let out = texts(&names, &gone, &lots, &held_of, &msgs);
    std::fs::create_dir_all(&a.out).context("out dir")?;
    for (name, text) in [
        ("lots", &out.lots),
        ("walk-in", &out.walk),
        ("msgs", &out.msgs),
        ("ended", &ended),
    ] {
        std::fs::write(a.out.join(format!("h-{name}.tsv")), text)?;
    }
    println!(
        "coins\t{}\nleft_the_venue\t{}\nlots\t{}\nwithout_an_earlier_print\t{}",
        names.len(),
        gone.len(),
        lots.len(),
        lots.iter()
            .filter(|l| !l.prior && RUNS.get(l.run).is_some_and(|r| r.earlier_step))
            .count()
    );
    Ok(())
}
