//! The order short of the extreme (TK-1125, PS-1515, amends PS-1508): cells 1731 - 1734 beside the corrected base 1504. `book short`
//! without `--walk` is the blind gate: counts from `blow-orders.tsv`, `rr-lots.tsv` and the tape, no $ is read. With `--walk`: the paired D
//! on one 500 $ deposit and the rows, over the books, cells and waits of the map's reader (`recheck.rs`).
//!
//! The step of a lot or an order is that of the day before (`step_before`); fine = under 0.01 % of its price. A grid = the sum of the four / 4.
//!
//! Owner: «пока продолжай покать перекапывать» · «500 одна лимитка» · «проверь еще с ебаным шагом цены монеты».

use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use super::{
    band, blocks_of, float, grant, load_based, matched, mean, minus, num, read_days, step_before,
    tsv, Days, Lot, Read, Set, Table, DAYS, DROPPED, FINE, GRIDS, LAST_DAY, R_USD, SETS,
};
use crate::wickentry::tape::CoinTape;
use crate::wickwalk::num::f64_from_i64;

const BASE: u32 = 1504;
/// (cell, X %, the net new lots a grid under which its $ are not opened, the break-even count): PS-1515 names both counts for 0.1 and 0.3 only.
const CELLS: [(u32, f64, Option<f64>, Option<f64>); 4] = [
    (1731, 0.1, Some(10.0), Some(13.0)),
    (1732, 0.3, Some(31.0), Some(38.0)),
    (1733, 0.5, None, None),
    (1734, 1.0, None, None),
];
/// Trial 33 on the same days: D in standard errors under this is "worth a row on the new days" and nothing else.
const BAR_SE: f64 = 3.2;
/// The deep print of the stricter fill: two price steps and this share of the price.
const DEEP_SHARE: f64 = 0.0002;
/// The window of the $ and of the deep print after the fill, ms.
const AFTER_MS: i64 = 100;

pub struct Args {
    pub runs: Vec<PathBuf>,
    pub days: PathBuf,
    /// none = the blind gate
    pub walk: Option<PathBuf>,
    pub tape: PathBuf,
    pub out: PathBuf,
    pub draws: usize,
    pub seed: u64,
    pub threads: usize,
}

/// One order of `blow-orders.tsv`.
#[derive(Clone, Debug)]
struct Order {
    cell: u32,
    phase: u32,
    job: String,
    coin: String,
    sd: i8,
    t_blow: i64,
    t_order: i64,
    t_gone: i64,
    filled: bool,
    rejected: u32,
    price: f64,
    extreme: f64,
}

impl Order {
    fn live(&self) -> bool {
        self.t_order > 0
    }
    /// the order as a lot, for its step
    fn as_lot(&self) -> Lot {
        Lot {
            coin: self.coin.clone(),
            t_blow: self.t_blow,
            p_in: self.price,
            ..Lot::default()
        }
    }
}

/// What a row of `rr-lots.tsv` says beside the lot: the stop's distance and whether the lot left by it.
#[derive(Clone, Copy, Debug, Default)]
struct Stop {
    r_pct: f64,
    stopped: bool,
}

type LotKey = (u32, u32, String, i8, i64);

fn lot_key(l: &Lot) -> LotKey {
    (l.cell, l.phase, l.coin.clone(), l.sd, l.t_in)
}

fn wanted(cell: u32) -> bool {
    cell == BASE || CELLS.iter().any(|c| c.0 == cell)
}

fn set_of(step: Option<f64>, s: Set) -> bool {
    let fine = step.is_some_and(|x| x < FINE);
    match s {
        Set::All => true,
        Set::Fine => fine,
        Set::Rest => !fine,
    }
}

fn read_orders(runs: &[PathBuf]) -> Result<Vec<Order>> {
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
                "t_order_ms",
                "t_gone_ms",
                "gone",
                "price",
                "extreme",
            ],
        )?;
        let more = tsv::places(&head, ["rejected"])?;
        for line in lines {
            let line = line?;
            let [cell, phase, job, coin, sd, t_blow, t_order, t_gone, gone, price, extreme] =
                tsv::fields(&line, &at)?;
            let cell: u32 = tsv::parse(cell)?;
            if !wanted(cell) || coin == DROPPED {
                continue;
            }
            let [rejected] = tsv::fields(&line, &more)?;
            out.push(Order {
                cell,
                phase: tsv::parse(phase)?,
                job: job.to_string(),
                coin: coin.to_string(),
                sd: tsv::parse(sd)?,
                t_blow: tsv::parse(t_blow)?,
                t_order: tsv::parse(t_order)?,
                t_gone: tsv::parse(t_gone)?,
                filled: gone == "filled",
                rejected: tsv::parse(rejected)?,
                price: tsv::parse(price)?,
                extreme: tsv::parse(extreme)?,
            });
        }
    }
    Ok(out)
}

/// The lots of `rr-lots.tsv` with their order's price, extreme and blow; no column of money is read.
fn read_lots(runs: &[PathBuf], orders: &[Order], days: &Days) -> Result<(Vec<Lot>, Vec<Stop>)> {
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
    let (mut lots, mut stops) = (Vec::new(), Vec::new());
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
            if !wanted(cell) || coin == DROPPED {
                continue;
            }
            let (phase, sd, t_in) = (tsv::parse(phase)?, tsv::parse(sd)?, tsv::parse(t_in)?);
            let o = by
                .get(&(cell, phase, job, coin, sd, t_in))
                .with_context(|| format!("a lot of {cell} {coin} {t_in} without its order"))?;
            let mut l = Lot {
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
                extreme: o.extreme,
                ..Lot::default()
            };
            l.step = step_before(&l, days);
            lots.push(l);
            stops.push(Stop {
                r_pct: tsv::parse(r_pct)?,
                stopped: end == "stop",
            });
        }
    }
    Ok((lots, stops))
}

/// `f` of every item over its coin's tape, `threads` coins at a time.
pub(super) fn over_tape<T: Sync, R: Send + Clone + Default>(
    root: &Path,
    items: &[T],
    coin: impl Fn(&T) -> &str,
    threads: usize,
    f: impl Fn(&mut CoinTape, &T) -> R + Sync,
) -> Vec<R> {
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, x) in items.iter().enumerate() {
        by.entry(coin(x)).or_default().push(i);
    }
    let coins: Vec<(&str, Vec<usize>)> = by.into_iter().collect();
    let n = threads.max(1);
    let mut out = vec![R::default(); items.len()];
    std::thread::scope(|scope| {
        let jobs: Vec<_> = (0..n)
            .map(|w| {
                let (coins, f) = (&coins, &f);
                scope.spawn(move || {
                    let mut got = Vec::new();
                    for (name, list) in coins.iter().skip(w).step_by(n) {
                        let mut tape = CoinTape::with_last_day(root, name, LAST_DAY);
                        for &i in list {
                            if let Some(x) = items.get(i) {
                                got.push((i, f(&mut tape, x)));
                            }
                        }
                    }
                    got
                })
            })
            .collect();
        for job in jobs {
            for (i, r) in job.join().unwrap_or_default() {
                if let Some(x) = out.get_mut(i) {
                    *x = r;
                }
            }
        }
    });
    out
}

/// How far short of the extreme the price turned while the order was live: the nearest print to it over the extreme, % (under zero = beyond it).
pub fn short_of_extreme(sd: i8, extreme: f64, prices: impl Iterator<Item = f64>) -> Option<f64> {
    let sd = f64::from(sd);
    prices
        .map(|p| sd * (p - extreme) / extreme * 100.0)
        .min_by(f64::total_cmp)
}

fn turn_of(tape: &mut CoinTape, o: &Order) -> Option<f64> {
    let s = tape.slice(o.t_order, o.t_gone + 1, o.t_order);
    if !s.ok {
        return None;
    }
    short_of_extreme(
        o.sd,
        o.extreme,
        s.t.iter()
            .zip(&s.pe8)
            .filter(|(&t, _)| t >= o.t_order && t <= o.t_gone)
            .map(|(_, &x)| f64_from_i64(x) / 1e8),
    )
}

/// The `q` quantile of sorted values (the lower neighbour).
fn at(v: &[f64], q: usize, of: usize) -> f64 {
    v.get((v.len() * q / of).min(v.len().saturating_sub(1)))
        .copied()
        .unwrap_or(f64::NAN)
}

fn grid(n: usize) -> String {
    num(float(n) / GRIDS)
}

/// The blind gate: orders, lots new / lost / kept against the base, room in the deposit, how far short the base's unfilled orders turned.
fn blind(args: &Args, days: &Days) -> Result<()> {
    let orders = read_orders(&args.runs)?;
    let (lots, _) = read_lots(&args.runs, &orders, days)?;
    ensure!(lots.iter().any(|l| l.cell == BASE), "no lot of cell {BASE}");
    let steps: Vec<Option<f64>> = orders
        .iter()
        .map(|o| step_before(&o.as_lot(), days))
        .collect();
    let unfilled: Vec<(Order, Option<f64>)> = orders
        .iter()
        .zip(&steps)
        .filter(|(o, _)| o.cell == BASE && o.live() && !o.filled)
        .map(|(o, s)| (o.clone(), *s))
        .collect();
    let turns = over_tape(
        &args.tape,
        &unfilled,
        |x| &x.0.coin,
        args.threads,
        |tape, x| turn_of(tape, &x.0),
    );

    let mut o_t = Table::new(
        "short-blind-orders.tsv",
        "set cell x_pct live filled never_filled rejected_sends price_at_extreme",
    );
    let mut l_t = Table::new(
        "short-blind-lots.tsv",
        "set cell x_pct lots kept new lost new_less_lost gate break_even gate_passed new_oct new_nov new_dec no_room new_no_room",
    );
    let mut t_t = Table::new(
        "short-blind-turn.tsv",
        "set unfilled no_print third1_pct third2_pct under_0.1 under_0.3 under_0.5 under_1.0",
    );
    for (set, s) in SETS {
        for (cell, x) in std::iter::once((BASE, 0.0)).chain(CELLS.iter().map(|c| (c.0, c.1))) {
            let of: Vec<&Order> = orders
                .iter()
                .zip(&steps)
                .filter(|(o, st)| o.cell == cell && o.live() && set_of(**st, s))
                .map(|(o, _)| o)
                .collect();
            let same = |o: &&&Order| (o.price / o.extreme - 1.0).abs() < 1e-9;
            o_t.push(&[
                set.into(),
                cell.to_string(),
                num(x),
                grid(of.len()),
                grid(of.iter().filter(|o| o.filled).count()),
                grid(of.iter().filter(|o| !o.filled).count()),
                grid(
                    of.iter()
                        .map(|o| usize::try_from(o.rejected).unwrap_or(0))
                        .sum(),
                ),
                grid(of.iter().filter(same).count()),
            ]);
        }
        let in_set = |cell: u32| -> Vec<&Lot> {
            lots.iter()
                .filter(|l| l.cell == cell && set_of(l.step, s))
                .collect()
        };
        let base = in_set(BASE);
        // the room is that of the deposit over every contract, whatever the set
        let held: BTreeSet<LotKey> = std::iter::once(BASE)
            .chain(CELLS.iter().map(|c| c.0))
            .flat_map(|c| {
                let v: Vec<&Lot> = if matches!(s, Set::All) {
                    lots.iter().filter(|l| l.cell == c).collect()
                } else {
                    in_set(c)
                };
                grant(&v).into_iter().map(lot_key).collect::<Vec<_>>()
            })
            .collect();
        for (cell, x, gate, even) in
            std::iter::once((BASE, 0.0, None, None)).chain(CELLS.iter().copied())
        {
            let v = in_set(cell);
            let pairs = matched(&base, &v);
            let kept: BTreeSet<usize> = pairs.iter().map(|p| p.1).collect();
            let new: Vec<&Lot> = v
                .iter()
                .enumerate()
                .filter(|(i, _)| !kept.contains(i))
                .map(|(_, l)| *l)
                .collect();
            let lost = base.len() - pairs.len();
            let net = (float(new.len()) - float(lost)) / GRIDS;
            let no_room = |w: &[&Lot]| w.iter().filter(|l| !held.contains(&lot_key(l))).count();
            let month = |m: usize| grid(new.iter().filter(|l| l.month() == m).count());
            let passed = match gate {
                Some(g) if matches!(s, Set::Fine) => (net >= g).to_string(),
                _ => "-".into(),
            };
            l_t.push(&[
                set.into(),
                cell.to_string(),
                num(x),
                grid(v.len()),
                grid(pairs.len()),
                grid(new.len()),
                grid(lost),
                num(net),
                gate.map_or_else(|| "-".into(), num),
                even.map_or_else(|| "-".into(), num),
                passed,
                month(0),
                month(1),
                month(2),
                grid(no_room(&v)),
                grid(no_room(&new)),
            ]);
        }
        let of: Vec<Option<f64>> = unfilled
            .iter()
            .zip(&turns)
            .filter(|((_, step), _)| set_of(*step, s))
            .map(|(_, t)| *t)
            .collect();
        let mut v: Vec<f64> = of.iter().filter_map(|x| *x).collect();
        v.sort_by(f64::total_cmp);
        let under = |x: f64| grid(v.iter().filter(|&&d| d < x).count());
        t_t.push(&[
            set.into(),
            grid(of.len()),
            grid(of.len() - v.len()),
            num(at(&v, 1, 3)),
            num(at(&v, 2, 3)),
            under(0.1),
            under(0.3),
            under(0.5),
            under(1.0),
        ]);
    }
    std::fs::create_dir_all(&args.out)?;
    o_t.write(&args.out)?;
    l_t.write(&args.out)?;
    t_t.write(&args.out)?;
    Ok(())
}

/// The $ of a granted list by day.
fn daily(v: &[&Lot]) -> Vec<f64> {
    let mut d = vec![0.0; DAYS];
    for l in v {
        if let Some(x) = d.get_mut(l.day()) {
            *x += l.usd() / GRIDS;
        }
    }
    d
}

/// The standard deviation (n - 1) of the daily $.
fn sd_of(d: &[f64]) -> f64 {
    let m = mean(d);
    (d.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / float(d.len().saturating_sub(1))).sqrt()
}

/// The word of the protocol by its letter: fine D and its band, the sum of D over every contract, the fine $ at the base's daily SD.
pub fn word(d: f64, lo: f64, hi: f64, se28: f64, d_all: f64, at_sd: f64, base: f64) -> String {
    if lo > 0.0 && d_all > 0.0 && at_sd >= base {
        if d / (se28 / 2.8) < BAR_SE {
            "worth a row on the new days".into()
        } else {
            "a candidate".into()
        }
    } else if hi < 0.0 {
        "below".into()
    } else {
        "not told apart".into()
    }
}

/// What the tape says about one lot: the $ beyond our price in the ms of the fill and in the next 100 ms (over the lot), a deep print
/// there, and a stop hit before the price reached the stop measured from the extreme.
#[derive(Clone, Copy, Debug, Default)]
struct Tape {
    ratio: Option<[f64; 2]>,
    deep: bool,
    between: bool,
}

fn tape_of(tape: &mut CoinTape, l: &Lot, stop: Stop) -> Tape {
    let mut out = Tape::default();
    if l.size <= 0.0 || l.size.is_nan() {
        return out;
    }
    let (price, sd) = (l.p_in, f64::from(l.sd));
    let tol = price.abs() * 1e-9;
    let need = l
        .step
        .map_or(0.0, |s| 2.0 * s * price)
        .max(DEEP_SHARE * price);
    let (s, usd) = tape.slice_usd(l.t_in, l.t_in + AFTER_MS + 1, l.t_in);
    if s.ok {
        let mut r = [0.0; 2];
        for ((&t, &pe8), &v) in s.t.iter().zip(&s.pe8).zip(&usd) {
            let beyond = sd * (price - f64_from_i64(pe8) / 1e8);
            if t < l.t_in || t > l.t_in + AFTER_MS || beyond <= tol {
                continue;
            }
            out.deep |= beyond >= need - tol;
            let [now, soon] = &mut r;
            *soon += v / l.size;
            if t == l.t_in {
                *now += v / l.size;
            }
        }
        out.ratio = Some(r);
    }
    if stop.stopped && l.extreme > 0.0 {
        let level = l.extreme * (1.0 - sd * stop.r_pct / 100.0);
        let s = tape.slice(l.t_in, l.t_out + 1, l.t_in);
        out.between = s.ok
            && s.t
                .iter()
                .zip(&s.pe8)
                .filter(|(&t, _)| t >= l.t_in && t <= l.t_out)
                .all(|(_, &x)| sd * (f64_from_i64(x) / 1e8 - level) > 0.0);
    }
    out
}

/// D, the word and the rows.
fn money(args: &Args, walk: &Path) -> Result<()> {
    let (names, days, mut lots) = load_based(&args.runs, walk, &args.days, BASE)?;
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
    let read = Read {
        names: &names,
        cells,
        base: BASE,
        only: Vec::new(),
        draws: args.draws,
        seed: args.seed,
    };
    // the lots' stops, as the blind gate reads them
    let orders = read_orders(&args.runs)?;
    let (plain, stops) = read_lots(&args.runs, &orders, &days)?;
    let stop_of: HashMap<LotKey, Stop> = plain.iter().map(lot_key).zip(stops).collect();
    let marks = over_tape(
        &args.tape,
        &lots,
        |l| &l.coin,
        args.threads,
        |tape, l| {
            tape_of(
                tape,
                l,
                stop_of.get(&lot_key(l)).copied().unwrap_or_default(),
            )
        },
    );
    let mark: HashMap<LotKey, Tape> = lots.iter().map(lot_key).zip(marks).collect();
    let of = |l: &Lot| mark.get(&lot_key(l)).copied().unwrap_or_default();

    let mut d_t = Table::new(
        "short-d.tsv",
        "set cell x_pct se28_usd d_usd lo hi d_in_se base_usd cell_usd cell_usd_at_base_sd word",
    );
    let mut n_t = Table::new(
        "short-new.tsv",
        "set cell x_pct row lots sum_r mean_r base_r_of_the_same",
    );
    let mut r_t = Table::new("short-rows.tsv", "set cell row lots usd lots_unknown");
    let mut every: BTreeMap<u32, f64> = BTreeMap::new();
    let mut words = Vec::new();
    for (set, s) in SETS {
        let in_set = |c: u32| -> Vec<&Lot> {
            read.lots(c)
                .iter()
                .copied()
                .filter(|l| set_of(l.step, s))
                .collect()
        };
        let base = in_set(BASE);
        let base_held = grant(&base);
        let base_blocks = blocks_of(base_held.iter().copied(), Lot::usd);
        let base_usd: f64 = base_blocks.iter().sum();
        let base_sd = sd_of(&daily(&base_held));
        for (cell, x) in std::iter::once((BASE, 0.0)).chain(CELLS.iter().map(|c| (c.0, c.1))) {
            let v = in_set(cell);
            let held = grant(&v);
            let blocks = blocks_of(held.iter().copied(), Lot::usd);
            let (d, lo, hi, se28, _) = band(&minus(&blocks, &base_blocks), args.draws, args.seed);
            let usd: f64 = blocks.iter().sum();
            let sd = sd_of(&daily(&held));
            let at_sd = usd * (base_sd / sd).min(1.0);
            if matches!(s, Set::All) {
                every.insert(cell, d);
            }
            if matches!(s, Set::Fine) {
                words.push((cell, x, se28, d, lo, hi, base_usd, usd, at_sd));
            } else if cell != BASE {
                d_t.push(&[
                    set.into(),
                    cell.to_string(),
                    num(x),
                    num(se28),
                    num(d),
                    num(lo),
                    num(hi),
                    num(d / (se28 / 2.8)),
                    num(base_usd),
                    num(usd),
                    num(at_sd),
                    "-".into(),
                ]);
            }
            let deep: Vec<&Lot> =
                grant(&v.iter().copied().filter(|l| of(l).deep).collect::<Vec<_>>());
            let between: Vec<&&Lot> = held.iter().filter(|l| of(l).between).collect();
            let mut row = |name: &str, lots: usize, usd: f64, unknown: usize| {
                r_t.push(&[
                    set.into(),
                    cell.to_string(),
                    name.into(),
                    grid(lots),
                    num(usd),
                    grid(unknown),
                ]);
            };
            row("deposit", held.len(), usd, 0);
            for (name, i) in [("cut_ms_of_fill", 0usize), ("cut_next_100ms", 1)] {
                let cut: f64 = held
                    .iter()
                    .filter_map(|l| {
                        of(l)
                            .ratio
                            .and_then(|r| r.get(i).copied())
                            .map(|r| l.usd() * r.min(1.0))
                    })
                    .sum();
                let unknown = held.iter().filter(|l| of(l).ratio.is_none()).count();
                row(name, held.len() - unknown, cut / GRIDS, unknown);
            }
            row(
                "deep_print_only",
                deep.len(),
                deep.iter().map(|l| l.usd()).sum::<f64>() / GRIDS,
                0,
            );
            row(
                "stop_between_the_levels",
                between.len(),
                between.iter().map(|l| l.usd()).sum::<f64>() / GRIDS,
                0,
            );
            if cell == BASE {
                continue;
            }
            let pairs = matched(&base, &v);
            let in_b: BTreeSet<usize> = pairs.iter().map(|p| p.0).collect();
            let in_c: BTreeSet<usize> = pairs.iter().map(|p| p.1).collect();
            let pick = |from: &[&Lot], keep: &BTreeSet<usize>, yes: bool| -> Vec<f64> {
                from.iter()
                    .enumerate()
                    .filter(|(i, _)| keep.contains(i) == yes)
                    .map(|(_, l)| l.usd() / R_USD)
                    .collect()
            };
            for (name, r, was) in [
                (
                    "kept",
                    pick(&v, &in_c, true),
                    pick(&base, &in_b, true).iter().sum::<f64>() / GRIDS,
                ),
                ("new", pick(&v, &in_c, false), f64::NAN),
                ("lost", pick(&base, &in_b, false), f64::NAN),
            ] {
                n_t.push(&[
                    set.into(),
                    cell.to_string(),
                    num(x),
                    name.into(),
                    grid(r.len()),
                    num(r.iter().sum::<f64>() / GRIDS),
                    num(mean(&r)),
                    num(was),
                ]);
            }
        }
    }
    for (cell, x, se28, d, lo, hi, base, usd, at_sd) in words {
        if cell == BASE {
            continue;
        }
        let w = word(
            d,
            lo,
            hi,
            se28,
            every.get(&cell).copied().unwrap_or(f64::NAN),
            at_sd,
            base,
        );
        d_t.push(&[
            "fine".into(),
            cell.to_string(),
            num(x),
            num(se28),
            num(d),
            num(lo),
            num(hi),
            num(d / (se28 / 2.8)),
            num(base),
            num(usd),
            num(at_sd),
            w,
        ]);
    }
    std::fs::create_dir_all(&args.out)?;
    // D first
    d_t.write(&args.out)?;
    read.books().write(&args.out)?;
    read.cells_table().write(&args.out)?;
    read.waits().write(&args.out)?;
    n_t.write(&args.out)?;
    r_t.write(&args.out)?;
    Ok(())
}

pub fn run(args: &Args) -> Result<()> {
    match &args.walk {
        None => blind(args, &read_days(&args.days)?),
        Some(walk) => money(args, walk),
    }
}

#[cfg(test)]
#[path = "short_tests.rs"]
mod tests;
