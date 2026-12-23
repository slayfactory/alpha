//! `book backinside` (TK-1125, H-516, page PS-1528, a look): at the closes of the rule's 0.25-s bars after the fill, the open lots of cell
//! 1700 (= 1504) by where the price stands against the order's extreme, and what is left to win from there: held to the rule's own exit
//! against left at the first print of the exit's side from the close + 4 ms on. Both ends at the tape's price as the engine prices a market
//! exit (2 ticks against, the same fees); beside it the held end at the stored book's price. No rule is built here.
//!
//! Owner: «надо подумать чем отличается просто рост на 5% условно, откат, закол хая, и возврат обратно под палку, от оч сильного роста на
//! условные 5 процентов и потом импульсный перехай».

use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use super::noliq::boot;
use super::short::over_tape;
use super::{float, load_based, num, step_before, Lot, Table, FINE, GRIDS, R_USD};
use crate::wickentry::book::tsv;
use crate::wickentry::io::{parse_ticks, DaySteps};
use crate::wickentry::macd::{bar_end, bar_of};
use crate::wickentry::newhighs::event::{before, Minutes, Tape};
use crate::wickentry::tape::CoinTape;
use crate::wickentry::walk::{MK, TK};
use crate::wickwalk::num::f64_from_i64;

const CELL: u32 = 1700;
/// The cell's bars: `mo=125;mw=250`.
pub(crate) const BAR_OFF_MS: i64 = 125;
pub(crate) const BAR_MS: i64 = 250;
/// The cell's order flight and slip: `ml=4;mt=2`.
pub(crate) const FLIGHT_MS: i64 = 4;
const SLIP_TICKS: f64 = 2.0;
/// The moments, bar closes after the fill.
pub(crate) const BARS: [i64; 9] = [1, 2, 3, 4, 6, 8, 12, 20, 40];
/// The moment the lots checked by hand are taken at.
const HAND_BAR: usize = 3;
const HOUR_MS: i64 = 3_600_000;
const WILD_PCT: f64 = 3.0;
const STATES: [&str; 3] = ["inside", "beyond_under_half_stop", "beyond_over_half_stop"];

pub struct Args {
    pub runs: Vec<PathBuf>,
    pub walk: PathBuf,
    pub days: PathBuf,
    /// the engine's context root: `<month>/ticks.tsv`
    pub ticks: PathBuf,
    pub tape: PathBuf,
    pub out: PathBuf,
    pub draws: usize,
    pub seed: u64,
    pub threads: usize,
}

/// The `k`-th close of the rule's bars after the fill.
pub(crate) fn close_of(t_in: i64, k: i64) -> i64 {
    bar_end(bar_of(t_in, BAR_OFF_MS, BAR_MS), BAR_OFF_MS, BAR_MS) + (k - 1) * BAR_MS
}

/// The state at a close from the prints before it only: 0 inside the extreme, 1 beyond it by less than half of the stop, 2 by more.
/// `sd` = the lot's side (the blow ran against it). `None` without a print before the close.
pub(crate) fn state(
    t: &[i64],
    p: &[f64],
    close: i64,
    sd: i8,
    extreme: f64,
    stop_dist: f64,
) -> Option<usize> {
    let k = t.partition_point(|&x| x < close).checked_sub(1)?;
    let past = -f64::from(sd) * (p.get(k)? - extreme);
    Some(if past <= extreme.abs() * 1e-9 {
        0
    } else if past < 0.5 * stop_dist {
        1
    } else {
        2
    })
}

/// The first print at or after `from` that a market exit of a lot of side `sd` meets: a long sells into the bid (`bm`), a short buys.
pub(crate) fn exit_print(t: &[i64], bm: &[bool], from: i64, sd: i8) -> Option<usize> {
    let k = t.partition_point(|&x| x < from);
    (k..t.len()).find(|&i| bm.get(i).copied() == Some(sd > 0))
}

/// The net of a lot left by a market order on print price `px`, bps: the slip against it and both fees.
pub(crate) fn net_bps(sd: i8, p_in: f64, px: f64, tick: f64) -> f64 {
    let sd = f64::from(sd);
    sd * (px - sd * SLIP_TICKS * tick - p_in) / p_in * 1e4 - MK - TK
}

/// One lot at one moment.
#[derive(Clone, Copy, Debug, Default)]
struct At {
    open: bool,
    state: usize,
    r_left: f64,
    /// the best and the worst from the price left at, up to the rule's own exit, R
    mfe: f64,
    mae: f64,
    secs: f64,
    /// the left print's time less the close + 4 ms
    left_late_ms: i64,
    /// the close less the time of the print the state is read from
    seen_before_ms: i64,
}

#[derive(Clone, Debug, Default)]
struct Seen {
    read: bool,
    /// the held end recomputed from the tape, bps; NaN = no print
    held_tape_bps: f64,
    wild: Option<bool>,
    at: [At; BARS.len()],
    /// the prints and numbers of one moment, for the check by hand
    hand: String,
}

struct One<'a> {
    lot: &'a Lot,
    r_pct: f64,
    tick: f64,
}

/// $ of `bps` of the lot over the planned stop's 5 $.
fn r_of(l: &Lot, bps: f64) -> f64 {
    bps * l.size * 1e-4 / R_USD
}

fn look(tape: &mut CoinTape, x: &One) -> Seen {
    let l = x.lot;
    let from = l.t_blow - 2 * HOUR_MS;
    let to = l
        .t_out
        .max(close_of(l.t_in, BARS.last().copied().unwrap_or(0)) + FLIGHT_MS)
        + 60_000;
    let (s, v, bm) = tape.slice_usd_bm(from, to, l.t_blow - HOUR_MS);
    let mut out = Seen {
        held_tape_bps: f64::NAN,
        ..Seen::default()
    };
    if !s.ok || s.t.is_empty() {
        return out;
    }
    out.read = true;
    let px: Vec<f64> = s.pe8.iter().map(|&p| f64_from_i64(p) / 1e8).collect();
    let t = s.t.clone();
    if let Some(k) = exit_print(&t, &bm, l.t_out, l.sd) {
        if let Some(&p) = px.get(k) {
            out.held_tape_bps = net_bps(l.sd, l.p_in, p, x.tick);
        }
    }
    let win = Tape {
        t: s.t,
        p: s.pe8,
        v,
        ..Tape::default()
    };
    let end = l.t_blow - 1_000;
    if let Some(jr) = win.t.partition_point(|&q| q <= end).checked_sub(1) {
        let b = before(&win, &Minutes::build(&win), jr, end, -i64::from(l.sd));
        out.wild = b.moves[0].map(|m| m >= WILD_PCT);
    }
    let stop_dist = x.r_pct / 100.0 * l.p_in;
    for (i, (&bar, at)) in BARS.iter().zip(out.at.iter_mut()).enumerate() {
        let close = close_of(l.t_in, bar);
        if l.t_out <= close {
            continue;
        }
        let Some(st) = state(&t, &px, close, l.sd, l.extreme, stop_dist) else {
            continue;
        };
        let Some(k) = exit_print(&t, &bm, close + FLIGHT_MS, l.sd) else {
            continue;
        };
        let (Some(&left), Some(&t_left)) = (px.get(k), t.get(k)) else {
            continue;
        };
        let (mut hi, mut lo) = (0.0f64, 0.0f64);
        let a = t.partition_point(|&q| q < close);
        let b = t.partition_point(|&q| q <= l.t_out);
        for &p in px.get(a..b).unwrap_or(&[]) {
            let u = f64::from(l.sd) * (p - left);
            hi = hi.max(u);
            lo = lo.min(u);
        }
        let in_r = |u: f64| r_of(l, u / l.p_in * 1e4);
        let seen = t
            .partition_point(|&q| q < close)
            .checked_sub(1)
            .and_then(|k| t.get(k));
        *at = At {
            open: true,
            state: st,
            r_left: r_of(l, net_bps(l.sd, l.p_in, left, x.tick)),
            mfe: in_r(hi),
            mae: in_r(lo),
            secs: f64_from_i64(l.t_out - close) / 1e3,
            left_late_ms: t_left - close - FLIGHT_MS,
            seen_before_ms: seen.map_or(0, |&q| close - q),
        };
        if i == HAND_BAR {
            out.hand = hand(&t, &px, &bm, x, close, k, st);
        }
    }
    out
}

/// The numbers of a lot at one moment and the prints they are read from, as text.
fn hand(t: &[i64], p: &[f64], bm: &[bool], x: &One, close: i64, left: usize, st: usize) -> String {
    let l = x.lot;
    let mut s = format!(
        "# {} sd={} grid={} state={}\n# t_in={} p_in={} extreme={} stop_dist={:.10} tick={} size={} close={} t_out={} model_bps={:.4}\n",
        l.coin,
        l.sd,
        l.phase,
        STATES.get(st).copied().unwrap_or("-"),
        l.t_in,
        l.p_in,
        l.extreme,
        x.r_pct / 100.0 * l.p_in,
        x.tick,
        l.size,
        close,
        l.t_out,
        l.model_bps,
    );
    let a = t.partition_point(|&q| q < close).saturating_sub(4);
    let near_out = |q: i64| (q - l.t_out).abs() <= 2;
    for i in a..t.len() {
        let (Some(&q), Some(&price), Some(&side)) = (t.get(i), p.get(i), bm.get(i)) else {
            break;
        };
        if i <= left + 3 || near_out(q) {
            s.push_str(&format!(
                "{q}\t{price}\t{}\t{}\n",
                if side { "sell" } else { "buy" },
                if i == left { "left" } else { "" }
            ));
        }
        if q > l.t_out + 2 && i > left + 3 {
            break;
        }
    }
    s
}

struct Row<'a> {
    one: One<'a>,
    seen: Seen,
    fine: bool,
}

/// `ticks.tsv` of every month of the context root.
fn read_ticks(root: &Path) -> Result<HashMap<String, DaySteps>> {
    let mut out: HashMap<String, DaySteps> = HashMap::new();
    for e in std::fs::read_dir(root).with_context(|| format!("list {}", root.display()))? {
        let path = e?.path().join("ticks.tsv");
        if !path.exists() {
            continue;
        }
        let text = std::fs::read_to_string(&path)?;
        for (sym, days) in parse_ticks(&text)? {
            out.entry(sym).or_default().extend(days);
        }
    }
    ensure!(!out.is_empty(), "no ticks.tsv under {}", root.display());
    Ok(out)
}

/// The stop's distance of each lot of the cell, % of its price: (grid, coin, side, fill).
pub(super) fn read_stops(runs: &[PathBuf]) -> Result<HashMap<(u32, String, i8, i64), f64>> {
    let mut out = HashMap::new();
    for dir in runs {
        let (head, lines) = tsv::open(&dir.join("rr-lots.tsv"))?;
        let at = tsv::places(&head, ["cell", "phase", "coin", "sd", "t_in_ms", "r_pct"])?;
        for line in lines {
            let line = line?;
            let [cell, phase, coin, sd, t_in, r_pct] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(cell)? != CELL {
                continue;
            }
            out.insert(
                (
                    tsv::parse(phase)?,
                    coin.to_string(),
                    tsv::parse(sd)?,
                    tsv::parse(t_in)?,
                ),
                tsv::parse(r_pct)?,
            );
        }
    }
    Ok(out)
}

pub fn run(a: &Args) -> Result<()> {
    let (_, days, lots) = load_based(&a.runs, &a.walk, &a.days, CELL)?;
    let ticks = read_ticks(&a.ticks)?;
    let stops = read_stops(&a.runs)?;
    let mut no_tick = 0usize;
    let mut ones = Vec::new();
    for l in lots.iter().filter(|l| l.cell == CELL) {
        let r_pct = stops
            .get(&(l.phase, l.coin.clone(), l.sd, l.t_in))
            .copied()
            .with_context(|| format!("no stop for {} at {}", l.coin, l.t_in))?;
        let day = l.t_blow.div_euclid(86_400_000);
        let Some(&tick) = ticks.get(&l.coin).and_then(|d| d.get(&day)) else {
            no_tick += 1;
            continue;
        };
        ones.push(One {
            lot: l,
            r_pct,
            tick,
        });
    }
    ensure!(!ones.is_empty(), "no lot of cell {CELL}");
    let seen = over_tape(&a.tape, &ones, |x| &x.lot.coin, a.threads, look);
    let rows: Vec<Row> = ones
        .into_iter()
        .zip(seen)
        .map(|(one, seen)| Row {
            fine: step_before(one.lot, &days).is_some_and(|s| s < FINE),
            one,
            seen,
        })
        .collect();
    std::fs::create_dir_all(&a.out)?;
    gate(a, &rows, no_tick)?;
    tables(a, &rows)
}

/// The held end recomputed from the tape against the stored net, and the look-ahead margins.
fn gate(a: &Args, rows: &[Row], no_tick: usize) -> Result<()> {
    let mut t = Table::new("backinside-gate.tsv", "row value");
    let mut add = |name: &str, x: f64| t.push(&[name.into(), num(x)]);
    add("lots_a_grid", float(rows.len()) / GRIDS);
    add("lots_without_a_tick", float(no_tick));
    add(
        "tape_unread",
        float(rows.iter().filter(|r| !r.seen.read).count()),
    );
    let diff: Vec<(f64, f64)> = rows
        .iter()
        .map(|r| {
            let d = r.seen.held_tape_bps - r.one.lot.model_bps;
            (d, r_of(r.one.lot, d))
        })
        .collect();
    let off: Vec<&(f64, f64)> = diff
        .iter()
        .filter(|d| d.0.is_nan() || d.0.abs() > 1e-6)
        .collect();
    add("held_end_lots_that_differ", float(off.len()));
    add(
        "held_end_no_print",
        float(diff.iter().filter(|d| !d.0.is_finite()).count()),
    );
    let finite = || off.iter().filter(|d| d.0.is_finite());
    add(
        "held_end_max_abs_bps",
        finite().map(|d| d.0.abs()).fold(0.0, f64::max),
    );
    add(
        "held_end_sum_diff_r_all_lots",
        finite().map(|d| d.1).sum::<f64>(),
    );
    add(
        "held_end_max_abs_r",
        finite().map(|d| d.1.abs()).fold(0.0, f64::max),
    );
    let open = || {
        rows.iter()
            .flat_map(|r| r.seen.at.iter())
            .filter(|x| x.open)
    };
    add("lot_moments_open", float(open().count()));
    add(
        "state_print_min_ms_before_the_close",
        open()
            .map(|x| x.seen_before_ms)
            .min()
            .map_or(f64::NAN, f64_from_i64),
    );
    add(
        "left_print_min_ms_after_close_plus_4",
        open()
            .map(|x| x.left_late_ms)
            .min()
            .map_or(f64::NAN, f64_from_i64),
    );
    t.write(&a.out)?;
    let mut text = String::new();
    for st in 0..STATES.len() {
        let first = rows.iter().find(|r| {
            !r.seen.hand.is_empty() && r.seen.at.get(HAND_BAR).is_some_and(|x| x.state == st)
        });
        if let Some(r) = first {
            let x = r.seen.at[HAND_BAR];
            text.push_str(&r.seen.hand);
            text.push_str(&format!(
                "# r_left={:.6} r_held_tape={:.6} r_held_book={:.6} mfe={:.4} mae={:.4} secs={:.3}\n\n",
                x.r_left,
                r_of(r.one.lot, r.one.lot.model_bps),
                r.one.lot.r(),
                x.mfe,
                x.mae,
                x.secs,
            ));
        }
    }
    std::fs::write(a.out.join("backinside-hand.txt"), text)?;
    Ok(())
}

/// The mean of `x` over clusters drawn with replacement, `keys` = the cluster of each value.
fn drawn(keys: &[(&str, usize)], x: &[f64], draws: usize, seed: u64) -> [f64; 5] {
    let mut ids: BTreeMap<(&str, usize), usize> = BTreeMap::new();
    let of: Vec<usize> = keys
        .iter()
        .map(|&key| {
            let n = ids.len();
            *ids.entry(key).or_insert(n)
        })
        .collect();
    boot(ids.len(), draws, seed, |w| {
        let (mut sum, mut count) = (0.0, 0.0);
        for (&c, &x) in of.iter().zip(x) {
            let w = w.get(c).copied().unwrap_or(0.0);
            sum += x * w;
            count += w;
        }
        sum / count
    })
}

/// The mean of `x` and its wider band: by 3-day blocks or by coin-days.
fn banded(v: &[&Row], x: &[f64], draws: usize, seed: u64) -> [f64; 5] {
    let blocks: Vec<(&str, usize)> = v.iter().map(|r| ("", r.one.lot.block())).collect();
    let coin_days: Vec<(&str, usize)> = v
        .iter()
        .map(|r| (r.one.lot.coin.as_str(), r.one.lot.day()))
        .collect();
    let a = drawn(&blocks, x, draws, seed);
    let b = drawn(&coin_days, x, draws, seed);
    if a[3] >= b[3] {
        a
    } else {
        b
    }
}

fn avg(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / float(v.len())
}

/// What one group at one moment shows.
struct Cell {
    lots: f64,
    left: f64,
    held: f64,
    diff: [f64; 5],
    book: [f64; 5],
    mfe: f64,
    mae: f64,
    secs: f64,
}

fn cell(v: &[(&Row, At)], draws: usize, seed: u64) -> Cell {
    let rows: Vec<&Row> = v.iter().map(|x| x.0).collect();
    let left: Vec<f64> = v.iter().map(|x| x.1.r_left).collect();
    let held: Vec<f64> = v
        .iter()
        .map(|x| r_of(x.0.one.lot, x.0.one.lot.model_bps))
        .collect();
    let diff: Vec<f64> = held.iter().zip(&left).map(|(h, l)| h - l).collect();
    let book: Vec<f64> = v.iter().map(|x| x.0.one.lot.r() - x.1.r_left).collect();
    let band = |x: &[f64]| {
        if v.len() > 1 {
            banded(&rows, x, draws, seed)
        } else {
            [avg(x), f64::NAN, f64::NAN, f64::NAN, f64::NAN]
        }
    };
    let of = |g: &dyn Fn(&At) -> f64| avg(&v.iter().map(|x| g(&x.1)).collect::<Vec<_>>());
    Cell {
        lots: float(v.len()) / GRIDS,
        left: avg(&left),
        held: avg(&held),
        diff: band(&diff),
        book: band(&book),
        mfe: of(&|x| x.mfe),
        mae: of(&|x| x.mae),
        secs: of(&|x| x.secs),
    }
}

/// The coin that pushes the sum of held - left the furthest its own way.
fn best_coin(v: &[(&Row, At)]) -> Option<String> {
    let mut by: BTreeMap<&str, f64> = BTreeMap::new();
    for (r, at) in v {
        *by.entry(&r.one.lot.coin).or_default() += r_of(r.one.lot, r.one.lot.model_bps) - at.r_left;
    }
    let way = by.values().sum::<f64>().signum();
    by.into_iter()
        .max_by(|a, b| (a.1 * way).total_cmp(&(b.1 * way)))
        .map(|x| x.0.to_string())
}

/// The longest run of neighbouring moments that hold.
pub(crate) fn longest_run(holds: &[bool]) -> usize {
    let (mut best, mut run) = (0, 0);
    for &h in holds {
        run = if h { run + 1 } else { 0 };
        best = best.max(run);
    }
    best
}

type Keep = fn(&Row<'_>) -> bool;

const CUTS: [(&str, Keep); 7] = [
    ("all", |_| true),
    ("long", |r| r.one.lot.sd > 0),
    ("short", |r| r.one.lot.sd < 0),
    ("fine_step", |r| r.fine),
    ("wild", |r| r.seen.wild == Some(true)),
    ("not_wild", |r| r.seen.wild != Some(true)),
    ("without_best_coin", |_| true),
];

fn tables(a: &Args, rows: &[Row]) -> Result<()> {
    let mut t = Table::new(
        "backinside-states.tsv",
        "cut state bar ms_after_fill_max lots closed_before left_r held_r held_less_left lo hi se28 book_held_less_left book_lo book_hi mfe_r mae_r secs_left coin_dropped",
    );
    // (state, cut) -> per moment (mean, upper end)
    let mut read: BTreeMap<(usize, &str), Vec<(f64, f64)>> = BTreeMap::new();
    for (cut, keep) in CUTS {
        for (st, state) in STATES.iter().enumerate() {
            for (i, &bar) in BARS.iter().enumerate() {
                let kept: Vec<&Row> = rows.iter().filter(|r| r.seen.read && keep(r)).collect();
                let closed = kept
                    .iter()
                    .filter(|r| r.seen.at.get(i).is_none_or(|x| !x.open))
                    .count();
                let mut v: Vec<(&Row, At)> = kept
                    .iter()
                    .filter_map(|&r| r.seen.at.get(i).map(|&at| (r, at)))
                    .filter(|x| x.1.open && x.1.state == st)
                    .collect();
                let mut dropped = String::from("-");
                if cut == "without_best_coin" {
                    if let Some(coin) = best_coin(&v) {
                        v.retain(|x| x.0.one.lot.coin != coin);
                        dropped = coin;
                    }
                }
                let c = cell(&v, a.draws, a.seed);
                read.entry((st, cut))
                    .or_default()
                    .push((c.diff[0], c.diff[2]));
                t.push(&[
                    cut.into(),
                    (*state).into(),
                    bar.to_string(),
                    (bar * BAR_MS).to_string(),
                    num(c.lots),
                    num(float(closed) / GRIDS),
                    num(c.left),
                    num(c.held),
                    num(c.diff[0]),
                    num(c.diff[1]),
                    num(c.diff[2]),
                    num(2.8 * c.diff[3]),
                    num(c.book[0]),
                    num(c.book[1]),
                    num(c.book[2]),
                    num(c.mfe),
                    num(c.mae),
                    num(c.secs),
                    dropped,
                ]);
            }
        }
    }
    t.write(&a.out)?;
    let mut r = Table::new(
        "backinside-reading.tsv",
        "state moments_losing_by_band longest_run direction",
    );
    for (st, state) in STATES.iter().enumerate() {
        let of = |cut: &str| read.get(&(st, cut)).cloned().unwrap_or_default();
        let (all, long, short) = (of("all"), of("long"), of("short"));
        let holds: Vec<bool> = all
            .iter()
            .zip(long.iter().zip(&short))
            .map(|(a, (l, s))| a.1 < 0.0 && l.0 < 0.0 && s.0 < 0.0)
            .collect();
        let bars: Vec<String> = BARS
            .iter()
            .zip(&holds)
            .filter(|(_, &h)| h)
            .map(|(b, _)| b.to_string())
            .collect();
        let run = longest_run(&holds);
        r.push(&[
            (*state).into(),
            if bars.is_empty() {
                "-".into()
            } else {
                bars.join(",")
            },
            run.to_string(),
            if run >= 3 { "yes" } else { "no" }.into(),
        ]);
    }
    r.write(&a.out)
}
