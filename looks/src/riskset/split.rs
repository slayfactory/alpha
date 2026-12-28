//! `--stage split` (TK-1125 H-603, `kb/task/TK-1125/exit-split.md`): where the first part of a lot leaves and how much of it.
//! The histogram is the engine's (`macd.rs`: its state, its bars, its warm-up), on the lot's own grid: Z1 = it crosses zero to our
//! side, W = the first weaker bar after (today's exit), Z2 = it is back at zero. A part that leaves at a bar leaves at the bar's close
//! plus the flight as a taker at our side's print, the engine's 2 ticks against; a limit is the take's (a taker's print a whole step
//! past it, no more than the printed $). The stop stays or moves to the entry plus fees two flights after the first part's first fill.
//!
//! Owner: «попробуй потестить разные места / допустим первый выход там где 0 по гистограмме»

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::{load_charged, locked, tsv};
use alpha::wickentry::macd::{bar_end, bar_of, each_bar, MacdState};
use alpha::wickentry::walk::{stop_hit, MK, TK};
use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::CoinTape;
use anyhow::{anyhow, ensure, Context, Result};

use super::lots::{self, Lot, DAY_MS};
use super::money::{self, granted, n, Span, Trade, GRIDS};
use super::{books, exitwalk, late, row, walk, Args};

const BAR_MS: i64 = 250;
const PERIODS: (u32, u32, u32) = (12, 104, 42);
/// The engine's warm-up: 40 times the longest period, bars before the fill's bar.
const WARM_BARS: i64 = 40 * 104;
/// The taker exit's slippage, price steps (cell 1504, `mt=2`).
const SLIP_STEPS: f64 = 2.0;
/// The bars' offset of a grid, ms (cell 1504, `mo`).
pub(crate) fn offset(grid: u32) -> Result<i64> {
    match grid {
        0 => Ok(125),
        250 => Ok(187),
        500 => Ok(0),
        750 => Ok(62),
        _ => Err(anyhow!("no grid {grid}")),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Place {
    /// a limit this share of the price our way, in hundredths of a per cent
    Pct(u32),
    /// a limit at the stick's largest 1 s move over this
    Stick(u32),
    /// a limit at so many halves of the stop distance
    R(u32),
    Z1,
    /// Z1 only when the price there is in plus after fees
    Z1Plus,
    W,
    Z2,
}

/// One row: the parts that leave before the rest, where the rest leaves, and whether the stop moves.
#[derive(Clone, Debug)]
pub(super) struct Plan {
    pub(super) name: String,
    pub(super) parts: Vec<(f64, Place)>,
    pub(super) rest: Place,
    pub(super) moves: bool,
}

pub(super) fn plans() -> Vec<Plan> {
    let mut out = vec![Plan {
        name: "none".into(),
        parts: Vec::new(),
        rest: Place::W,
        moves: false,
    }];
    let places = [
        ("2%", Place::Pct(200)),
        ("2.5%", Place::Pct(250)),
        ("3%", Place::Pct(300)),
        ("stick/3", Place::Stick(3)),
        ("stick/2", Place::Stick(2)),
        ("1R", Place::R(2)),
        ("1.5R", Place::R(3)),
        ("2R", Place::R(4)),
        ("Z1", Place::Z1),
        ("Z1+", Place::Z1Plus),
    ];
    let shares = [
        ("1/3", 1.0 / 3.0),
        ("1/2", 0.5),
        ("2/3", 2.0 / 3.0),
        ("all", 1.0),
    ];
    let third = 1.0 / 3.0;
    for moves in [false, true] {
        let stop = if moves { "be" } else { "stays" };
        for (place, at) in places {
            for (share, x) in shares {
                out.push(Plan {
                    name: format!("{place} {share} {stop}"),
                    parts: vec![(x, at)],
                    rest: Place::W,
                    moves,
                });
            }
        }
        for (name, parts, rest) in [
            ("W 1/2 rest Z2", vec![(0.5, Place::W)], Place::Z2),
            (
                "2.5%/Z1/W thirds",
                vec![(third, Place::Pct(250)), (third, Place::Z1)],
                Place::W,
            ),
            (
                "Z1/W/Z2 thirds",
                vec![(third, Place::Z1), (third, Place::W)],
                Place::Z2,
            ),
        ] {
            out.push(Plan {
                name: format!("{name} {stop}"),
                parts,
                rest,
                moves,
            });
        }
    }
    // one step beyond the edge of the surface (said after the first read, before these rows' numbers)
    for (place, at) in [
        ("3R", Place::R(6)),
        ("1.5%", Place::Pct(150)),
        ("stick/1", Place::Stick(1)),
    ] {
        for (share, x) in [("1/2", 0.5), ("all", 1.0)] {
            out.push(Plan {
                name: format!("{place} {share} stays"),
                parts: vec![(x, at)],
                rest: Place::W,
                moves: false,
            });
        }
    }
    out
}

/// The prints of one lot's life and the bars' events on them.
pub(super) struct Path1 {
    pub(super) t: Vec<i64>,
    pub(super) p: Vec<f64>,
    /// the buyer was the maker
    pub(super) bm: Vec<bool>,
    /// the printed $
    pub(super) usd: Vec<f64>,
    /// (the bar's end, its close)
    pub(super) z1: Option<(i64, f64)>,
    pub(super) w: Option<i64>,
    pub(super) z2: Option<i64>,
}

/// The events of the histogram of one lot over prints that start at its warm-up.
pub(super) fn events(
    t: &[i64],
    p: &[f64],
    sd: f64,
    t_in: i64,
    off: i64,
) -> (Option<(i64, f64)>, Option<i64>, Option<i64>) {
    let b0 = bar_of(t_in, off, BAR_MS);
    let mut st = MacdState::new(PERIODS.0, PERIODS.1, PERIODS.2);
    let (mut z1, mut w, mut z2) = (None, None, None);
    let mut prev = 0.0;
    let mut armed = None;
    each_bar(
        t,
        p,
        off,
        BAR_MS,
        0,
        t.len().saturating_sub(1),
        |gb, close, _, _| {
            let h = st.push(close);
            if gb >= b0 {
                match armed {
                    None if sd * h > 0.0 && sd * prev <= 0.0 => {
                        armed = Some(gb);
                        z1 = Some((bar_end(gb, off, BAR_MS), close));
                    }
                    Some(a) if gb > a => {
                        if w.is_none() && sd * prev > 0.0 && sd * h < sd * prev {
                            w = Some(bar_end(gb, off, BAR_MS));
                        }
                        if sd * h <= 0.0 {
                            z2 = Some(bar_end(gb, off, BAR_MS));
                            return true;
                        }
                    }
                    _ => {}
                }
            }
            prev = h;
            false
        },
    );
    (z1, w, z2)
}

/// The first print from `from` at or through `level`.
fn trigger(x: &Path1, sd: f64, from: i64, level: f64) -> Option<i64> {
    let i = x.t.partition_point(|&t| t < from);
    (i..x.t.len())
        .find(|&k| x.p.get(k).is_some_and(|&p| stop_hit(sd, level, p)))
        .and_then(|k| x.t.get(k).copied())
}

/// The lot's fill print: the first print of the fill's ms strictly beyond its price on the side that fills it, else the first of
/// that ms or later.
pub(super) fn fill_print(x: &Path1, l: &Lot) -> usize {
    let sd = l.sign();
    let first = x.t.partition_point(|&t| t < l.t_in);
    (first..x.t.len())
        .take_while(|&q| x.t.get(q) == Some(&l.t_in))
        .find(|&q| {
            x.p.get(q)
                .is_some_and(|&p| sd * (l.p_in - p) > l.p_in * 1e-12)
                && x.bm.get(q).copied() == Some(sd > 0.0)
        })
        .unwrap_or(first)
}

/// The trigger of the stored stop as `book stop-news` leaves it: looked for from the lot's fill print (the first print of the fill's
/// ms strictly beyond its price on the side that fills it), its order not sent before the news of the fill.
pub(super) fn stored_stop(x: &Path1, l: &Lot) -> Option<i64> {
    let sd = l.sign();
    let fill = fill_print(x, l);
    (fill..x.t.len())
        .find(|&k| x.p.get(k).is_some_and(|&p| stop_hit(sd, l.stop_px, p)))
        .and_then(|k| x.t.get(k).copied())
        .map(|t| t.max(l.t_in + l.flight))
}

/// A market order decided at `at`: the first print of its own side from `at` plus the flight, `slip` against; the tape's end
/// takes what no print took.
pub(super) fn taker(x: &Path1, sd: f64, at: i64, d: i64, slip: f64) -> (i64, f64) {
    let i = x.t.partition_point(|&t| t < at.saturating_add(d));
    let k = (i..x.t.len())
        .find(|&k| x.bm.get(k).copied() == Some(sd > 0.0))
        .unwrap_or(x.t.len().saturating_sub(1));
    (
        x.t.get(k).copied().unwrap_or(at),
        x.p.get(k).copied().unwrap_or(f64::NAN) - sd * slip,
    )
}

/// The limit a share `frac` of the price our way, rounded away from the entry to a whole step.
pub(super) fn limit_at(l: &Lot, frac: f64) -> f64 {
    let steps = l.p_in * (1.0 + l.sign() * frac) / l.step;
    let whole = if l.sd > 0 {
        (steps - 1e-6).ceil()
    } else {
        (steps + 1e-6).floor()
    };
    whole * l.step
}

/// What one lot did under one plan.
pub(super) struct Done {
    /// (ms, $ freed, $ result)
    pub(super) pieces: Vec<(i64, f64, f64)>,
    /// how many of the pieces are the parts'; what follows is the rest
    pub(super) of_parts: usize,
    /// (which piece, the ms its market order reaches the book)
    pub(super) takers: Vec<(usize, i64)>,
    /// which parts filled, in the plan's order
    pub(super) filled: Vec<bool>,
    /// ms the rest was held past W (a rest that waits for Z2)
    pub(super) waited: Option<i64>,
}

pub(super) fn play(l: &Lot, x: &Path1, plan: &Plan, size: f64, max1s: f64) -> Done {
    let (sd, d) = (l.sign(), l.flight);
    let slip = SLIP_STEPS * l.step;
    let fee = (MK + TK) * 1e-4;
    let event = |p: Place| match p {
        Place::Z1 => x.z1.map(|z| z.0),
        Place::Z1Plus => {
            x.z1.filter(|z| sd * (z.1 / l.p_in - 1.0) > fee)
                .map(|z| z.0)
        }
        Place::W => x.w,
        Place::Z2 => x.z2,
        _ => None,
    };
    let price = |p: Place| match p {
        Place::Pct(c) => Some(limit_at(l, f64::from(c) / 1e4)),
        Place::Stick(k) => Some(limit_at(l, max1s / 100.0 / f64::from(k))),
        Place::R(halves) => Some(limit_at(l, l.stop_share() * f64::from(halves) / 2.0)),
        _ => None,
    };
    let stop = stored_stop(x, l);
    let be = l.p_in * (1.0 + sd * fee);
    // the trigger of whichever stop stands, the moved one from `moved` on
    let stopped = |moved: Option<i64>| -> Option<i64> {
        let m = moved.and_then(|from| trigger(x, sd, from, be));
        match (stop, m) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    };
    // the order sent first wins: a stop triggered before the bar's end takes the lot
    // (the print's ms, its price, the order's arrival)
    let exit = |sig: Option<i64>, st: Option<i64>| -> (i64, f64, i64) {
        let (at, wait) = match (st, sig) {
            (Some(k), Some(e)) if k < e => (k, d),
            (_, Some(e)) => (e, d),
            (Some(k), None) => (k, d),
            (None, None) => (x.t.last().copied().unwrap_or(l.t_in), 0),
        };
        let (t, px) = taker(x, sd, at, wait, slip);
        (t, px, at.saturating_add(wait))
    };
    let alive = |e: i64, st: Option<i64>| st.is_none_or(|k| k >= e);
    // the fills of a limit until `end`: (ms, coins)
    let limit_fills = |lim: f64, coins: f64, end: i64| -> Vec<(i64, f64)> {
        let mut left = coins;
        let mut out = Vec::new();
        let i = x.t.partition_point(|&t| t < l.t_in + 2 * d);
        for k in i..x.t.len() {
            let (Some(&t), Some(&p), Some(&bm)) = (x.t.get(k), x.p.get(k), x.bm.get(k)) else {
                break;
            };
            if t >= end || left <= 0.0 {
                break;
            }
            if bm == (l.sd < 0) && sd * (p - lim) >= l.step * (1.0 - 1e-6) {
                let got = x.usd.get(k).copied().unwrap_or(0.0) / p;
                let got = got.min(left);
                left -= got;
                out.push((t, got));
            }
        }
        out
    };
    let rest_event = event(plan.rest);
    // the first part's first fill, under the stored stop alone
    let first_fill = plan.parts.first().and_then(|&(share, place)| {
        if let Some(lim) = price(place) {
            let end = exit(rest_event, stop).0;
            limit_fills(lim, share * size / l.p_in, end)
                .first()
                .map(|f| f.0)
        } else {
            event(place)
                .filter(|&e| alive(e, stop))
                .map(|e| taker(x, sd, e, d, slip).0)
        }
    });
    let moved = first_fill.filter(|_| plan.moves).map(|t| t + 2 * d);
    let st = stopped(moved);
    let (t_rest, p_rest, a_rest) = exit(rest_event, st);
    let mut done = Done {
        pieces: Vec::new(),
        of_parts: 0,
        takers: Vec::new(),
        filled: Vec::new(),
        waited: None,
    };
    let taken = |usd: f64, px: f64| usd * (sd * (px / l.p_in - 1.0) - fee);
    let mut left = size;
    for &(share, place) in &plan.parts {
        let mut got_any = false;
        if let Some(lim) = price(place) {
            for (t, coins) in limit_fills(lim, share * size / l.p_in, t_rest) {
                let coins = coins.min(left / l.p_in);
                if coins <= 0.0 {
                    break;
                }
                left -= coins * l.p_in;
                got_any = true;
                let pnl = coins * sd * (lim - l.p_in) - coins * (lim + l.p_in) * MK * 1e-4;
                done.pieces.push((t, coins * l.p_in, pnl));
            }
        } else if let Some(e) = event(place).filter(|&e| alive(e, st)) {
            let usd = (share * size).min(left);
            if usd > 1e-9 {
                let (t, px) = taker(x, sd, e, d, slip);
                left -= usd;
                got_any = true;
                done.takers.push((done.pieces.len(), e + d));
                done.pieces.push((t, usd, taken(usd, px)));
            }
        }
        done.filled.push(got_any);
    }
    done.of_parts = done.pieces.len();
    if left > 1e-9 {
        done.takers.push((done.pieces.len(), a_rest));
        done.pieces.push((t_rest, left, taken(left, p_rest)));
        if plan.rest == Place::Z2 {
            done.waited = x.w.filter(|&w| alive(w, st)).map(|w| (t_rest - w).max(0));
        }
    }
    done
}

/// The prints of one lot from its warm-up to past Z2, or to past the stored stop where that comes first.
pub(super) fn read_path(source: &mut CoinTape, l: &Lot, off: i64) -> Path1 {
    let from = (bar_of(l.t_in, off, BAR_MS) - WARM_BARS) * BAR_MS + off;
    let mut reach = 600_000i64;
    loop {
        let (s, usd, bm) = source.slice_usd_bm(from, l.t_in + reach, from);
        let p: Vec<f64> = s.pe8.iter().map(|&v| f64_from_i64(v) / 1e8).collect();
        let (z1, w, z2) = events(&s.t, &p, l.sign(), l.t_in, off);
        let x = Path1 {
            t: s.t.to_vec(),
            p,
            bm,
            usd,
            z1,
            w,
            z2,
        };
        let end = x.z2.or_else(|| stored_stop(&x, l));
        let seen = end.is_some_and(|e| x.t.last().is_some_and(|&t| t >= e + 120_000));
        if seen || reach >= 3 * DAY_MS {
            return x;
        }
        reach *= 8;
    }
}

/// The lots of one book with what every plan did with each.
struct Played {
    lots: Vec<Lot>,
    /// `[lot][plan]`; a lot of no size has none
    done: Vec<Vec<Done>>,
    /// the price at Z1's bar close, % of the entry our way
    h_z1: Vec<Option<f64>>,
}

/// (grid, coin, side, the entry order's arrival) -> the stick's largest 1 s move, %
pub(crate) type Moves = HashMap<(u32, String, i8, i64), f64>;

pub(crate) fn moves(runs: &[std::path::PathBuf], cell: u32) -> Result<Moves> {
    let mut out = Moves::new();
    for run in runs {
        let (head, lines) = tsv::open(&run.join("blow-orders.tsv"))?;
        let at = tsv::places(
            &head,
            ["cell", "phase", "coin", "sd", "t_order_ms", "max1s_pct"],
        )?;
        for line in lines {
            let line = line?;
            let [c, grid, coin, sd, t, move_pct] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(c)? != cell {
                continue;
            }
            out.insert(
                (
                    tsv::parse(grid)?,
                    coin.to_string(),
                    tsv::parse(sd)?,
                    tsv::parse(t)?,
                ),
                tsv::parse(move_pct)?,
            );
        }
    }
    Ok(out)
}

/// A cell's lots with the stick's move of each; `print` = at the engine's price (the raw prints'), else at the stored usual-ruler
/// result.
pub(super) fn load(
    a: &Args,
    life: bool,
    print: bool,
    steps: &lots::Steps,
    said: &mut String,
) -> Result<(Vec<Lot>, Vec<f64>)> {
    // the 1 s life may stand in its own runs and walk (`--life-runs`, `--life-walk`), else in the live ones
    let (runs, walk, cell) = if life && !a.life_runs.is_empty() {
        (&a.life_runs, &a.life_walk, a.life_cell)
    } else {
        (
            &a.runs,
            &a.walk,
            if life { a.life_cell } else { a.base_cell },
        )
    };
    let walk = walk.as_ref().context("the walk of the runs")?;
    let days = a.days.as_ref().context("--days")?;
    let (first, last) = (money::day_of(a.from), money::day_of(a.to));
    let pool = a
        .pool_walk
        .as_ref()
        .map(|walk| alpha::wickentry::book::Pool {
            runs: a.pool_runs.clone(),
            walk: walk.clone(),
            cell: a.pool_cell,
        });
    let all = load_charged(runs, walk, days, pool.as_ref())?;
    let stops = lots::stops(runs, cell)?;
    let moves = moves(runs, cell)?;
    let dropped = row::drops(&a.drop)?;
    let (mut out, mut sticks, mut left_out) = (Vec::new(), Vec::new(), 0usize);
    for r in all.iter().filter(|r| r.cell == cell) {
        let day = r.t_in.div_euclid(DAY_MS);
        if r.coin == lots::DROPPED || day < first || day > last {
            continue;
        }
        let blow = r.t_blow.div_euclid(DAY_MS);
        let step = *steps
            .get(&(r.coin.clone(), blow - 1))
            .or_else(|| steps.get(&(r.coin.clone(), blow)))
            .with_context(|| format!("{} day {blow}: no price step", r.coin))?;
        let mut l = lots::from_recheck(r, &stops, step, step / r.p_in < 0.000_1)?;
        if row::is_dropped(&dropped, &l) {
            left_out += 1;
            continue;
        }
        if print {
            l.net = r.model_bps * 1e-4;
        }
        l.flight = a.flight_ms;
        let stick = *moves
            .get(&(r.phase, r.coin.clone(), r.sd, r.t_order))
            .with_context(|| format!("{} {}: no blow order", r.coin, r.t_in))?;
        out.push(l);
        sticks.push(stick);
    }
    ensure!(!out.is_empty(), "cell {cell}: no lot on the days");
    let _ = writeln!(said, "cell {cell}\tlots {}\tdropped {left_out}", out.len());
    Ok((out, sticks))
}

/// What one thread made of a lot: its number, what every plan did, h at Z1.
type Got = (usize, Vec<Done>, Option<f64>);

/// Every plan over every lot, a coin after a coin.
fn play_all(
    a: &Args,
    mut lots: Vec<Lot>,
    sticks: &[f64],
    ruled: bool,
    plans: &[Plan],
) -> Result<Played> {
    let last = money::day_of(a.to);
    let (hours, fetched, absent) = books::mark(&mut lots, &a.store, a.threads, a.stored_only)?;
    println!("books\tcoin_hours {hours}\tfetched {fetched}\tabsent {absent}");
    // the reference's takes: the stored exit and the 2.5 % of the stored reading
    walk::prints(&mut lots, &a.tape, last, a.threads)?;
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, l) in lots.iter().enumerate() {
        by.entry(l.coin.as_str()).or_default().push(i);
    }
    let mut groups: Vec<Vec<(&str, Vec<usize>)>> =
        (0..a.threads.max(1)).map(|_| Vec::new()).collect();
    let count = groups.len();
    for (k, (coin, mut v)) in by.into_iter().enumerate() {
        v.sort_by_key(|&i| lots.get(i).map_or(0, |l| l.t_in));
        if let Some(g) = groups.get_mut(k % count) {
            g.push((coin, v));
        }
    }
    let (lots_ref, tape): (&[Lot], &Path) = (&lots, &a.tape);
    let parts: Vec<Vec<Got>> = std::thread::scope(|scope| {
        let running: Vec<_> = groups
            .into_iter()
            .map(|group| {
                scope.spawn(move || -> Result<Vec<Got>> {
                    let mut out = Vec::new();
                    for (coin, list) in group {
                        let mut source = CoinTape::with_last_day(tape, coin, last);
                        for i in list {
                            let l = lots_ref.get(i).context("no lot")?;
                            let size = l.size * if ruled { money::scale(l) } else { 1.0 };
                            if size <= 0.0 {
                                out.push((i, Vec::new(), None));
                                continue;
                            }
                            let x = read_path(&mut source, l, offset(l.grid)?);
                            ensure!(!x.t.is_empty(), "{coin} {}: no print", l.t_in);
                            let stick = sticks.get(i).copied().context("no stick")?;
                            let done = plans.iter().map(|p| play(l, &x, p, size, stick)).collect();
                            // of the lots still open at the zero alone
                            let open = stored_stop(&x, l);
                            let h =
                                x.z1.filter(|z| open.is_none_or(|k| k >= z.0))
                                    .map(|z| l.sign() * (z.1 / l.p_in - 1.0) * 100.0);
                            out.push((i, done, h));
                        }
                    }
                    Ok(out)
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow!("a tape reader failed"))?)
            .collect::<Result<Vec<_>>>()
    })?;
    let mut done: Vec<Vec<Done>> = (0..lots.len()).map(|_| Vec::new()).collect();
    let mut h_z1 = vec![None; lots.len()];
    for (i, d, h) in parts.into_iter().flatten() {
        if let Some(x) = done.get_mut(i) {
            *x = d;
        }
        if let Some(x) = h_z1.get_mut(i) {
            *x = h;
        }
    }
    Ok(Played { lots, done, h_z1 })
}

/// The trades of one deposit on the fine step, the 500 $ rule taken: `side` 0 = long and short in one deposit, else that side alone
/// with a deposit of its own. `plan` = (a long's, a short's).
fn trades_of(b: &Played, plan: (usize, usize), side: i8, ruled: bool) -> Vec<Trade<'_>> {
    granted(
        b.lots
            .iter()
            .zip(&b.done)
            .filter(|(l, _)| l.fine && (side == 0 || l.sd == side))
            .filter_map(|(l, d)| {
                let d = d.get(of_side(plan, l))?;
                let size = l.size * if ruled { money::scale(l) } else { 1.0 };
                Some(money::made(l, size, &d.pieces))
            })
            .collect(),
    )
}

fn of_side(plan: (usize, usize), l: &Lot) -> usize {
    if l.sd > 0 {
        plan.0
    } else {
        plan.1
    }
}

/// Every market order of the pieces of some plans with what the vendor's book would have given it, at two moments: the ms of the print
/// the reader took (the project's `book walk`: the same moment, another price) and the ms the order reaches the book.
struct Walked {
    /// (lot, plan, piece, the print's $ result)
    of: Vec<(usize, usize, usize, f64)>,
    /// the print's moment for every order, then the arrival's for every order
    prices: Vec<exitwalk::Price>,
    said: String,
    /// `coin <tab> ms` of every order's two moments: the list `book warm` reads
    moments: String,
}

fn walk_book(a: &Args, b: &Played, plans: &[usize]) -> Result<Walked> {
    let (mut at_print, mut at_arrival, mut of) = (Vec::new(), Vec::new(), Vec::new());
    for (i, (l, done)) in b.lots.iter().zip(&b.done).enumerate() {
        for &k in plans {
            let Some(d) = done.get(k) else {
                continue;
            };
            for &(j, arrival) in &d.takers {
                let Some(p) = d.pieces.get(j) else {
                    continue;
                };
                // the print's price back out of the piece: its result, the fee and the 2 ticks
                let fee = (MK + TK) * 1e-4;
                let print =
                    l.p_in * (1.0 + l.sign() * (p.2 / p.1 + fee)) + l.sign() * SLIP_STEPS * l.step;
                let order = |at: i64| exitwalk::Order {
                    coin: l.coin.clone(),
                    at,
                    sell: l.sd > 0,
                    coins: p.1 / l.p_in,
                    step: l.step,
                    print,
                };
                at_print.push(order(p.0));
                at_arrival.push(order(arrival));
                of.push((i, k, j, p.2));
            }
        }
    }
    let count = of.len();
    at_print.append(&mut at_arrival);
    let mut moments = String::from("coin\tms\n");
    for q in &at_print {
        let _ = writeln!(moments, "{}\t{}", q.coin, q.at);
    }
    let (prices, hours, fetched, absent) = exitwalk::prices(&at_print, &a.store, a.threads)?;
    let none = |v: &[exitwalk::Price]| v.iter().filter(|p| p.is_none()).count();
    let past = |v: &[exitwalk::Price]| v.iter().filter(|p| p.is_some_and(|x| !x.1)).count();
    let (first, second) = prices.split_at(count.min(prices.len()));
    let said = format!(
        "orders {count}\tcoin_hours {hours}\tfetched {fetched}\tabsent {absent}\tat_print: no_book {} past_500_steps {}\tat_arrival: no_book {} past_500_steps {}",
        none(first),
        past(first),
        none(second),
        past(second)
    );
    Ok(Walked {
        of,
        prices,
        said,
        moments,
    })
}

/// Every walked piece at the price of one of the two moments; a piece with no book keeps the print's.
fn reprice(b: &mut Played, w: &Walked, arrival: bool) {
    let fee = (MK + TK) * 1e-4;
    let from = if arrival { w.of.len() } else { 0 };
    for (&(i, k, j, print), price) in w.of.iter().zip(w.prices.iter().skip(from)) {
        let Some(l) = b.lots.get(i) else {
            continue;
        };
        let (sd, p_in) = (l.sign(), l.p_in);
        if let Some(p) = b
            .done
            .get_mut(i)
            .and_then(|d| d.get_mut(k))
            .and_then(|d| d.pieces.get_mut(j))
        {
            p.2 = price.map_or(print, |(px, _)| p.1 * (sd * (px / p_in - 1.0) - fee));
        }
    }
}

/// The lots where the plan's own reading parts from the stored one by more than a cent: (lots, count, largest $, sum $).
fn gate(b: &Played, plan: usize, ruled: bool, take: bool) -> (usize, usize, f64, f64) {
    let (mut all, mut off, mut most, mut sum) = (0usize, 0usize, 0.0f64, 0.0f64);
    for (l, d) in b.lots.iter().zip(&b.done) {
        let (Some(d), Some(stored)) = (d.get(plan), money::trade(l, ruled, take, 0)) else {
            continue;
        };
        let mine: f64 = d.pieces.iter().map(|p| p.2).sum();
        let diff = mine - stored.pnl;
        all += 1;
        sum += diff;
        most = most.max(diff.abs());
        if diff.abs() > 0.01 {
            off += 1;
        }
    }
    (all, off, most, sum)
}

/// The first 400 lots of a book whose own exit is not the stored one.
fn apart_of(book: &str, b: &Played, plan: usize, ruled: bool) -> String {
    let mut out = String::new();
    let mut count = 0;
    for (l, d) in b.lots.iter().zip(&b.done) {
        let (Some(d), Some(stored)) = (d.get(plan), money::trade(l, ruled, false, 0)) else {
            continue;
        };
        let mine: f64 = d.pieces.iter().map(|p| p.2).sum();
        let Some(last) = d.pieces.last() else {
            continue;
        };
        if (mine - stored.pnl).abs() <= 0.01 || count >= 400 {
            continue;
        }
        count += 1;
        let _ = writeln!(
            out,
            "{book}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{}\t{:.3}",
            l.coin,
            l.sd,
            l.grid,
            l.t_in,
            l.p_in,
            l.stop_px,
            l.step,
            l.t_out,
            l.net * 1e4,
            last.0,
            mine / stored.size * 1e4
        );
    }
    out
}

fn quantile_of(mut v: Vec<f64>, q: usize) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len().saturating_sub(1) * q / 100)
        .copied()
        .unwrap_or(f64::NAN)
}

const HEAD: &str = "book\trow\tside\tusd\ttrades\tfall\tfall5\tminus\tpm\twin_loss\twon\tworst\tover10\tvs_none\tnone5\tnone50\tnone95\tvs_half\thalf5\thalf50\thalf95\tdfall_half\tdf5\tdf50\tdf95\tpart1\tpart2\tz1_share\th_z1_q25\th_z1_med\th_z1_q75\twait_med_ms\twait_p90_ms\tpart_usd\trest_usd\tpart_pct\trest_pct\tmonths\n";

/// A row: its name, (a long's plan, a short's), the deposits it is read in.
type Row = (String, (usize, usize), &'static [(i8, &'static str)]);

const SIDES: &[(i8, &str)] = &[(0, "all"), (1, "long"), (-1, "short")];

/// Every plan in the three deposits, then the mixes `long|short` in the one deposit.
fn rows(plans: &[Plan], mix: &[String]) -> Result<Vec<Row>> {
    let at = |name: &str| {
        plans
            .iter()
            .position(|p| p.name == name)
            .with_context(|| format!("no plan {name}"))
    };
    let mut out: Vec<Row> = plans
        .iter()
        .enumerate()
        .map(|(k, p)| (p.name.clone(), (k, k), SIDES))
        .collect();
    for m in mix {
        let (long, short) = m.split_once('|').context("--mix long|short")?;
        out.push((
            format!("long {long} + short {short}"),
            (at(long)?, at(short)?),
            &[(0, "all")],
        ));
    }
    Ok(out)
}

fn table(
    span: &Span,
    book: &str,
    b: &Played,
    ruled: bool,
    plans: &[Plan],
    rows: &[Row],
    out: &mut String,
) -> Result<()> {
    let at = |name: &str| {
        plans
            .iter()
            .position(|p| p.name == name)
            .with_context(|| format!("no plan {name}"))
    };
    let (none, half) = (at("none")?, at("2.5% 1/2 stays")?);
    let order = late::draws(span.days.div_ceil(3));
    let index: HashMap<usize, usize> = b
        .lots
        .iter()
        .enumerate()
        .map(|(i, l)| (std::ptr::from_ref(l) as usize, i))
        .collect();
    for (name, plan, sides) in rows {
        for &(side, side_name) in *sides {
            let v = trades_of(b, *plan, side, ruled);
            let ls = trades_of(b, (none, none), side, ruled);
            let lst = trades_of(b, (half, half), side, ruled);
            let mine: Vec<&Trade> = v.iter().collect();
            let base: Vec<&Trade> = ls.iter().collect();
            let halves: Vec<&Trade> = lst.iter().collect();
            let s = money::sums(span, &mine);
            let [l5, l50, l95] = money::band(span, &mine, &base);
            let [h5, h50, h95] = money::band(span, &mine, &halves);
            let (a, c) = (late::blocks(span, &mine), late::blocks(span, &halves));
            let [f5, f50, f95] = late::quantiles(
                order
                    .iter()
                    .map(|o| late::path(&a, o).1 - late::path(&c, o).1)
                    .collect(),
            );
            let fall = late::fall_of(&mine);
            let wins = mine.iter().filter(|t| t.pnl > 0.0).count();
            let big = mine.iter().filter(|t| t.pnl > 10.0).count();
            let lots_of: Vec<usize> = mine
                .iter()
                .filter_map(|t| index.get(&(std::ptr::from_ref(t.l) as usize)).copied())
                .collect();
            let done = |i: &usize| {
                let l = b.lots.get(*i)?;
                b.done.get(*i).and_then(|d| d.get(of_side(*plan, l)))
            };
            let part = |j: usize| {
                let got = lots_of
                    .iter()
                    .filter(|i| done(i).is_some_and(|d| d.filled.get(j) == Some(&true)))
                    .count();
                n(got) / n(lots_of.len().max(1))
            };
            let z: Vec<f64> = lots_of
                .iter()
                .filter_map(|&i| b.h_z1.get(i).copied().flatten())
                .collect();
            let waits: Vec<f64> = lots_of
                .iter()
                .filter_map(|i| done(i).and_then(|d| d.waited))
                .map(f64_from_i64)
                .collect();
            // ($ freed, $ result) of the parts and of the rest, over the lots the deposit took
            let mut sum = [(0.0, 0.0); 2];
            for d in lots_of.iter().filter_map(done) {
                for (k, p) in d.pieces.iter().enumerate() {
                    if let Some(x) = sum.get_mut(usize::from(k >= d.of_parts)) {
                        x.0 += p.1;
                        x.1 += p.2;
                    }
                }
            }
            let [(part_in, part_usd), (rest_in, rest_usd)] = sum;
            let pct = |usd: f64, put: f64| {
                if put > 0.0 {
                    100.0 * usd / put
                } else {
                    0.0
                }
            };
            let _ = write!(out, "{book}\t{name}\t{side_name}");
            for x in [
                s.usd,
                s.trades,
                fall,
                late::five_deepest(&mine),
                s.minus,
                (s.usd - s.minus) / -s.minus,
                s.win_loss,
                n(wins) / n(mine.len().max(1)),
                s.worst,
                n(big) / n(GRIDS.len()),
                s.usd - money::sums(span, &base).usd,
                l5,
                l50,
                l95,
                s.usd - money::sums(span, &halves).usd,
                h5,
                h50,
                h95,
                fall - late::fall_of(&halves),
                f5,
                f50,
                f95,
                part(0),
                part(1),
                n(z.len()) / n(lots_of.len().max(1)),
                quantile_of(z.clone(), 25),
                quantile_of(z.clone(), 50),
                quantile_of(z.clone(), 75),
                quantile_of(waits.clone(), 50),
                quantile_of(waits.clone(), 90),
                part_usd / n(GRIDS.len()),
                rest_usd / n(GRIDS.len()),
                pct(part_usd, part_in),
                pct(rest_usd, rest_in),
            ] {
                let _ = write!(out, "\t{x:.3}");
            }
            let said: Vec<String> = late::months(&mine)
                .iter()
                .map(|(m, usd)| format!("{m}:{usd:.1}"))
                .collect();
            let _ = writeln!(out, "\t{}", said.join(","));
        }
    }
    Ok(())
}

pub fn run(a: &Args) -> Result<String> {
    locked(a.from, a.to, a.opened.as_deref())?;
    ensure!(!a.runs.is_empty(), "--runs, --walk, --days");
    let steps = lots::steps(&a.ticks)?;
    let (first, last) = (money::day_of(a.from), money::day_of(a.to));
    let span = Span {
        first,
        days: usize::try_from(last - first + 1).unwrap_or(1),
    };
    let plans = plans();
    let rows = rows(&plans, &a.mix)?;
    let mut said = format!("days\t{} .. {}\tplans {}\n", a.from, a.to, plans.len());
    let mut out = String::from(HEAD);
    let mut apart = String::from(
        "book\tcoin\tsd\tgrid\tt_in\tp_in\tstop_px\tstep\tstored_t_out\tstored_bps\tmine_t_out\tmine_bps\n",
    );
    for (book, life, ruled) in [("LS", true, true), ("live", false, false)] {
        let (lots, sticks) = load(a, life, true, &steps, &mut said)?;
        let mut b = play_all(a, lots, &sticks, ruled, &plans)?;
        let none = plans
            .iter()
            .position(|p| p.name == "none")
            .context("none")?;
        let half = plans
            .iter()
            .position(|p| p.name == "2.5% 1/2 stays")
            .context("half")?;
        apart.push_str(&apart_of(book, &b, none, ruled));
        for (name, plan, take) in [("no first part", none, false), ("2.5% half", half, true)] {
            let (all, off, most, sum) = gate(&b, plan, ruled, take);
            let _ = writeln!(
                said,
                "gate\t{book}\t{name}\tlots {all}\tapart {off}\tlargest {most:.3}\tsum {sum:.3}"
            );
        }
        table(&span, book, &b, ruled, &plans, &rows, &mut out)?;
        if !a.walked.is_empty() {
            // the reference rows beside the asked ones, so each is read against its own walked base
            let mut keep = vec!["none".to_string(), "2.5% 1/2 stays".to_string()];
            keep.extend(a.walked.iter().cloned());
            let mut asked: Vec<Row> = Vec::new();
            for name in &keep {
                let row = rows
                    .iter()
                    .find(|r| r.0 == *name)
                    .with_context(|| format!("--walked {name}: no such row"))?;
                if !asked.iter().any(|r| r.0 == *name) {
                    asked.push(row.clone());
                }
            }
            let mut used: Vec<usize> = asked.iter().flat_map(|r| [r.1 .0, r.1 .1]).collect();
            used.sort_unstable();
            used.dedup();
            let walked = walk_book(a, &b, &used)?;
            let _ = writeln!(said, "walked\t{book}\t{}", walked.said);
            let list = a.out.join(format!("exit-moments-{book}.tsv"));
            std::fs::write(&list, &walked.moments).context("write the moments")?;
            for (arrival, label) in [(false, "walked"), (true, "walked at arrival")] {
                reprice(&mut b, &walked, arrival);
                table(
                    &span,
                    &format!("{book} {label}"),
                    &b,
                    ruled,
                    &plans,
                    &asked,
                    &mut out,
                )?;
            }
        }
    }
    for (name, body) in [
        ("split.tsv", &out),
        ("split-gate.txt", &said),
        ("split-apart.tsv", &apart),
    ] {
        std::fs::write(a.out.join(name), body).with_context(|| format!("write {name}"))?;
    }
    Ok(said)
}
