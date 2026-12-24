//! `book delay` (TK-1125, H-497): the delay curve of the live rule. Cells that differ from 1504 by the delay of the entry order (`bf`) and of
//! the exit orders (`ml`, the stop's and the signal's) only. Without `--walk` the blind part: counts, the check that every delay arrives where
//! it should, the blows of the jumping delay; no $ is read. With `--walk`: the books of every cell on one 500 $ deposit (the formulas of the
//! re-check map, `recheck.rs`), their bands, the two numbers for the decision and the delay that jumps (cells joined blow by blow).
//!
//! The live cell's exit is `riskexit::walk`: the stop is watched from the fill's own print (no time to learn of the fill, the same in every
//! cell), its order and the MACD's fill at the first print of their own side `ml` after the trigger.
//!
//! Owner: «почему 50мс. у нас же задержка 4мс расширенная и можно подумать над снижением до 2 мс если это чето даст» · «рассчет на то что
//! после тестов я встану в колокацию. и 4мс даже длинная задержка для колокации».

use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use super::short::over_tape;
use super::{
    blocks_of, float, grant, in_set, load_based, matched, minus, num, quantile, read_days,
    resample, step_before, tsv, Days, Lot, Read, Set, Table, DEPOSIT, DROPPED, GRIDS, R_USD, SETS,
};

pub const BASE: u32 = 1504;
/// The bar of the exit's MACD, ms.
const BAR_MS: i64 = 250;
/// (cell, row, entry delay ms, exit delay ms)
pub const CELLS: [(u32, &str, i64, i64); 16] = [
    (1801, "all", 1, 1),
    (1802, "all", 2, 2),
    (1803, "all", 3, 3),
    (BASE, "all", 4, 4),
    (1805, "all", 5, 5),
    (1806, "all", 6, 6),
    (1808, "all", 8, 8),
    (1812, "all", 12, 12),
    (1820, "all", 20, 20),
    (1840, "all", 40, 40),
    (1902, "entry", 2, 4),
    (1908, "entry", 8, 4),
    (1920, "entry", 20, 4),
    (2002, "exit", 4, 2),
    (2008, "exit", 4, 8),
    (2020, "exit", 4, 20),
];
/// PS-1518 row 4 (a): the share of the blows at `d` in the mix.
const SHARE: f64 = 0.1;
/// Row 4 (b): the blows with this many prints of the coin and more in the last `BURST_MS` before the send.
const BURST_PRINTS: usize = 1_000;
const BURST_MS: i64 = 24;
/// Beside it (invented): the tenth with the most prints in the last `CROWD_MS`.
const CROWD_MS: i64 = 100;
/// (rule, the cell the slow blows take their lots from; `None` = no lot at all)
const JUMPS: [(&str, Option<u32>); 4] = [
    ("burst_at_8", Some(1808)),
    ("burst_at_20", Some(1820)),
    ("burst_no_lot", None),
    ("tenth_at_20_invented", Some(1820)),
];
/// The pseudo cell of a joined set.
const JOINED: u32 = 9000;

pub struct Args {
    pub runs: Vec<PathBuf>,
    pub days: PathBuf,
    /// none = the blind part
    pub walk: Option<PathBuf>,
    pub tape: PathBuf,
    pub out: PathBuf,
    pub draws: usize,
    pub seed: u64,
    pub threads: usize,
}

fn cell_of(cell: u32) -> Option<(u32, &'static str, i64, i64)> {
    CELLS.iter().copied().find(|c| c.0 == cell)
}

#[derive(Clone, Debug)]
pub(super) struct Order {
    pub(super) cell: u32,
    pub(super) phase: u32,
    pub(super) job: String,
    pub(super) coin: String,
    pub(super) sd: i8,
    pub(super) t_blow: i64,
    pub(super) t_send: i64,
    pub(super) t_order: i64,
    pub(super) t_gone: i64,
    pub(super) filled: bool,
    pub(super) rejected: u32,
    pub(super) price: f64,
    /// the engine's word for how the order ended (`blow-orders.tsv` `gone`)
    pub(super) gone: String,
    pub(super) extreme: f64,
    /// `bh=1` runs: the reference print's time and the end of the side (`ref_ms`, `end_ms`); 0 = a run without them
    pub(super) t_ref: i64,
    pub(super) t_end: i64,
}

pub(super) fn read_orders(runs: &[PathBuf], keep: impl Fn(u32) -> bool) -> Result<Vec<Order>> {
    let mut out = Vec::new();
    for dir in runs {
        let (head, lines) = tsv::open(&dir.join("blow-orders.tsv"))?;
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
            ],
        )?;
        let more = tsv::places(&head, ["rejected", "extreme"])?;
        let state = tsv::places(&head, ["ref_ms", "end_ms"]).ok();
        for line in lines {
            let line = line?;
            let [cell, phase, job, coin, sd, t_blow, t_send, t_order, t_gone, gone, price] =
                tsv::fields(&line, &at)?;
            let cell: u32 = tsv::parse(cell)?;
            if !keep(cell) || coin == DROPPED {
                continue;
            }
            let [rejected, extreme] = tsv::fields(&line, &more)?;
            let [t_ref, t_end] = match &state {
                Some(at) => tsv::fields(&line, at)?,
                None => ["0", "0"],
            };
            out.push(Order {
                cell,
                phase: tsv::parse(phase)?,
                job: job.to_string(),
                coin: coin.to_string(),
                sd: tsv::parse(sd)?,
                t_blow: tsv::parse(t_blow)?,
                t_send: tsv::parse(t_send)?,
                t_order: tsv::parse(t_order)?,
                t_gone: tsv::parse(t_gone)?,
                filled: gone == "filled",
                rejected: tsv::parse(rejected)?,
                price: tsv::parse(price)?,
                gone: gone.to_string(),
                extreme: tsv::parse(extreme)?,
                t_ref: tsv::parse(t_ref)?,
                t_end: tsv::parse(t_end)?,
            });
        }
    }
    Ok(out)
}

/// A lot of `rr-lots.tsv` with its order: how it left and its stop's distance.
#[derive(Clone, Debug)]
pub(super) struct Held {
    pub(super) lot: Lot,
    pub(super) end: String,
    pub(super) r_pct: f64,
}

pub(super) fn read_lots(
    runs: &[PathBuf],
    orders: &[Order],
    days: &Days,
    keep: impl Fn(u32) -> bool,
) -> Result<Vec<Held>> {
    let by: HashMap<(u32, u32, &str, &str, i8, i64), &Order> = orders
        .iter()
        .filter(|o| o.filled)
        .map(|o| {
            (
                (
                    o.cell,
                    o.phase,
                    o.job.as_str(),
                    o.coin.as_str(),
                    o.sd,
                    o.t_gone,
                ),
                o,
            )
        })
        .collect();
    let mut out = Vec::new();
    for dir in runs {
        let (head, lines) = tsv::open(&dir.join("rr-lots.tsv"))?;
        let at = tsv::places(
            &head,
            [
                "cell", "phase", "job", "coin", "sd", "t_in_ms", "t_out_ms", "size_usd", "r_pct",
                "end",
            ],
        )?;
        for line in lines {
            let line = line?;
            let [cell, phase, job, coin, sd, t_in, t_out, size, r_pct, end] =
                tsv::fields(&line, &at)?;
            let cell: u32 = tsv::parse(cell)?;
            if !keep(cell) || coin == DROPPED {
                continue;
            }
            let (phase, sd, t_in) = (tsv::parse(phase)?, tsv::parse(sd)?, tsv::parse(t_in)?);
            let o = by
                .get(&(cell, phase, job, coin, sd, t_in))
                .with_context(|| format!("a lot of {cell} {coin} {t_in} without its order"))?;
            let mut lot = Lot {
                cell,
                phase,
                coin: coin.to_string(),
                sd,
                t_in,
                t_out: tsv::parse(t_out)?,
                t_blow: o.t_blow,
                t_order: o.t_order,
                size: tsv::parse(size)?,
                p_in: o.price,
                ..Lot::default()
            };
            lot.step = step_before(&lot, days);
            out.push(Held {
                lot,
                end: end.to_string(),
                r_pct: tsv::parse(r_pct)?,
            });
        }
    }
    Ok(out)
}

fn set_of(step: Option<f64>, s: Set) -> bool {
    Lot {
        step,
        ..Lot::default()
    }
    .in_set(s)
}

fn count(n: usize) -> String {
    num(float(n) / GRIDS)
}

/// What the tape says of one lot: did the fill and the exit come no earlier than the delays allow. "Own side": the aggressor that can
/// fill the order (a resting buy is hit by a sell; a long's taker exit sells).
#[derive(Clone, Debug, Default)]
struct Seen {
    ok: bool,
    /// the fill's print is not after the arrival
    fill_early: bool,
    /// a print of the fill's side strictly beyond the price between the arrival and the fill
    beyond_before_fill: bool,
    /// the stop: (trigger ms, the first print of the exit's side from trigger + exit)
    stop: Option<(i64, i64)>,
    /// the trigger is within `entry` ms of the fill: before we could know of the fill
    trigger_before_we_know: bool,
    /// ms between the exit's print and the one of its side before it
    gap_out: i64,
}

/// The tape is read this far past the exit, so that an exit earlier than allowed is seen as one.
const PAST_MS: i64 = 60_000;

fn see(tape: &mut crate::wickentry::tape::CoinTape, h: &Held) -> Seen {
    let Some((_, _, entry, exit)) = cell_of(h.lot.cell) else {
        return Seen::default();
    };
    let l = &h.lot;
    let (s, _, bm) = tape.slice_usd_bm(l.t_order, l.t_out + PAST_MS, l.t_order);
    if !s.ok || bm.len() != s.t.len() {
        return Seen::default();
    }
    let sd = f64::from(l.sd);
    let px: Vec<f64> = s
        .pe8
        .iter()
        .map(|&x| crate::wickwalk::num::f64_from_i64(x) / 1e8)
        .collect();
    // a long's entry is hit by a seller (`bm`), its exit sells into the bid, a print with `bm` too
    let long = l.sd > 0;
    let own = |i: usize| bm.get(i).copied() == Some(long);
    let mut out = Seen {
        ok: true,
        fill_early: l.t_in <= l.t_order,
        beyond_before_fill: s.t.iter().zip(&px).enumerate().any(|(i, (&t, &p))| {
            t > l.t_order && t < l.t_in && own(i) && sd * (l.p_in - p) > l.p_in * 1e-9
        }),
        gap_out: s
            .t
            .iter()
            .enumerate()
            .rev()
            .find(|&(i, &t)| t < l.t_out && own(i))
            .map_or(i64::MAX, |(_, &t)| l.t_out - t),
        ..Seen::default()
    };
    if h.end == "stop" {
        let level = l.p_in * (1.0 - sd * h.r_pct / 100.0);
        let hit = |p: f64| sd * p <= sd * level + level * 1e-6;
        out.stop =
            s.t.iter()
                .zip(&px)
                .find(|(&t, &p)| t >= l.t_in && hit(p))
                .and_then(|(&trig, _)| {
                    s.t.iter()
                        .enumerate()
                        .find(|&(i, &t)| t >= trig + exit && own(i))
                        .map(|(_, &first)| (trig, first))
                });
        out.trigger_before_we_know = out.stop.is_some_and(|(trig, _)| trig < l.t_in + entry);
    }
    out
}

/// (lots of signal exits, those that are the first print from a bar boundary + the exit delay, the boundary's offset in the bar).
fn on_a_bar(v: &[(i64, i64)], exit: i64) -> (usize, usize, i64) {
    let fits = |k: i64| {
        v.iter()
            .filter(|&&(t_out, gap)| (t_out - exit - k).rem_euclid(BAR_MS) < gap)
            .count()
    };
    let (n, k) = (0..BAR_MS).fold((0, 0), |best, k| {
        let n = fits(k);
        if n > best.0 {
            (n, k)
        } else {
            best
        }
    });
    (v.len(), n, k)
}

/// A blow as every grid and cell sees it.
type Blow = (String, i8, i64);

fn blow_of(coin: &str, sd: i8, t_blow: i64) -> Blow {
    (coin.to_string(), sd, t_blow)
}

/// The slow blows of row 4 (b), from the blows of the fast cell with a send (prints of the coin in `(send - w ms, send]`).
#[derive(Default)]
struct Crowd {
    /// `BURST_PRINTS` and more in `BURST_MS`
    burst: BTreeSet<Blow>,
    /// the tenth with the most in `CROWD_MS`, and the count at its border
    tenth: BTreeSet<Blow>,
    border: usize,
    ranked: usize,
    /// blows whose send differs by grid
    differ: usize,
}

impl Crowd {
    fn of(&self, rule: &str) -> &BTreeSet<Blow> {
        if rule.starts_with("burst") {
            &self.burst
        } else {
            &self.tenth
        }
    }
}

fn crowd(orders: &[Order], root: &Path, threads: usize) -> Crowd {
    let mut sends: BTreeMap<Blow, i64> = BTreeMap::new();
    let mut differ: BTreeSet<Blow> = BTreeSet::new();
    for o in orders.iter().filter(|o| o.cell == BASE && o.t_order > 0) {
        let k = blow_of(&o.coin, o.sd, o.t_blow);
        match sends.get(&k) {
            Some(&t) if t != o.t_send => {
                differ.insert(k);
            }
            Some(_) => {}
            None => {
                sends.insert(k, o.t_send);
            }
        }
    }
    let list: Vec<(Blow, i64)> = sends.into_iter().collect();
    let prints = over_tape(
        root,
        &list,
        |x| x.0 .0.as_str(),
        threads,
        |tape, x| {
            let mut n = |w: i64| {
                let from = x.1 - w + 1;
                tape.slice(from, x.1 + 1, from).t.len()
            };
            (n(BURST_MS), n(CROWD_MS))
        },
    );
    let mut out = Crowd {
        differ: differ.len(),
        ..Crowd::default()
    };
    let mut ranked: Vec<(usize, Blow)> = Vec::new();
    for ((k, _), (burst, crowd)) in list.into_iter().zip(prints) {
        if burst >= BURST_PRINTS {
            out.burst.insert(k.clone());
        }
        ranked.push((crowd, k));
    }
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    out.ranked = ranked.len();
    let top = out.ranked.div_ceil(10);
    out.border = ranked.get(top.saturating_sub(1)).map_or(0, |x| x.0);
    out.tenth = ranked.into_iter().take(top).map(|x| x.1).collect();
    out
}

fn blind(args: &Args, days: &Days) -> Result<()> {
    let orders = read_orders(&args.runs, |c| cell_of(c).is_some())?;
    let steps: Vec<Option<f64>> = orders
        .iter()
        .map(|o| {
            step_before(
                &Lot {
                    coin: o.coin.clone(),
                    t_blow: o.t_blow,
                    p_in: o.price,
                    ..Lot::default()
                },
                days,
            )
        })
        .collect();
    let lots = read_lots(&args.runs, &orders, days, |c| cell_of(c).is_some())?;
    let seen = over_tape(&args.tape, &lots, |h| &h.lot.coin, args.threads, see);
    let mut o_t = Table::new(
        "delay-blind-orders.tsv",
        "set cell row entry_ms exit_ms live filled never_filled rejected_sends arrival_not_send_plus_entry",
    );
    let mut l_t = Table::new(
        "delay-blind-lots.tsv",
        "set cell row entry_ms exit_ms lots taken no_room kept new lost new_less_lost wait_le_1 wait_le_4 wait_le_20 wait_over_20 stops signal_exits",
    );
    for (set, s) in SETS {
        let of_cell = |cell: u32| -> Vec<&Lot> {
            lots.iter()
                .map(|h| &h.lot)
                .filter(|l| l.cell == cell && l.in_set(s))
                .collect()
        };
        let base = grant(&of_cell(BASE));
        for (cell, row, entry, exit) in CELLS {
            let of: Vec<&Order> = orders
                .iter()
                .zip(&steps)
                .filter(|(o, st)| o.cell == cell && o.t_order > 0 && set_of(**st, s))
                .map(|(o, _)| o)
                .collect();
            o_t.push(&[
                set.into(),
                cell.to_string(),
                row.into(),
                entry.to_string(),
                exit.to_string(),
                count(of.len()),
                count(of.iter().filter(|o| o.filled).count()),
                count(of.iter().filter(|o| !o.filled).count()),
                count(
                    of.iter()
                        .map(|o| usize::try_from(o.rejected).unwrap_or(0))
                        .sum(),
                ),
                of.iter()
                    .filter(|o| o.t_order - o.t_send != entry)
                    .count()
                    .to_string(),
            ]);
            let all = of_cell(cell);
            let v = grant(&all);
            let pairs = matched(&base, &v).len();
            let wait = |lo: i64, hi: i64| {
                v.iter()
                    .filter(|l| l.t_in - l.t_order > lo && l.t_in - l.t_order <= hi)
                    .count()
            };
            let ends = |stop: bool| {
                lots.iter()
                    .filter(|h| h.lot.cell == cell && h.lot.in_set(s) && (h.end == "stop") == stop)
                    .count()
            };
            l_t.push(&[
                set.into(),
                cell.to_string(),
                row.into(),
                entry.to_string(),
                exit.to_string(),
                count(all.len()),
                count(v.len()),
                count(all.len() - v.len()),
                count(pairs),
                count(v.len() - pairs),
                count(base.len() - pairs),
                num((float(v.len()) - float(base.len())) / GRIDS),
                count(wait(i64::MIN, 1)),
                count(wait(1, 4)),
                count(wait(4, 20)),
                count(wait(20, i64::MAX)),
                count(ends(true)),
                count(ends(false)),
            ]);
        }
    }
    // the delays on the tape, every lot of every cell, all four grids (counts, not a grid)
    let mut a_t = Table::new(
        "delay-blind-arrive.tsv",
        "cell row entry_ms exit_ms lots no_tape fill_not_after_arrival print_beyond_before_fill stops stops_no_trigger stop_exit_early stop_exit_first_print stop_exit_later trigger_before_we_know_of_the_fill signals signals_on_a_bar bar_offset_ms",
    );
    for (cell, row, entry, exit) in CELLS {
        let v: Vec<(&Held, &Seen)> = lots
            .iter()
            .zip(&seen)
            .filter(|(h, _)| h.lot.cell == cell)
            .collect();
        let n = |f: &dyn Fn(&Held, &Seen) -> bool| v.iter().filter(|(h, x)| f(h, x)).count();
        let stop = |h: &Held, x: &Seen| x.ok && h.end == "stop";
        let (mut signals, mut on, mut offsets) = (0, 0, BTreeSet::new());
        let phases: BTreeSet<u32> = v.iter().map(|(h, _)| h.lot.phase).collect();
        for ph in phases {
            let s: Vec<(i64, i64)> = v
                .iter()
                .filter(|(h, x)| x.ok && h.end != "stop" && h.lot.phase == ph)
                .map(|(h, x)| (h.lot.t_out, x.gap_out))
                .collect();
            let (all, fit, k) = on_a_bar(&s, exit);
            signals += all;
            on += fit;
            offsets.insert(k);
        }
        a_t.push(&[
            cell.to_string(),
            row.into(),
            entry.to_string(),
            exit.to_string(),
            v.len().to_string(),
            n(&|_, x| !x.ok).to_string(),
            n(&|_, x| x.fill_early).to_string(),
            n(&|_, x| x.beyond_before_fill).to_string(),
            n(&stop).to_string(),
            n(&|h, x| stop(h, x) && x.stop.is_none()).to_string(),
            n(&|h, x| stop(h, x) && x.stop.is_some_and(|s| h.lot.t_out < s.1)).to_string(),
            n(&|h, x| stop(h, x) && x.stop.is_some_and(|s| h.lot.t_out == s.1)).to_string(),
            n(&|h, x| stop(h, x) && x.stop.is_some_and(|s| h.lot.t_out > s.1)).to_string(),
            n(&|h, x| stop(h, x) && x.trigger_before_we_know).to_string(),
            signals.to_string(),
            on.to_string(),
            offsets
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(","),
        ]);
    }
    // one lot of each kind in the fastest, the live and the slowest cell
    let mut h_t = Table::new(
        "delay-hand.tsv",
        "cell kind coin grid side price stop_level blow_ms send_ms arrival_ms fill_ms trigger_ms first_print_from_trigger_plus_exit exit_ms",
    );
    for cell in [1801, BASE, 1840] {
        for stop in [true, false] {
            let pick = lots.iter().zip(&seen).find(|(h, x)| {
                h.lot.cell == cell && x.ok && (h.end == "stop") == stop && !x.beyond_before_fill
            });
            let Some((h, x)) = pick else { continue };
            let l = &h.lot;
            let send = orders
                .iter()
                .find(|o| {
                    o.cell == cell
                        && o.phase == l.phase
                        && o.coin == l.coin
                        && o.sd == l.sd
                        && o.t_blow == l.t_blow
                })
                .map_or(0, |o| o.t_send);
            h_t.push(&[
                cell.to_string(),
                h.end.clone(),
                l.coin.clone(),
                l.phase.to_string(),
                l.sd.to_string(),
                format!("{:.8}", l.p_in),
                format!("{:.8}", l.p_in * (1.0 - f64::from(l.sd) * h.r_pct / 100.0)),
                l.t_blow.to_string(),
                send.to_string(),
                l.t_order.to_string(),
                l.t_in.to_string(),
                x.stop.map_or_else(|| "-".into(), |s| s.0.to_string()),
                x.stop.map_or_else(|| "-".into(), |s| s.1.to_string()),
                l.t_out.to_string(),
            ]);
        }
    }
    let c = crowd(&orders, &args.tape, args.threads);
    let mut j_t = Table::new(
        "delay-blind-jump.tsv",
        "set rule blows_ranked_with_a_send slow_blows prints_at_border send_differs_by_grid lots_at_4_of_the_slow_blows",
    );
    for (set, s) in SETS {
        let base: Vec<&Lot> = lots
            .iter()
            .map(|h| &h.lot)
            .filter(|l| l.cell == BASE && l.in_set(s))
            .collect();
        let taken = grant(&base);
        for (rule, _) in JUMPS {
            let slow = c.of(rule);
            let of = taken
                .iter()
                .filter(|l| slow.contains(&blow_of(&l.coin, l.sd, l.t_blow)))
                .count();
            j_t.push(&[
                set.into(),
                rule.into(),
                c.ranked.to_string(),
                slow.len().to_string(),
                if rule.starts_with("burst") {
                    BURST_PRINTS.to_string()
                } else {
                    c.border.to_string()
                },
                c.differ.to_string(),
                count(of),
            ]);
        }
    }
    let keys = |cell: u32| -> BTreeSet<(u32, Blow)> {
        orders
            .iter()
            .filter(|o| o.cell == cell)
            .map(|o| (o.phase, blow_of(&o.coin, o.sd, o.t_blow)))
            .collect()
    };
    let mut k_t = Table::new(
        "delay-blind-blows.tsv",
        "cell blows_both blows_4ms_only blows_this_only",
    );
    let fast = keys(BASE);
    for (cell, ..) in CELLS {
        let slow = keys(cell);
        k_t.push(&[
            cell.to_string(),
            count(fast.intersection(&slow).count()),
            count(fast.difference(&slow).count()),
            count(slow.difference(&fast).count()),
        ]);
    }
    std::fs::create_dir_all(&args.out)?;
    for t in [o_t, l_t, a_t, h_t, j_t, k_t] {
        t.write(&args.out)?;
    }
    Ok(())
}

/// Every blow takes its lots from the cell of its own delay: the lots of `fast` of the blows that are not slow and those of `slow` of the slow ones.
fn join<'a>(fast: &[&'a Lot], slow: &[&'a Lot], is_slow: &dyn Fn(&Blow) -> bool) -> Vec<Lot> {
    let of = |l: &Lot| is_slow(&blow_of(&l.coin, l.sd, l.t_blow));
    fast.iter()
        .filter(|l| !of(l))
        .chain(slow.iter().filter(|l| of(l)))
        .map(|&l| Lot {
            cell: JOINED,
            ..l.clone()
        })
        .collect()
}

/// The numbers of `recheck-books.tsv` that are numbers, by their column.
const METRICS: [&str; 19] = [
    "usd",
    "pct",
    "dd_usd",
    "sharpe",
    "trades",
    "won",
    "win_over_loss",
    "worst_usd",
    "mfe_r",
    "mae_r",
    "oct_usd",
    "nov_usd",
    "dec_usd",
    "long_usd",
    "short_usd",
    "without_top_usd",
    "worst_price_usd",
    "worst_price_dd",
    "mean_over_sd",
];

/// (set, `METRICS`) of the joined set: the books of `recheck.rs` on it.
fn books_of(
    names: &BTreeMap<u32, String>,
    base: &[&Lot],
    joined: &[Lot],
    draws: usize,
    seed: u64,
) -> Result<Vec<(String, Vec<f64>)>> {
    let mut cells: BTreeMap<u32, Vec<&Lot>> = BTreeMap::new();
    cells.insert(BASE, base.to_vec());
    cells.insert(JOINED, joined.iter().collect());
    let read = Read {
        names,
        cells,
        base: BASE,
        only: vec![JOINED],
        draws,
        seed,
    };
    let t = read.books();
    let head: Vec<&str> = t.head.split(' ').collect();
    t.rows
        .iter()
        .map(|r| {
            let f: Vec<&str> = r.split('\t').collect();
            let v = METRICS
                .iter()
                .map(|m| {
                    let i = head.iter().position(|h| h == m).context("a column")?;
                    Ok(f.get(i).and_then(|x| x.parse().ok()).unwrap_or(f64::NAN))
                })
                .collect::<Result<Vec<f64>>>()?;
            Ok((f.first().copied().unwrap_or("").to_string(), v))
        })
        .collect()
}

/// The first delay from `from` on at which the straight line between the rows reaches `level` from above.
pub fn crossing(rows: &[(i64, f64)], from: i64, level: f64) -> Option<f64> {
    let v: Vec<(i64, f64)> = rows.iter().copied().filter(|r| r.0 >= from).collect();
    let ms = crate::wickwalk::num::f64_from_i64;
    if v.first().is_some_and(|r| r.1 <= level) {
        return v.first().map(|r| ms(r.0));
    }
    v.windows(2).find_map(|w| {
        let [(d0, y0), (d1, y1)] = w else { return None };
        (*y0 > level && *y1 <= level).then(|| ms(*d0) + ms(d1 - d0) * (y0 - level) / (y0 - y1))
    })
}

/// (2.5 %, 97.5 %) of the finite values.
fn range(v: impl Iterator<Item = f64>) -> (f64, f64) {
    let mut v: Vec<f64> = v.filter(|x| !x.is_nan()).collect();
    v.sort_by(f64::total_cmp);
    (quantile(&v, 25), quantile(&v, 975))
}

/// (the sum, its band) of block values; `draws` are the same blocks drawn for every row (`resample` with one seed), so two rows pair.
struct Row {
    ms: i64,
    total: f64,
    blocks: Vec<f64>,
    sums: Vec<f64>,
}

fn row_of(ms: i64, blocks: Vec<f64>, draws: usize, seed: u64) -> Row {
    Row {
        ms,
        total: blocks.iter().sum(),
        sums: resample(&blocks, draws, seed),
        blocks,
    }
}

fn money(args: &Args, walk: &Path) -> Result<()> {
    let (mut names, days, mut lots) = load_based(&args.runs, walk, &args.days, BASE)?;
    // the step of the day before (PS-1518), as `short.rs` cuts the fine step
    for l in &mut lots {
        l.step = step_before(l, &days);
    }
    let mut cells: BTreeMap<u32, Vec<&Lot>> = BTreeMap::new();
    for l in &lots {
        cells.entry(l.cell).or_default().push(l);
    }
    for v in cells.values_mut() {
        v.sort_by(|a, b| (a.phase, a.t_in, &a.coin, a.sd).cmp(&(b.phase, b.t_in, &b.coin, b.sd)));
    }
    names.insert(JOINED, "joined".into());
    let read = Read {
        names: &names,
        cells,
        base: BASE,
        only: CELLS.iter().map(|c| c.0).collect(),
        draws: args.draws,
        seed: args.seed,
    };
    let mut r_t = Table::new(
        "delay-rows.tsv",
        "set cell row entry_ms exit_ms usd pct usd_lo usd_hi d_vs_4 d_lo d_hi over_4 over_lo over_hi taken kept new lost kept_r kept_r_at_4 new_r lost_r",
    );
    let mut s_t = Table::new("delay-steps.tsv", "set from_ms to_ms usd_lost_a_ms lo hi");
    let mut h_t = Table::new(
        "delay-half.tsv",
        "set usd_at_4 half_from_ms half_to_ms draws_not_by_40 draws",
    );
    let mut m_t = Table::new(
        "delay-mix.tsv",
        "set tenth_at_ms usd pct usd_lo usd_hi d_vs_4 d_lo d_hi",
    );
    for (set, s) in SETS {
        let held = |cell: u32| -> Vec<&Lot> {
            let v: Vec<&Lot> = read
                .lots(cell)
                .iter()
                .copied()
                .filter(|l| l.in_set(s))
                .collect();
            grant(&v)
        };
        let base = held(BASE);
        let row = |ms: i64, v: &[&Lot]| {
            row_of(
                ms,
                blocks_of(v.iter().copied(), Lot::usd),
                args.draws,
                args.seed,
            )
        };
        let at4 = row(4, &base);
        let mut curve: Vec<Row> = Vec::new();
        for (cell, name, entry, exit) in CELLS {
            let v = held(cell);
            let r = row(entry, &v);
            let (_, lo, hi, _, _) = read.band(&r.blocks);
            let (d, d_lo, d_hi, _, _) = read.band(&minus(&r.blocks, &at4.blocks));
            let (o_lo, o_hi) = range(r.sums.iter().zip(&at4.sums).map(|(a, b)| a / b));
            let pairs = matched(&base, &v);
            let in_b: BTreeSet<usize> = pairs.iter().map(|p| p.0).collect();
            let in_c: BTreeSet<usize> = pairs.iter().map(|p| p.1).collect();
            let sum_r = |from: &[&Lot], keep: &BTreeSet<usize>, yes: bool| {
                from.iter()
                    .enumerate()
                    .filter(|(i, _)| keep.contains(i) == yes)
                    .map(|(_, l)| l.usd() / R_USD)
                    .sum::<f64>()
                    / GRIDS
            };
            r_t.push(&[
                set.into(),
                cell.to_string(),
                name.into(),
                entry.to_string(),
                exit.to_string(),
                num(r.total),
                num(r.total / DEPOSIT * 100.0),
                num(lo),
                num(hi),
                num(d),
                num(d_lo),
                num(d_hi),
                num(r.total / at4.total),
                num(o_lo),
                num(o_hi),
                count(v.len()),
                count(pairs.len()),
                count(v.len() - pairs.len()),
                count(base.len() - pairs.len()),
                num(sum_r(&v, &in_c, true)),
                num(sum_r(&base, &in_b, true)),
                num(sum_r(&v, &in_c, false)),
                num(sum_r(&base, &in_b, false)),
            ]);
            if name == "all" {
                curve.push(r);
            }
        }
        for w in curve.windows(2) {
            let [a, b] = w else { continue };
            let ms = crate::wickwalk::num::f64_from_i64(b.ms - a.ms);
            let (lo, hi) = range(a.sums.iter().zip(&b.sums).map(|(a, b)| (a - b) / ms));
            s_t.push(&[
                set.into(),
                a.ms.to_string(),
                b.ms.to_string(),
                num((a.total - b.total) / ms),
                num(lo),
                num(hi),
            ]);
        }
        // the delay of half the $ of 4 ms, only as a range over the draws; a draw that has not fallen to it by 40 ms counts as beyond
        let half: Vec<f64> = (0..args.draws)
            .map(|i| {
                let line: Vec<(i64, f64)> = curve
                    .iter()
                    .map(|r| (r.ms, r.sums.get(i).copied().unwrap_or(f64::NAN)))
                    .collect();
                let level = at4.sums.get(i).copied().unwrap_or(f64::NAN) / 2.0;
                crossing(&line, 4, level).unwrap_or(f64::INFINITY)
            })
            .collect();
        let beyond = half.iter().filter(|x| x.is_infinite()).count();
        let (from, to) = range(half.into_iter());
        let ms = |x: f64| {
            if x.is_finite() {
                num(x)
            } else {
                "over 40".into()
            }
        };
        h_t.push(&[
            set.into(),
            num(at4.total),
            ms(from),
            ms(to),
            beyond.to_string(),
            args.draws.to_string(),
        ]);
        // row 4 (a): a tenth of the blows at d, any tenth = the mix of the two sums
        for r in curve.iter().filter(|r| r.ms > 4) {
            let blocks: Vec<f64> = at4
                .blocks
                .iter()
                .zip(&r.blocks)
                .map(|(a, b)| (1.0 - SHARE) * a + SHARE * b)
                .collect();
            let (usd, lo, hi, _, _) = read.band(&blocks);
            let (d, d_lo, d_hi, _, _) = read.band(&minus(&blocks, &at4.blocks));
            m_t.push(&[
                set.into(),
                r.ms.to_string(),
                num(usd),
                num(usd / DEPOSIT * 100.0),
                num(lo),
                num(hi),
                num(d),
                num(d_lo),
                num(d_hi),
            ]);
        }
    }
    // row 4 (b): all lots joined by grid, coin, side and ms of the blow before the deposit is shared out
    let orders = read_orders(&args.runs, |c| cell_of(c).is_some())?;
    let c = crowd(&orders, &args.tape, args.threads);
    let head = format!(
        "set rule slow_blows lots_at_4 usd_at_4 usd_lo usd_hi d_vs_4 d_lo d_hi {}",
        METRICS.join(" ")
    );
    let mut rows: Vec<String> = Vec::new();
    for (rule, from) in JUMPS {
        let slow = c.of(rule);
        let fast = read.lots(BASE);
        let other: &[&Lot] = from.map_or(&[], |cell| read.lots(cell));
        let joined = join(fast, other, &|b| slow.contains(b));
        let books = books_of(&names, fast, &joined, args.draws, args.seed)?;
        for ((set, v), (_, s)) in books.iter().zip([("fine", Set::Fine), ("all", Set::All)]) {
            let all: Vec<&Lot> = joined.iter().collect();
            let taken = grant(&in_set(&all, s));
            let base = grant(&in_set(fast, s));
            let hit: Vec<&Lot> = base
                .iter()
                .copied()
                .filter(|l| slow.contains(&blow_of(&l.coin, l.sd, l.t_blow)))
                .collect();
            let blocks = blocks_of(taken.iter().copied(), Lot::usd);
            let (_, lo, hi, _, _) = read.band(&blocks);
            let was = blocks_of(base.iter().copied(), Lot::usd);
            let (d, d_lo, d_hi, _, _) = read.band(&minus(&blocks, &was));
            let mut f = vec![
                set.clone(),
                rule.to_string(),
                slow.len().to_string(),
                count(hit.len()),
                num(hit.iter().map(|l| l.usd()).sum::<f64>() / GRIDS),
                num(lo),
                num(hi),
                num(d),
                num(d_lo),
                num(d_hi),
            ];
            f.extend(v.iter().map(|&x| num(x)));
            rows.push(f.join("\t"));
        }
    }
    std::fs::create_dir_all(&args.out)?;
    for t in [r_t, s_t, h_t, m_t] {
        t.write(&args.out)?;
    }
    let mut books = read.books();
    books.name = "delay-books.tsv";
    books.write(&args.out)?;
    let path = args.out.join("delay-jump.tsv");
    std::fs::write(
        &path,
        format!("{}\n{}\n", head.replace(' ', "\t"), rows.join("\n")),
    )
    .with_context(|| format!("write {}", path.display()))?;
    Ok(())
}

pub fn run(args: &Args) -> Result<()> {
    match &args.walk {
        None => blind(args, &read_days(&args.days)?),
        Some(walk) => money(args, walk),
    }
}

#[cfg(test)]
#[path = "delay_tests.rs"]
mod tests;
