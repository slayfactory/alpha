//! `book late`: what a late entry order costs the working line at the real book, without an engine run (TK-1125, PS-1482 MAIN 1,
//! `macd-exit/line-check-prereg.md` § 6). Tables and counts, no verdict. Owner: «пока продолжай покать перекапывать» · «перепроверь спеку
//! заодно» · «сразу для стаканов супер турбо ускорение иначе нет смысла никакого».
//!
//! A stored trade of the base whose price was not touched between the bounce print and the order's arrival (bounce + N) is unchanged. A
//! touched one reads the book at the arrival: the other side at our price or better = filled there (the lot walked through the book, taker
//! fee, never worse than our limit); else the order rests and the trade is given twice, as in the base and as 0. The exit (time, price) is
//! the base's; a trade the base had closed before the arrival is 0 in both. `touch` = `at` (a print at or beyond our price) or `beyond`
//! (strictly beyond, the engine's own rule of a fill).
//!
//! A child of `rings`: the stored trades, their walk, the deposit and the band are its own.

use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;

use super::*;
use crate::wickentry::book::read::drawdown_of;
use crate::wickentry::book::walk::{price, MAX_AGE_MS, TAKER_BPS};
use crate::wickentry::book::{pipeline, Book, HOUR_MS};
use crate::wickentry::tape::{CoinTape, DAY_MS};
use crate::wickwalk::num::f64_from_i64;

/// the delays read, ms; 50 is the base's own flight (the gate)
const NS: [i64; 5] = [50, 100, 250, 500, 1000];
const READ_AT: i64 = 250;
/// the bounce of the base, a fraction, and the engine's flight of an order, ms
const BOUNCE: f64 = 0.02;
const FLIGHT_MS: i64 = 50;
/// the blow window: the reference print is the last one at least this long before the blow print
const WIN_MS: i64 = 1000;
/// prints read before the blow to find the reference print, ms
const LEAD_MS: [i64; 2] = [30_000, 3_600_000];
/// 18 Dec 2026, the last day that may be opened
const LAST_DAY: i64 = 20_805;
/// the fixed gaps of `book rings`, $ a trade: the gate against its stored sum
const GAP_FAST: f64 = 0.17;
const GAP_SLOW: f64 = 0.30;
/// volume of the day before the blow, upper edges $
const BANDS: [f64; 4] = [5e6, 20e6, 70e6, 850e6];
/// a lot is 1.4 bps as a maker and 3.5 as a taker
const FEE_ADDED: f64 = (TAKER_BPS - MAKER_BPS) * 1e-4;

pub struct LateArgs {
    pub runs: Vec<PathBuf>,
    pub names: PathBuf,
    pub walk: PathBuf,
    pub out: PathBuf,
    /// the base cell and the cell read at `five_pct` % and more
    pub main: u32,
    pub five: u32,
    pub five_pct: f64,
    pub tape: PathBuf,
    pub books: pipeline::Opts,
    pub draws: usize,
    pub seed: u64,
    pub threads: usize,
}

/// `x` stands at our price `ours` or beyond it (a buy, `sd` 1: at or under).
fn at_or_beyond(sd: f64, ours: f64, x: f64, tick: f64) -> bool {
    sd * (x - ours) <= 0.5 * tick
}

/// The first print after `after` and before `until` that `hit` takes.
fn first_touch(
    t: &[i64],
    p: &[f64],
    after: i64,
    until: i64,
    hit: impl Fn(f64) -> bool,
) -> Option<i64> {
    let from = t.partition_point(|&x| x <= after);
    t.iter()
        .zip(p)
        .skip(from)
        .take_while(|(&tk, _)| tk < until)
        .find(|(_, &pk)| hit(pk))
        .map(|(&tk, _)| tk)
}

/// The base's bounce entry replayed on the tape: the bounces after which a print beyond the extreme came while the order was in flight
/// (the engine takes it back, a robot cannot), the last bounce, and the longest time from such a bounce to its print, ms.
#[allow(clippy::too_many_arguments)]
fn replay(
    t: &[i64],
    p: &[f64],
    j: usize,
    t_blow: i64,
    t_gone: i64,
    sd: f64,
    tick: f64,
    flight_ms: i64,
) -> (usize, Option<i64>, Option<i64>) {
    let i = t.partition_point(|&x| x < t_blow);
    let Some(mut ext) = p.get(j).copied() else {
        return (0, None, None);
    };
    let (mut bounce, mut back): (Option<i64>, usize) = (None, 0);
    let mut longest: Option<i64> = None;
    for (k, (&tk, &pk)) in t.iter().zip(p).enumerate().skip(j) {
        if k > i && tk > t_gone {
            break;
        }
        let live = bounce.is_some_and(|b| k > i && tk >= b + flight_ms);
        let through = sd * (ext - pk) > 0.5 * tick;
        if live {
            if through {
                break;
            }
        } else if through {
            back += usize::from(bounce.is_some());
            longest = longest.max(bounce.map(|b| tk - b));
            (ext, bounce) = (pk, None);
        } else if k >= i && bounce.is_none() && sd * (pk / ext - 1.0) >= BOUNCE {
            bounce = Some(tk);
        }
    }
    (back, bounce, longest)
}

/// A buy (`sd` 1) crosses when the ask stands at its price or under: the mean price of `usd` $ walked through the asks, never worse than the
/// limit (the flag: the walk was worse and is cut to it). `None` = it rests.
fn cross(book: &Book, sd: i8, limit: f64, usd: f64) -> Option<(f64, bool)> {
    let s = f64::from(sd);
    let top = if sd > 0 { book.ask } else { book.bid };
    if s * (top - limit) > limit * 1e-9 {
        return None;
    }
    let walked = price(book, -sd, usd / top);
    let capped = s * (walked - limit) > limit * 1e-9;
    Some((if capped { limit } else { walked }, capped))
}

/// What becomes of a stored trade when its order arrives at `arrive`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fate {
    Unchanged,
    Crossed {
        px: f64,
        capped: bool,
    },
    Resting {
        unknown: bool,
    },
    /// the base had closed it before the order arrived
    Before,
}

fn fate(t: &Trade, arrive: i64, touched: Option<i64>, book: Option<&Book>) -> Fate {
    if touched.is_none_or(|at| at >= arrive) {
        return Fate::Unchanged;
    }
    if arrive > t.t_out {
        return Fate::Before;
    }
    match book.filter(|b| b.age <= MAX_AGE_MS) {
        None => Fate::Resting { unknown: true },
        Some(b) => cross(b, t.sd, t.p_in, t.size)
            .map_or(Fate::Resting { unknown: false }, |(px, capped)| {
                Fate::Crossed { px, capped }
            }),
    }
}

/// The base's exit of a lot: its price, its fee and what an unknown book takes off, fractions.
#[derive(Clone, Copy, Debug)]
struct Exit {
    px: f64,
    fee: f64,
    penalty: f64,
}

/// `model` = the engine's net, `walk` = the book's net (maker entry and taker exit), `gap` = the charge of an exit without a book.
fn exit_of(t: &Trade, model: f64, walk: Option<f64>, gap: f64) -> Exit {
    let s = f64::from(t.sd);
    let exit_fee = s * (t.p_out / t.p_in - 1.0) - model - MAKER_BPS * 1e-4;
    let as_model = |penalty| Exit {
        px: t.p_out,
        fee: exit_fee,
        penalty,
    };
    if t.how == HOW_NETTED {
        return as_model(0.0);
    }
    walk.map_or_else(
        || as_model(gap),
        |r| Exit {
            px: t.p_in * (1.0 + s * (r + (MAKER_BPS + TAKER_BPS) * 1e-4)),
            fee: TAKER_BPS * 1e-4,
            penalty: 0.0,
        },
    )
}

/// The result of an entry at `p_in` with the entry fee `fee` (bps), a fraction of the size.
fn net_of(sd: i8, p_in: f64, fee: f64, exit: Exit) -> f64 {
    f64::from(sd) * (exit.px / p_in - 1.0) - fee * 1e-4 - exit.fee - exit.penalty
}

/// The mean of the worst quarter of the gaps (model minus book, a fraction).
fn worst_quarter(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len().div_ceil(4);
    if n == 0 {
        0.0
    } else {
        mean(v.get(v.len() - n..).unwrap_or(&[]))
    }
}

fn band_of(usd: Option<f64>) -> usize {
    usd.map_or(BANDS.len() + 1, |v| {
        BANDS.iter().take_while(|&&hi| v >= hi).count()
    })
}

/// An order of `blow-orders.tsv` of one of the two cells.
#[derive(Clone, Debug)]
struct Row {
    cell: u32,
    phase: String,
    job: String,
    coin: String,
    sd: i8,
    t_blow: i64,
    t_bounce: i64,
    t_order: i64,
    t_gone: i64,
    filled: bool,
    price: f64,
    max1s: f64,
}

type Key = (u32, String, String, String, i8, i64);

impl Row {
    fn key(&self) -> Key {
        (
            self.cell,
            self.phase.clone(),
            self.job.clone(),
            self.coin.clone(),
            self.sd,
            self.t_gone,
        )
    }
}

fn read_rows(path: &std::path::Path, cells: &[u32]) -> Result<Vec<Row>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "cell",
            "phase",
            "job",
            "coin",
            "sd",
            "t_blow_ms",
            "t_bounce_ms",
            "t_order_ms",
            "t_gone_ms",
            "gone",
            "price",
            "max1s_pct",
        ],
    )?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [cell, phase, job, coin, sd, t_blow, t_bounce, t_order, t_gone, gone, px, max1s] =
            tsv::fields(&line, &at)?;
        let cell: u32 = tsv::parse(cell)?;
        if !cells.contains(&cell) || coin == DROPPED_COIN {
            continue;
        }
        out.push(Row {
            cell,
            phase: phase.into(),
            job: job.into(),
            coin: coin.into(),
            sd: tsv::parse(sd)?,
            t_blow: tsv::parse(t_blow)?,
            t_bounce: tsv::parse(t_bounce)?,
            t_order: tsv::parse(t_order)?,
            t_gone: tsv::parse(t_gone)?,
            filled: gone == "filled",
            price: tsv::parse(px)?,
            max1s: tsv::parse(max1s)?,
        });
    }
    Ok(out)
}

/// What the tape says of one order.
#[derive(Clone, Copy, Debug, Default)]
struct Seen {
    /// first print at or beyond / strictly beyond our price after the bounce print
    at: Option<i64>,
    beyond: Option<i64>,
    /// bounces after which the engine took the order back in flight
    back: usize,
    /// the longest time from a bounce to the print that took its order back, ms
    back_after: Option<i64>,
    /// the replay ends on the logged bounce
    same_bounce: bool,
    no_tape: bool,
    /// $ traded the day before the blow
    day_usd: Option<f64>,
}

fn prices(pe8: &[i64]) -> Vec<f64> {
    pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect()
}

/// The orders of one coin in the order of the blows.
fn read_coin(root: &std::path::Path, coin: &str, rows: &[&Row]) -> Vec<Seen> {
    let mut tape = CoinTape::with_last_day(root, coin, LAST_DAY);
    let mut volumes: HashMap<i64, Option<f64>> = HashMap::new();
    let longest = NS.iter().copied().max().unwrap_or(0);
    rows.iter()
        .map(|o| {
            let day = o.t_blow.div_euclid(DAY_MS);
            let day_usd = *volumes.entry(day - 1).or_insert_with(|| {
                let from = (day - 1) * DAY_MS;
                let (usd, ok) = tape.usd(from, from + DAY_MS, from);
                ok.then_some(usd)
            });
            let mut seen = Seen {
                day_usd,
                no_tape: true,
                ..Seen::default()
            };
            let Some(tick) = tape.day_tick(day) else {
                return seen;
            };
            let until = o.t_gone.max(o.t_bounce + longest) + 1;
            for lead in LEAD_MS {
                let slice = tape.slice(o.t_blow - lead, until, o.t_blow - WIN_MS);
                let edge = slice.t.partition_point(|&x| x <= o.t_blow - WIN_MS);
                // the reference print is the engine's: the one whose price the log holds
                let Some(j) = edge.checked_sub(1) else {
                    continue;
                };
                let p = prices(&slice.pe8);
                let sd = f64::from(o.sd);
                let (back, bounce, gap) =
                    replay(&slice.t, &p, j, o.t_blow, o.t_gone, sd, tick, FLIGHT_MS);
                seen.no_tape = !slice.ok;
                seen.back = back;
                seen.back_after = gap;
                seen.same_bounce = bounce.unwrap_or(0) == o.t_bounce;
                if o.filled {
                    let end = o.t_bounce + longest;
                    seen.at = first_touch(&slice.t, &p, o.t_bounce, end, |x| {
                        at_or_beyond(sd, o.price, x, tick)
                    });
                    seen.beyond = first_touch(&slice.t, &p, o.t_bounce, end, |x| {
                        sd * (o.price - x) > 0.5 * tick
                    });
                }
                break;
            }
            seen
        })
        .collect()
}

/// One stored trade with what the delay needs.
#[derive(Clone, Debug)]
struct Item {
    /// its net is the real price of the base (walk, else the model less the gap of the volume band)
    trade: Trade,
    exit: Exit,
    known: bool,
    t_bounce: i64,
    seen: Seen,
}

impl Item {
    fn touched(&self, strict: bool) -> Option<i64> {
        if strict {
            self.seen.beyond
        } else {
            self.seen.at
        }
    }

    /// (arrive, fate)
    fn at(&self, n: i64, strict: bool, books: &Answers) -> (i64, Fate) {
        let arrive = self.t_bounce + n;
        let book = books
            .get(&(self.trade.coin.clone(), arrive))
            .and_then(Option::as_ref);
        (
            arrive,
            fate(&self.trade, arrive, self.touched(strict), book),
        )
    }
}

type Answers = HashMap<(String, i64), Option<Book>>;

/// (n ms, the zero bound, the difference to the base, the upper end of its band), longs and shorts together.
type Read = Vec<(i64, bool, f64, f64)>;
/// `Read` of `at` and of `beyond`.
type Reads = [Read; 2];

/// The order of a stored fill with what the tape says of it.
fn seen_of<'a>(of: &HashMap<Key, (&'a Row, Seen)>, f: &Fill) -> Result<(&'a Row, Seen)> {
    let t = &f.trade;
    let key = (
        f.cell,
        t.phase.clone(),
        t.job.clone(),
        t.coin.clone(),
        t.sd,
        t.t_in,
    );
    of.get(&key).copied().with_context(|| {
        format!(
            "cell {} {} {}: a fill without an order",
            f.cell, t.coin, t.t_in
        )
    })
}

/// The trades of one reading of a delay: the deposit is granted anew. `zero`: a resting order never fills.
fn variant(items: &[Item], n: i64, strict: bool, zero: bool, books: &Answers) -> Vec<Trade> {
    let mut out: Vec<Trade> = items
        .iter()
        .filter_map(|i| {
            let (arrive, f) = i.at(n, strict, books);
            let mut t = i.trade.clone();
            match f {
                Fate::Unchanged => {}
                Fate::Resting { .. } if !zero => {}
                Fate::Crossed { px, .. } => {
                    t.net = net_of(t.sd, px, TAKER_BPS, i.exit);
                    (t.p_in, t.t_in) = (px, arrive);
                }
                Fate::Resting { .. } | Fate::Before => return None,
            }
            Some(t)
        })
        .collect();
    grant(&mut out);
    out
}

/// The base: the stored trades with the deposit granted.
fn base_of(items: &[Item]) -> Vec<Trade> {
    let mut out: Vec<Trade> = items.iter().map(|i| i.trade.clone()).collect();
    grant(&mut out);
    out
}

fn usd_of(t: &Trade) -> f64 {
    t.size * t.net
}

fn blocks_of(ctx: &Ctx, t: &[&Trade]) -> Vec<f64> {
    ctx.by_block(t.iter().map(|t| (t.t_in, usd_of(t))))
}

/// The money columns of one side of one reading, against the base.
fn money(ctx: &Ctx, trades: &[Trade], base: &[Trade], sd: i8) -> (Line, f64, f64) {
    let t = taken(trades, sd);
    let b = taken(base, sd);
    let blocks = blocks_of(ctx, &t);
    let diff: Vec<f64> = blocks
        .iter()
        .zip(blocks_of(ctx, &b))
        .map(|(v, b)| v - b)
        .collect();
    let (usd_lo, usd_hi, _) = ctx.band(&blocks);
    let (lo, hi, se) = ctx.band(&diff);
    let usd: f64 = blocks.iter().sum();
    let mut grids: BTreeMap<&str, Vec<(i64, f64)>> = BTreeMap::new();
    let mut months: BTreeMap<u32, f64> = BTreeMap::new();
    for x in &t {
        grids
            .entry(x.phase.as_str())
            .or_default()
            .push((x.t_out, usd_of(x)));
        *months.entry(month_of(x.t_out)).or_default() += usd_of(x) / ctx.grids;
    }
    let drawdowns: Vec<f64> = grids.values_mut().map(|v| drawdown_of(v).0).collect();
    let months: Vec<String> = months
        .into_iter()
        .map(|(m, usd)| format!("{}:{usd:.1}", month_name(m)))
        .collect();
    let mut l = Line::new();
    num(&mut l, "se28", 2.8 * se);
    num(&mut l, "diff_usd", diff.iter().sum());
    num(&mut l, "diff_lo", lo);
    num(&mut l, "diff_hi", hi);
    num(&mut l, "usd", usd);
    num(&mut l, "pct_of_500", usd / DEPOSIT * 100.0);
    num(&mut l, "usd_lo", usd_lo);
    num(&mut l, "usd_hi", usd_hi);
    num(&mut l, "trades", ctx.per_grid(t.len()));
    num(
        &mut l,
        "wins",
        ctx.per_grid(t.iter().filter(|x| x.net > 0.0).count()),
    );
    num(
        &mut l,
        "worst_usd",
        t.iter().map(|x| usd_of(x)).fold(f64::NAN, f64::min),
    );
    num(&mut l, "dd_usd_mean", mean(&drawdowns));
    num(
        &mut l,
        "dd_usd_worst",
        drawdowns.iter().copied().fold(f64::NAN, f64::max),
    );
    put(&mut l, "months", join_or_dash(&months));
    (l, diff.iter().sum(), hi)
}

/// The counts of the fates of one side, a grid.
fn counts(ctx: &Ctx, items: &[Item], n: i64, strict: bool, sd: i8, books: &Answers) -> Line {
    let (mut crossed, mut resting, mut before, mut unknown, mut capped) = (0, 0, 0, 0, 0);
    let (mut better, mut fee, mut before_usd) = (Vec::new(), 0.0, 0.0);
    for i in items.iter().filter(|i| sd == 0 || i.trade.sd == sd) {
        match i.at(n, strict, books).1 {
            Fate::Unchanged => {}
            Fate::Crossed { px, capped: c } => {
                crossed += 1;
                capped += usize::from(c);
                better.push(f64::from(i.trade.sd) * (i.trade.p_in - px) / i.trade.p_in * 100.0);
                fee += i.trade.size * FEE_ADDED;
            }
            Fate::Resting { unknown: u } => {
                resting += 1;
                unknown += usize::from(u);
            }
            Fate::Before => {
                before += 1;
                before_usd += usd_of(&i.trade);
            }
        }
    }
    let mut l = Line::new();
    num(&mut l, "changed", ctx.per_grid(crossed + resting + before));
    num(&mut l, "crossed", ctx.per_grid(crossed));
    num(&mut l, "resting", ctx.per_grid(resting));
    num(&mut l, "closed_before_arrival", ctx.per_grid(before));
    num(&mut l, "closed_before_base_usd", before_usd / ctx.grids);
    num(&mut l, "unknown_entry_books", ctx.per_grid(unknown));
    num(&mut l, "capped_at_limit", ctx.per_grid(capped));
    num(
        &mut l,
        "improvement_med_pct",
        quantile(&sorted(better), 500),
    );
    num(&mut l, "taker_fee_added_usd", fee / ctx.grids);
    l
}

struct Set {
    name: &'static str,
    items: Vec<Item>,
}

/// The rows of one set: the base, then every delay, touch rule, bound and side.
fn set_lines(ctx: &Ctx, set: &Set, books: &Answers) -> (Vec<Line>, Reads) {
    let base = base_of(&set.items);
    let known = |sd: i8| {
        let of: Vec<&Item> = set
            .items
            .iter()
            .filter(|i| sd == 0 || i.trade.sd == sd)
            .collect();
        float(of.iter().filter(|i| i.known).count()) / float(of.len()) * 100.0
    };
    let mut lines = Vec::new();
    let mut read = Reads::default();
    let head = |n: i64, touch: &str, bound: &str, side: &str| {
        let mut l = Line::new();
        put(&mut l, "set", set.name);
        put(&mut l, "n_ms", n);
        put(&mut l, "touch", touch);
        put(&mut l, "bound", bound);
        put(&mut l, "side", side);
        l
    };
    for (side, sd) in SIDES {
        let mut l = head(0, "-", "base", side);
        l.append(&mut money(ctx, &base, &base, sd).0);
        l.append(&mut counts(ctx, &set.items, 0, false, sd, books));
        num(&mut l, "known_exit_pct", known(sd));
        lines.push(l);
    }
    for n in NS {
        for (touch, strict) in [("at", false), ("beyond", true)] {
            for (bound, zero) in [("as_base", false), ("as_0", true)] {
                let trades = variant(&set.items, n, strict, zero, books);
                for (side, sd) in SIDES {
                    let mut l = head(n, touch, bound, side);
                    let (mut m, diff, hi) = money(ctx, &trades, &base, sd);
                    l.append(&mut m);
                    l.append(&mut counts(ctx, &set.items, n, strict, sd, books));
                    num(&mut l, "known_exit_pct", known(sd));
                    lines.push(l);
                    if sd == 0 {
                        let [at, beyond] = &mut read;
                        let of = if strict { beyond } else { at };
                        of.push((n, zero, diff, hi));
                    }
                }
            }
        }
    }
    (lines, read)
}

/// The registered sentence (§ 6, MAIN 1): 250 ms, both bounds below zero with their bands.
fn sentence(read: &[(i64, bool, f64, f64)]) -> String {
    let at = |zero| {
        read.iter()
            .find(|r| r.0 == READ_AT && r.1 == zero)
            .map(|r| (r.2, r.3))
    };
    match (at(false), at(true)) {
        (Some((a, a_hi)), Some((b, b_hi))) if a_hi < 0.0 && b_hi < 0.0 => format!(
            "задержка 0,25 с стоит {:.1} $ (как в базе) - {:.1} $ (как 0)",
            -a, -b
        ),
        _ => "не видно".into(),
    }
}

pub fn run(args: &LateArgs) -> Result<()> {
    let clock = std::time::Instant::now();
    let spots: Vec<Spot> = read_spots(&args.names)?
        .into_iter()
        .filter(|s| s.id == args.main || s.id == args.five)
        .collect();
    ensure!(
        spots.len() == 2,
        "the names lack cell {} or {}",
        args.main,
        args.five
    );
    let data = load(
        &Args {
            runs: args.runs.clone(),
            names: args.names.clone(),
            walk: vec![args.walk.clone()],
            gap: GAP_FAST,
            gap_slow: GAP_SLOW,
            out: args.out.clone(),
            draws: args.draws,
            seed: args.seed,
            threads: args.threads,
        },
        &spots,
    )?;
    let fills_of = |id: u32| data.fills.get(&id).context("no fills of the cell");

    // the orders of both cells and their tape, a coin at a time
    let files: Vec<PathBuf> = args
        .runs
        .iter()
        .map(|d| d.join("blow-orders.tsv"))
        .collect();
    let mut rows = Vec::new();
    for file in par_map(&files, args.threads, |p| {
        read_rows(p, &[args.main, args.five])
    }) {
        rows.extend(file?);
    }
    let mut by_coin: BTreeMap<&str, Vec<&Row>> = BTreeMap::new();
    for r in &rows {
        by_coin.entry(&r.coin).or_default().push(r);
    }
    let mut coins: Vec<(&str, Vec<&Row>)> = by_coin.into_iter().collect();
    for c in &mut coins {
        c.1.sort_by_key(|r| r.t_blow);
    }
    // the heavy coins spread over the threads
    coins.sort_by_key(|c| std::cmp::Reverse(c.1.len()));
    let mut order: Vec<usize> = (0..coins.len()).collect();
    order.sort_by_key(|i| (i % args.threads.max(1), *i));
    let dealt: Vec<&(&str, Vec<&Row>)> = order.iter().filter_map(|&i| coins.get(i)).collect();
    let seen = par_map(&dealt, args.threads, |c| read_coin(&args.tape, c.0, &c.1));
    let mut of: HashMap<Key, (&Row, Seen)> = HashMap::new();
    let mut tape_rows: Vec<(&Row, Seen)> = Vec::new();
    for (c, list) in dealt.iter().zip(seen) {
        for (&row, s) in c.1.iter().zip(list) {
            tape_rows.push((row, s));
            if row.filled {
                of.insert(row.key(), (row, s));
            }
        }
    }
    let tape_secs = clock.elapsed().as_secs_f64();

    // the gap of a volume band: the walked lots of the base cell
    let mut by_band: HashMap<usize, Vec<f64>> = HashMap::new();
    let mut every = Vec::new();
    for f in fills_of(args.main)? {
        if let Some(w) = f.walk.filter(|_| f.trade.how != HOW_NETTED) {
            let gap = f.trade.net - w;
            by_band
                .entry(band_of(seen_of(&of, f)?.1.day_usd))
                .or_default()
                .push(gap);
            every.push(gap);
        }
    }
    ensure!(!every.is_empty(), "the walk holds no lot of the base cell");
    let any_gap = worst_quarter(every);
    let gaps: BTreeMap<usize, f64> = by_band
        .into_iter()
        .map(|(b, v)| (b, worst_quarter(v)))
        .collect();

    // the two sets
    let fixed = Gaps {
        fast: GAP_FAST,
        slow: GAP_SLOW,
    };
    // lots whose exit, put back at our own price, does not give the stored result
    let mut not_rebuilt = 0usize;
    let mut sets = Vec::new();
    for (name, id, least) in [
        ("M", args.main, f64::NEG_INFINITY),
        ("L5", args.five, args.five_pct),
    ] {
        let mut items = Vec::new();
        for f in fills_of(id)?
            .iter()
            .filter(|f| least == f64::NEG_INFINITY || f.max1s >= least)
        {
            let (row, seen) = seen_of(&of, f)?;
            let gap = gaps.get(&band_of(seen.day_usd)).copied().unwrap_or(any_gap);
            let model = f.trade.net;
            let exit = exit_of(&f.trade, model, f.walk, gap);
            let mut trade = f.trade.clone();
            trade.net = net_of(trade.sd, trade.p_in, MAKER_BPS, exit);
            let stored = f.walk.unwrap_or(model - gap);
            not_rebuilt += usize::from((trade.net - stored).abs() > 1e-9);
            items.push(Item {
                trade,
                exit,
                known: f.walk.is_some(),
                t_bounce: row.t_bounce,
                seen,
            });
        }
        sets.push(Set { name, items });
    }

    // the books at the arrivals of the touched trades
    let mut moments: BTreeSet<(String, i64)> = BTreeSet::new();
    for i in sets.iter().flat_map(|s| &s.items) {
        for n in NS {
            for strict in [false, true] {
                let arrive = i.t_bounce + n;
                if i.touched(strict).is_some_and(|at| at < arrive) && arrive <= i.trade.t_out {
                    moments.insert((i.trade.coin.clone(), arrive));
                }
            }
        }
    }
    let jobs = pipeline::jobs(
        moments
            .iter()
            .map(|(c, t)| (c.clone(), t.div_euclid(HOUR_MS), *t)),
    );
    let pass = pipeline::pass(&jobs, &args.books)?;
    pass.check()?;
    let mut books = Answers::new();
    for (job, hour) in jobs.iter().zip(&pass.hours) {
        for a in &hour.answers {
            books.insert((job.coin.clone(), a.t), a.book);
        }
    }

    let blocks: BTreeSet<i64> = sets
        .iter()
        .flat_map(|s| &s.items)
        .map(|i| block_of(i.trade.t_in))
        .collect();
    let first = blocks.first().copied().unwrap_or(0);
    let last = blocks.last().copied().unwrap_or(0);
    let ctx = Ctx {
        grids: float(data.grids),
        first,
        blocks: usize::try_from(last - first + 1).unwrap_or(0),
        draws: args.draws,
        seed: args.seed,
    };

    // gate: the base as `book rings` reads it (its fixed gap, the deposit over the whole cell), to set beside its stored rows
    let mut gate = Vec::new();
    for (name, id, least) in [
        ("M", args.main, f64::NEG_INFINITY),
        ("L5", args.five, args.five_pct),
    ] {
        let ts: Vec<Trade> = fills_of(id)?
            .iter()
            .filter(|f| least == f64::NEG_INFINITY || f.max1s >= least)
            .map(|f| f.at(View::Real, &fixed))
            .collect();
        for (side, sd) in SIDES {
            let t = taken(&ts, sd);
            let mut l = Line::new();
            put(&mut l, "set", name);
            put(&mut l, "side", side);
            num(&mut l, "trades", ctx.per_grid(t.len()));
            num(
                &mut l,
                "usd",
                t.iter().map(|x| usd_of(x)).sum::<f64>() / ctx.grids,
            );
            gate.push(l);
        }
    }

    let mut lines = Vec::new();
    let mut said = String::new();
    for set in &sets {
        let (l, read) = set_lines(&ctx, set, &books);
        lines.extend(l);
        for (touch, read) in ["at", "beyond"].iter().zip(&read) {
            said.push_str(&format!("{} {touch}: {}\n", set.name, sentence(read)));
        }
    }

    // the orders the engine took back in flight, a grid; no stored trade, no $
    let mut back = Vec::new();
    for (name, id, least) in [
        ("M", args.main, f64::NEG_INFINITY),
        ("L5", args.five, args.five_pct),
    ] {
        let of: Vec<&(&Row, Seen)> = tape_rows
            .iter()
            .filter(|(r, _)| r.cell == id && (least == f64::NEG_INFINITY || r.max1s >= least))
            .collect();
        for (side, sd) in SIDES {
            let of: Vec<&&(&Row, Seen)> =
                of.iter().filter(|(r, _)| sd == 0 || r.sd == sd).collect();
            let mut l = Line::new();
            put(&mut l, "set", name);
            put(&mut l, "side", side);
            num(&mut l, "orders", ctx.per_grid(of.len()));
            num(
                &mut l,
                "orders_taken_back",
                ctx.per_grid(of.iter().filter(|(_, s)| s.back > 0).count()),
            );
            num(
                &mut l,
                "take_backs",
                ctx.per_grid(of.iter().map(|(_, s)| s.back).sum()),
            );
            num(
                &mut l,
                "taken_back_never_filled",
                ctx.per_grid(of.iter().filter(|(r, s)| s.back > 0 && !r.filled).count()),
            );
            // in the same millisecond a robot may see the print before it sends
            for ms in [1, 10] {
                let seen: Vec<&&&(&Row, Seen)> = of
                    .iter()
                    .filter(|(_, s)| s.back_after.is_some_and(|a| a >= ms))
                    .collect();
                num(
                    &mut l,
                    format!("taken_back_{ms}ms"),
                    ctx.per_grid(seen.len()),
                );
                num(
                    &mut l,
                    format!("taken_back_{ms}ms_never_filled"),
                    ctx.per_grid(seen.iter().filter(|(r, _)| !r.filled).count()),
                );
            }
            put(
                &mut l,
                "no_tape",
                of.iter().filter(|(_, s)| s.no_tape).count(),
            );
            put(
                &mut l,
                "replay_other_bounce",
                of.iter()
                    .filter(|(r, s)| r.filled && !s.no_tape && !s.same_bounce)
                    .count(),
            );
            back.push(l);
        }
    }

    std::fs::create_dir_all(&args.out).with_context(|| format!("create {}", args.out.display()))?;
    for (name, l) in [
        ("line-late-res.tsv", &lines),
        ("gate.tsv", &gate),
        ("taken-back.tsv", &back),
    ] {
        let p = args.out.join(name);
        std::fs::write(&p, table(l)).with_context(|| format!("write {}", p.display()))?;
    }
    let gap_text: Vec<String> = gaps
        .iter()
        .map(|(b, g)| format!("band {b}: {:.2} bps", g * 1e4))
        .collect();
    let summary = format!(
        "{said}unknown exit: {} (any {:.2} bps)\nlots not rebuilt from their exit {not_rebuilt}\nbook moments {}, hours {}, fetched {}, without an answer {}\ntape {tape_secs:.1} s, all {:.1} s\n",
        gap_text.join(", "),
        any_gap * 1e4,
        moments.len(),
        jobs.len(),
        pass.fetched,
        moments.iter().filter(|m| !books.contains_key(*m)).count(),
        clock.elapsed().as_secs_f64()
    );
    std::fs::write(args.out.join("summary.txt"), &summary).context("write summary.txt")?;
    print!("{summary}");
    Ok(())
}

#[path = "flight.rs"]
pub mod flight;

#[cfg(test)]
#[path = "late_tests.rs"]
mod tests;
