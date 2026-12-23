//! `book turn` (TK-1125, PS-1524): after a stop the side waits for the turn of the lot's exit MACD. Cell 1952 (`bh=2`) against 1504 (the live
//! rule) and against 1951 (`bh=1`, the state without the wait). Without `--walk` the blind part: counts of blows, lots, holds and falls, no $,
//! and the checks of the cell's own log. With `--walk`: the three cells on one 500 $ deposit (the formulas of the re-check map, `recheck.rs`),
//! the $ at 1504's drawdown, the lots of S1 the cell refuses, the falls by the spans of S1's chains and the page's two marks.
//!
//! Owner: «таймер мне совсем не нравится» · «лучше макди покрути или еще какие такие идеи индикаторные» · «опять взлом системы за счет риска».

use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use super::delay::{read_lots, read_orders, Held, Order};
use super::quiet::{
    end_of, key, key_of, left_of, sides, split, Key, Left, BASE, CHAIN_MS, LEARN_MS, STATE,
};
use super::{
    blocks_of, float, grant, load_based, minus, num, quantile, read_days, step_before,
    without_best, Lot, Read, Table, DEPOSIT, GRIDS, R_USD, SETS,
};
use crate::wickentry::book::read::drawdown_of;

/// 1504 with `bh=2`.
pub const TURN: u32 = 1952;
const CELLS: [u32; 3] = [BASE, STATE, TURN];
/// The coin that gave the most of S1's sum (PS-1521).
const COIN: &str = "IRYSUSDT";
/// A fall of this many R and more is over the page's bar.
const BAR_R: f64 = -5.0;
/// The exit's 250-ms bars of each grid are shifted by this many ms (the cells' `mo`).
const OFFSETS: [(u32, i64); 4] = [(0, 125), (250, 187), (500, 0), (750, 62)];

pub struct Args {
    pub runs: Vec<PathBuf>,
    pub days: PathBuf,
    /// none = the blind part
    pub walk: Option<PathBuf>,
    pub out: PathBuf,
    pub draws: usize,
    pub seed: u64,
}

fn ours(c: u32) -> bool {
    CELLS.contains(&c)
}

/// The chains of S1 (each blow under 60 s after the side's last end) as (first blow, last end) by (grid, coin, side), in time.
type Spans = HashMap<(u32, String, i8), Vec<(i64, i64)>>;

fn spans(orders: &[Order], left: &Left) -> Spans {
    let mut out: Spans = HashMap::new();
    for ((_, phase, coin, sd), v) in sides(orders, STATE) {
        let of = out.entry((phase, coin.to_string(), sd)).or_default();
        let mut end: Option<i64> = None;
        for &o in &v {
            let new_end = end_of(o, left);
            match of.last_mut() {
                Some(last) if end.is_some_and(|e| o.t_blow.saturating_sub(e) < CHAIN_MS) => {
                    last.1 = new_end;
                }
                _ => of.push((o.t_blow, new_end)),
            }
            end = Some(new_end);
        }
    }
    for v in out.values_mut() {
        v.sort_unstable();
    }
    out
}

/// The R of `lots` by the span their blow falls into; only the falls of two lots and more.
fn falls(spans: &Spans, lots: &[&Lot]) -> Vec<Vec<f64>> {
    let mut by: BTreeMap<(u32, &str, i8, i64), Vec<f64>> = BTreeMap::new();
    for l in lots {
        let Some(v) = spans.get(&(l.phase, l.coin.clone(), l.sd)) else {
            continue;
        };
        let at = v.partition_point(|s| s.0 <= l.t_blow);
        if let Some(&(a, z)) = at.checked_sub(1).and_then(|k| v.get(k)) {
            if l.t_blow <= z {
                by.entry((l.phase, &l.coin, l.sd, a))
                    .or_default()
                    .push(l.usd() / R_USD);
            }
        }
    }
    by.into_values().filter(|v| v.len() >= 2).collect()
}

/// (falls, lots in them and falls of over three lots, each a grid; the longest)
fn lengths(f: &[Vec<f64>]) -> [String; 4] {
    [
        num(float(f.len()) / GRIDS),
        num(float(f.iter().map(Vec::len).sum()) / GRIDS),
        f.iter().map(Vec::len).max().unwrap_or(0).to_string(),
        num(float(f.iter().filter(|c| c.len() > 3).count()) / GRIDS),
    ]
}

/// (the worst sum of a fall, R; the falls under `BAR_R` a grid)
fn losses(f: &[Vec<f64>]) -> (f64, f64) {
    let sums: Vec<f64> = f.iter().map(|c| c.iter().sum()).collect();
    (
        sums.iter().copied().fold(0.0, f64::min),
        float(sums.iter().filter(|&&s| s < BAR_R).count()) / GRIDS,
    )
}

/// The mean over the grids of each grid's drawdown, $.
fn dd(v: &[&Lot]) -> f64 {
    let mut by: BTreeMap<u32, Vec<(i64, f64)>> = BTreeMap::new();
    for l in v {
        by.entry(l.phase).or_default().push((l.t_out, l.usd()));
    }
    by.values_mut().map(|x| drawdown_of(x).0).sum::<f64>() / float(by.len())
}

/// The lots of every coin but `coin`.
fn without<'a>(lots: &[&'a Lot], coin: Option<&str>) -> Vec<&'a Lot> {
    lots.iter()
        .copied()
        .filter(|l| coin != Some(l.coin.as_str()))
        .collect()
}

/// The cell's own log: blows before the last end of their side, moves measured from before it, lots of one grid, coin and side open at once, lots not left by the stop whose end is not the exit and `LEARN_MS`, stopped lots whose end
/// is sooner than that, orders whose wave never ends, orders the fill rules refused.
fn checks(orders: &[Order], held: &[Held]) -> [usize; 7] {
    let left = left_of(held, TURN);
    let (mut early, mut old, mut off, mut short) = (0, 0, 0, 0);
    for v in sides(orders, TURN).values() {
        let mut end = i64::MIN;
        for &o in v {
            early += usize::from(o.t_blow < end);
            old += usize::from(o.t_ref < end);
            if let Some((how, t_out)) = left.get(&key(o)).filter(|_| o.filled) {
                let learnt = t_out.saturating_add(LEARN_MS);
                off += usize::from(how != "stop" && o.t_end != learnt);
                // a turn that never comes holds the side to the tape's last print, which may be the exit's
                short += usize::from(how == "stop" && o.t_end < learnt && o.t_end != *t_out);
            }
            end = end_of(o, &left);
        }
    }
    let mut lots: Vec<&Lot> = held
        .iter()
        .map(|h| &h.lot)
        .filter(|l| l.cell == TURN)
        .collect();
    lots.sort_by(|a, b| (a.phase, &a.coin, a.sd, a.t_in).cmp(&(b.phase, &b.coin, b.sd, b.t_in)));
    let open = lots
        .windows(2)
        .filter(|w| {
            matches!(w, [a, b] if (a.phase, &a.coin, a.sd) == (b.phase, &b.coin, b.sd) && b.t_in < a.t_out)
        })
        .count();
    let of = || orders.iter().filter(|o| o.cell == TURN);
    [
        early,
        old,
        open,
        off,
        short,
        of().filter(|o| o.t_gone == i64::MAX).count(),
        of().filter(|o| o.gone == "refused").count(),
    ]
}

/// The blows and lots of one cell in one set, before the deposit.
struct Side<'a> {
    blows: BTreeSet<Key>,
    lots: Vec<&'a Lot>,
}

impl Side<'_> {
    fn keys(&self) -> BTreeSet<Key> {
        self.lots.iter().map(|l| key_of(l)).collect()
    }
}

#[allow(clippy::too_many_lines)]
fn blind(args: &Args) -> Result<()> {
    let days = read_days(&args.days)?;
    let orders = read_orders(&args.runs, ours)?;
    let held = read_lots(&args.runs, &orders, &days, ours)?;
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
                &days,
            )
        })
        .collect();
    let chains = spans(&orders, &left_of(&held, STATE));
    let mut b_t = Table::new(
        "turn-blind.tsv",
        "set s1_blows s1_blows_refused s1_lots s1_lots_refused refused_lots_of_1504 own_blows own_lots turn_blows turn_lots stops held_s_median held_s_p90 held_s_max",
    );
    let mut f_t = Table::new(
        "turn-blind-falls.tsv",
        "set cell falls lots_in longest falls_over_3",
    );
    let mut c_t = Table::new(
        "turn-blind-checks.tsv",
        "cell blows_before_the_last_end moves_from_before_the_end lots_open_at_once not_stop_end_not_exit_plus_4 stop_end_before_exit_plus_4 never_ends refused",
    );
    let mut line = vec![TURN.to_string()];
    line.extend(checks(&orders, &held).iter().map(ToString::to_string));
    c_t.push(&line);
    for (set, s) in SETS {
        let of = |cell: u32| Side {
            blows: orders
                .iter()
                .zip(&steps)
                .filter(|(o, &step)| {
                    let l = Lot {
                        step,
                        ..Lot::default()
                    };
                    o.cell == cell && l.in_set(s)
                })
                .map(|(o, _)| key(o))
                .collect(),
            lots: held
                .iter()
                .map(|h| &h.lot)
                .filter(|l| l.cell == cell && l.in_set(s))
                .collect(),
        };
        let (base, s1, s2) = (of(BASE), of(STATE), of(TURN));
        let of_1504 = base.keys();
        let refused: Vec<&&Lot> = s1
            .lots
            .iter()
            .filter(|l| !s2.blows.contains(&key_of(l)))
            .collect();
        let own: Vec<&&Lot> = s2
            .lots
            .iter()
            .filter(|l| !s1.blows.contains(&key_of(l)))
            .collect();
        // seconds from the exit's print (and the 4 ms of learning it) to the end of the hold of each stopped lot
        let end: HashMap<Key, i64> = orders
            .iter()
            .filter(|o| o.cell == TURN && o.filled)
            .map(|o| (key(o), o.t_end))
            .collect();
        let mut waited: Vec<f64> = held
            .iter()
            .filter(|h| h.lot.cell == TURN && h.lot.in_set(s) && h.end == "stop")
            .filter_map(|h| {
                end.get(&key_of(&h.lot)).map(|&e| {
                    float(usize::try_from(e - h.lot.t_out - LEARN_MS).unwrap_or(0)) / 1000.0
                })
            })
            .collect();
        waited.sort_by(f64::total_cmp);
        let per = |n: usize| num(float(n) / GRIDS);
        b_t.push(&[
            set.into(),
            per(s1.blows.len()),
            per(s1.blows.difference(&s2.blows).count()),
            per(s1.lots.len()),
            per(refused.len()),
            per(refused
                .iter()
                .filter(|l| of_1504.contains(&key_of(l)))
                .count()),
            per(s2.blows.difference(&s1.blows).count()),
            per(own.len()),
            per(s2.blows.len()),
            per(s2.lots.len()),
            per(waited.len()),
            num(quantile(&waited, 500)),
            num(quantile(&waited, 900)),
            num(waited.last().copied().unwrap_or(f64::NAN)),
        ]);
        for (cell, side) in [(BASE, &base), (STATE, &s1), (TURN, &s2)] {
            let mut line = vec![set.into(), cell.to_string()];
            line.extend(lengths(&falls(&chains, &side.lots)));
            f_t.push(&line);
        }
    }
    for t in [&b_t, &f_t, &c_t] {
        t.write(&args.out)?;
    }
    holds(&orders, &held).write(&args.out)?;
    Ok(())
}

/// Every stopped lot of the cell with the end of its hold, for a second reading of the turn: its own id, coin, side, fill, exit, fill price, the grid's bar offset, the end.
fn holds(orders: &[Order], held: &[Held]) -> Table {
    let mut t = Table::new(
        "turn-holds.tsv",
        "id coin sd t_in_ms t_out_ms p_in mo end_ms",
    );
    let end: HashMap<Key, i64> = orders
        .iter()
        .filter(|o| o.cell == TURN && o.filled)
        .map(|o| (key(o), o.t_end))
        .collect();
    let stopped = held
        .iter()
        .filter(|h| h.lot.cell == TURN && h.end == "stop");
    for (id, h) in stopped.enumerate() {
        let l = &h.lot;
        let mo = OFFSETS.iter().find(|x| x.0 == l.phase).map_or(-1, |x| x.1);
        t.push(&[
            id.to_string(),
            l.coin.clone(),
            l.sd.to_string(),
            l.t_in.to_string(),
            l.t_out.to_string(),
            format!("{}", l.p_in),
            mo.to_string(),
            end.get(&key_of(l))
                .map_or_else(|| "-".to_string(), ToString::to_string),
        ]);
    }
    t
}

#[allow(clippy::too_many_lines)]
fn money(args: &Args, walk: &Path) -> Result<()> {
    let (names, days, mut lots) = load_based(&args.runs, walk, &args.days, BASE)?;
    // the step of the day before, as `short.rs` cuts the fine step
    for l in &mut lots {
        l.step = step_before(l, &days);
    }
    let orders = read_orders(&args.runs, ours)?;
    let out = read_lots(&args.runs, &orders, &days, ours)?;
    let chains = spans(&orders, &left_of(&out, STATE));
    let blows_of_turn: BTreeSet<Key> = orders.iter().filter(|o| o.cell == TURN).map(key).collect();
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
        only: CELLS.to_vec(),
        draws: args.draws,
        seed: args.seed,
    };
    let mut r_t = Table::new(
        "turn-rows.tsv",
        "set cell lots usd pct usd_lo usd_hi d_vs_1504 d_lo d_hi d_vs_s1 s1_lo s1_hi kept new lost new_r lost_r",
    );
    let mut d_t = Table::new(
        "turn-dd.tsv",
        "set coins cell usd dd_usd size_to_1504_dd usd_at_1504_dd d_vs_1504 d_lo d_hi d_vs_s1_at_the_same_dd s1_lo s1_hi over_1504",
    );
    let mut x_t = Table::new(
        "turn-refused.tsv",
        "set s1_lots s1_lots_refused their_r their_r_lo their_r_hi of_them_lots_of_1504 their_r_of_1504 lots_of_the_cell_not_in_s1 their_r_own",
    );
    let mut f_t = Table::new(
        "turn-falls.tsv",
        "set cell falls lots_in longest falls_over_3 worst_sum_r falls_under_minus_5r",
    );
    let mut m_t = Table::new(
        "turn-marks.tsv",
        "set at_1504_dd_over_1504 without_irys worst_fall_r falls_under_minus_5r",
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
        let [base, s1, s2] = CELLS.map(held);
        let usd_blocks = |v: &[&Lot]| blocks_of(v.iter().copied(), Lot::usd);
        let (at_base, at_s1) = (usd_blocks(&base), usd_blocks(&s1));
        for (cell, v) in CELLS.into_iter().zip([&base, &s1, &s2]) {
            let blocks = usd_blocks(v);
            let total: f64 = blocks.iter().sum();
            let (_, lo, hi, _, _) = read.band(&blocks);
            let (d, d_lo, d_hi, _, _) = read.band(&minus(&blocks, &at_base));
            let (e, e_lo, e_hi, _, _) = read.band(&minus(&blocks, &at_s1));
            let [kept, new, lost, _] = split(&base, v);
            let r = |x: &[&Lot]| num(x.iter().map(|l| l.usd() / R_USD).sum::<f64>() / GRIDS);
            r_t.push(&[
                set.into(),
                cell.to_string(),
                num(float(v.len()) / GRIDS),
                num(total),
                num(total / DEPOSIT * 100.0),
                num(lo),
                num(hi),
                num(d),
                num(d_lo),
                num(d_hi),
                num(e),
                num(e_lo),
                num(e_hi),
                num(float(kept.len()) / GRIDS),
                num(float(new.len()) / GRIDS),
                num(float(lost.len()) / GRIDS),
                r(&new),
                r(&lost),
            ]);
            let f = falls(&chains, v);
            let (worst, under) = losses(&f);
            let mut line = vec![set.into(), cell.to_string()];
            line.extend(lengths(&f));
            line.extend([num(worst), num(under)]);
            f_t.push(&line);
        }
        // the $ at the drawdown of 1504 (the size cut), with every coin and without one
        let (top, _) = without_best(&s2, &[]);
        let mut ratio = [f64::NAN; 2];
        for (name, coin) in [
            ("all", None),
            ("without_irys", Some(COIN)),
            ("without_top", Some(top.as_str())),
        ] {
            let three = [&base, &s1, &s2].map(|v| without(v, coin));
            let [b, one, _] = &three;
            let (b_blocks, b_dd) = (usd_blocks(b), dd(b));
            let scaled = |v: &[&Lot]| -> (f64, Vec<f64>) {
                let k = b_dd / dd(v);
                (k, usd_blocks(v).iter().map(|x| x * k).collect())
            };
            let (_, one_at) = scaled(one);
            let b_usd: f64 = b_blocks.iter().sum();
            let label = coin.map_or_else(|| name.to_string(), |c| format!("{name}:{c}"));
            for (cell, v) in CELLS.into_iter().zip(&three) {
                let (k, at) = scaled(v);
                let total: f64 = at.iter().sum();
                let (d, d_lo, d_hi, _, _) = read.band(&minus(&at, &b_blocks));
                let (e, e_lo, e_hi, _, _) = read.band(&minus(&at, &one_at));
                if cell == TURN {
                    let slot = usize::from(name == "without_irys");
                    if let Some(x) = ratio.get_mut(slot).filter(|_| name != "without_top") {
                        *x = total / b_usd;
                    }
                }
                d_t.push(&[
                    set.into(),
                    label.clone(),
                    cell.to_string(),
                    num(usd_blocks(v).iter().sum()),
                    num(dd(v)),
                    num(k),
                    num(total),
                    num(d),
                    num(d_lo),
                    num(d_hi),
                    num(e),
                    num(e_lo),
                    num(e_hi),
                    num(total / b_usd),
                ]);
            }
        }
        let (worst, under) = losses(&falls(&chains, &s2));
        m_t.push(&[
            set.into(),
            num(ratio[0]),
            num(ratio[1]),
            num(worst),
            num(under),
        ]);
        let refused: Vec<&Lot> = s1
            .iter()
            .copied()
            .filter(|l| !blows_of_turn.contains(&key_of(l)))
            .collect();
        let of_1504: BTreeSet<Key> = base.iter().map(|l| key_of(l)).collect();
        let was: Vec<&Lot> = refused
            .iter()
            .copied()
            .filter(|l| of_1504.contains(&key_of(l)))
            .collect();
        let s1_keys: BTreeSet<Key> = s1.iter().map(|l| key_of(l)).collect();
        let own: Vec<&Lot> = s2
            .iter()
            .copied()
            .filter(|l| !s1_keys.contains(&key_of(l)))
            .collect();
        let r = |x: &[&Lot]| x.iter().map(|l| l.usd() / R_USD).sum::<f64>() / GRIDS;
        let (_, r_lo, r_hi, _, _) =
            read.band(&blocks_of(refused.iter().copied(), |l| l.usd() / R_USD));
        let per = |n: usize| num(float(n) / GRIDS);
        x_t.push(&[
            set.into(),
            per(s1.len()),
            per(refused.len()),
            num(r(&refused)),
            num(r_lo),
            num(r_hi),
            per(was.len()),
            num(r(&was)),
            per(own.len()),
            num(r(&own)),
        ]);
    }
    for t in [&r_t, &read.books(), &d_t, &x_t, &f_t, &m_t] {
        t.write(&args.out)?;
    }
    Ok(())
}

pub fn run(args: &Args) -> Result<()> {
    match &args.walk {
        None => blind(args),
        Some(walk) => money(args, walk),
    }
}

#[cfg(test)]
#[path = "turn_tests.rs"]
mod tests;
