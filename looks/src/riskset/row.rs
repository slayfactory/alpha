//! `--stage row` (`kb/task/TK-1125/new-days-freeze.md` § 4, «Three risk levers in one book»): live, LS and LST of a stretch of days
//! given as arguments, one 500 $ deposit a grid. LS = the order's life of 1 s and the size by the book; LST = LS and the take of
//! 2.5 % on half. `LST_dead` = LST with the prints of the ms in which the sell arrives not filling it.
//!
//! The row's yes: the sum of the pluses over the sum of the minuses, times live's, in 3-day blocks and in coin-days (the wider
//! band), has its 5 % end above 1 and the $ are not more than 20 % under live's. LS is read before LST; the fine step carries the
//! answer, every contract is a row beside.
//!
//!
//! An exit without a walked price is charged from the walked lots of cell 1504 (§ 2a); `row-raw.tsv` = the same rows with every such
//! lot at the model's price (the engine's, raw prints). `falls.tsv` = the largest fall of each row less live's, in 3-day blocks.
//!
//! Owner: «я про новое. что снизит рисковую нагрузку»

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use alpha::wickentry::book::read::drawdown_of;
use alpha::wickentry::book::{locked, Pool};
use anyhow::{ensure, Context, Result};
use chrono::{Days, NaiveDate};

use super::lots::{self, Lot, DAY_MS};
use super::money::{day_of, granted, n, study_day, trade, Trade, DRAWS, GRIDS};
use super::{books, walk, Args};

/// The five deepest falls of a grid's path.
const DEEPEST: usize = 5;
/// A lot of this many planned risks and more is a big winner.
const BIG_R: f64 = 3.0;
/// The planned risk of a lot at its full size, $.
const RISK_USD: f64 = 5.0;
/// The yes: the $ not more than 20 % under live's.
const KEPT: f64 = 0.8;
/// (name, the life of 1 s and the size rule, the take, the sell's arrival ms dead)
const ROWS: [(&str, bool, bool, bool); 4] = [
    ("live", false, false, false),
    ("LS", true, false, false),
    ("LST", true, true, false),
    ("LST_dead", true, true, true),
];

const HEAD: &str = "days\tset\tside\trow\tusd\ttrades\tfall\tfall5\tplus\tminus\tpm\tpm_x_live\tblk5\tblk50\tblk95\tcd5\tcd50\tcd95\tusd_x_live\twin_loss\tlive_at_fall\tover_live_at_fall\tlots_3r\tworst\tmonths\tanswer\n";

/// The falls of a path of closed $ from one high to the next, deepest first.
pub(super) fn falls(exits: &[(i64, f64)]) -> Vec<f64> {
    let mut v = exits.to_vec();
    v.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let (mut at, mut high, mut now) = (0.0f64, 0.0f64, 0.0f64);
    let mut out = Vec::new();
    for (_, pnl) in v {
        at += pnl;
        if at >= high {
            if now > 0.0 {
                out.push(now);
            }
            (high, now) = (at, 0.0);
        } else {
            now = now.max(high - at);
        }
    }
    if now > 0.0 {
        out.push(now);
    }
    out.sort_by(|a, b| b.total_cmp(a));
    out
}

/// The pluses and the minuses (as a positive sum) of one unit of days.
type Sides = (f64, f64);

/// The row's pluses over minuses over live's, the units drawn again with replacement: (5 %, 50 %, 95 %). Set and live are drawn
/// together. A draw without a minus on either side has no ratio and is left out.
pub(super) fn ratio_band(units: &[(Sides, Sides)]) -> [f64; 3] {
    let mut state = 1u64.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let len = u64::try_from(units.len().max(1)).unwrap_or(1);
    let mut draws = Vec::with_capacity(DRAWS);
    for _ in 0..DRAWS {
        let (mut row, mut live) = ((0.0, 0.0), (0.0, 0.0));
        for _ in 0..units.len() {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let i = usize::try_from(state % len).unwrap_or(0);
            if let Some((r, l)) = units.get(i) {
                row = (row.0 + r.0, row.1 + r.1);
                live = (live.0 + l.0, live.1 + l.1);
            }
        }
        let x = (row.0 / row.1) / (live.0 / live.1);
        if x.is_finite() {
            draws.push(x);
        }
    }
    draws.sort_by(f64::total_cmp);
    [5, 50, 95].map(|q| {
        draws
            .get(draws.len().saturating_sub(1) * q / 100)
            .copied()
            .unwrap_or(f64::NAN)
    })
}

/// The wider of two bands: its 5 % end carries the answer.
pub(super) fn wider(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    let width = |x: [f64; 3]| x[2] - x[0];
    if width(b) > width(a) {
        b
    } else {
        a
    }
}

pub(super) fn yes(low: f64, usd: f64, live_usd: f64) -> bool {
    low > 1.0 && usd >= KEPT * live_usd
}

/// The largest fall of a path of lots: the blocks `order` names, one after another, the pieces of a block in time.
pub(super) fn path_fall(by_block: &[Vec<(i64, f64)>], order: &[usize]) -> f64 {
    let (mut at, mut high, mut deep) = (0.0f64, 0.0f64, 0.0f64);
    for &i in order {
        for &(_, pnl) in by_block.get(i).map_or(&[][..], Vec::as_slice) {
            at += pnl;
            high = high.max(at);
            deep = deep.max(high - at);
        }
    }
    deep
}

/// The row's largest fall less live's (the mean of the grids), the 3-day blocks drawn again with replacement, the same blocks for
/// both: (5 %, 50 %, 95 %) and the share of the draws where the row's fall is the smaller.
fn fall_band(span: &Span, row: &[&Trade], live: &[&Trade]) -> ([f64; 3], f64) {
    let blocks = span.days.div_ceil(3).max(1);
    let split = |v: &[&Trade]| -> Vec<Vec<Vec<(i64, f64)>>> {
        GRIDS
            .iter()
            .map(|&grid| {
                let mut by = vec![Vec::new(); blocks];
                for t in v.iter().filter(|t| t.l.grid == grid) {
                    if let Some(b) = by.get_mut(span.day(t.l.t_in) / 3) {
                        b.extend(t.pieces.iter().map(|p| (p.t, p.pnl)));
                    }
                }
                for b in &mut by {
                    b.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
                }
                by
            })
            .collect()
    };
    let (row, live) = (split(row), split(live));
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let len = u64::try_from(blocks).unwrap_or(1);
    let mut draws = Vec::with_capacity(DRAWS);
    let mut order = vec![0usize; blocks];
    for _ in 0..DRAWS {
        for i in &mut order {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            *i = usize::try_from(state % len).unwrap_or(0);
        }
        let diff: f64 = row
            .iter()
            .zip(&live)
            .map(|(r, l)| path_fall(r, &order) - path_fall(l, &order))
            .sum::<f64>()
            / n(GRIDS.len());
        draws.push(diff);
    }
    draws.sort_by(f64::total_cmp);
    let band = [5, 50, 95].map(|q| {
        draws
            .get(draws.len().saturating_sub(1) * q / 100)
            .copied()
            .unwrap_or(f64::NAN)
    });
    let less = n(draws.iter().filter(|d| **d < 0.0).count()) / n(draws.len());
    (band, less)
}

fn falls_table(span: &Span, days: &str, live: &[Lot], life: &[Lot], dead: &[Lot]) -> String {
    let mut out =
        String::from("days\tset\trow\tusd\tfall\tfall_less_live\td5\td50\td95\tshare_less\n");
    for (fine, set) in [(true, "fine"), (false, "every")] {
        let base = book(live, fine, false, false);
        let base: Vec<&Trade> = base.iter().collect();
        let lv = stat(&base);
        for &(name, of_life, take, arrival_dead) in &ROWS {
            let lots = match (of_life, arrival_dead) {
                (false, _) => live,
                (true, false) => life,
                (true, true) => dead,
            };
            let v = book(lots, fine, of_life, take);
            let v: Vec<&Trade> = v.iter().collect();
            let s = stat(&v);
            let (d, less) = fall_band(span, &v, &base);
            let _ = writeln!(
                out,
                "{days}\t{set}\t{name}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{less:.3}",
                s.usd,
                s.fall,
                s.fall - lv.fall,
                d[0],
                d[1],
                d[2]
            );
        }
    }
    out
}

struct Span {
    first: i64,
    days: usize,
}

impl Span {
    fn day(&self, t: i64) -> usize {
        usize::try_from(study_day(t) - self.first)
            .unwrap_or(0)
            .min(self.days - 1)
    }
}

#[derive(Default)]
struct Stat {
    usd: f64,
    trades: f64,
    fall: f64,
    fall5: f64,
    plus: f64,
    minus: f64,
    win_loss: f64,
    lots_3r: f64,
    worst: f64,
    months: BTreeMap<String, f64>,
}

/// The calendar month of a study day.
pub(super) fn month(t: i64) -> String {
    NaiveDate::default()
        .checked_add_days(Days::new(u64::try_from(study_day(t)).unwrap_or(0)))
        .map_or_else(String::new, |d| d.format("%Y-%m").to_string())
}

fn stat(v: &[&Trade]) -> Stat {
    let mut s = Stat::default();
    for grid in GRIDS {
        let exits: Vec<(i64, f64)> = v
            .iter()
            .filter(|t| t.l.grid == grid)
            .flat_map(|t| t.pieces.iter().map(|p| (p.t, p.pnl)))
            .collect();
        for (t, pnl) in &exits {
            *s.months.entry(month(*t)).or_default() += pnl / 4.0;
        }
        s.fall5 += falls(&exits).iter().take(DEEPEST).sum::<f64>() / n(DEEPEST) / 4.0;
        s.fall += drawdown_of(&mut exits.clone()).0 / 4.0;
    }
    let (mut wins, mut losses) = (0usize, 0usize);
    for t in v {
        s.usd += t.pnl / 4.0;
        s.worst = s.worst.min(t.pnl);
        if t.pnl > 0.0 {
            wins += 1;
            s.plus += t.pnl / 4.0;
        } else {
            losses += 1;
            s.minus += t.pnl / 4.0;
        }
        if t.pnl >= BIG_R * RISK_USD * t.size / t.l.size {
            s.lots_3r += 1.0 / 4.0;
        }
    }
    s.trades = n(v.len()) / 4.0;
    s.win_loss = (s.plus / n(wins)) / (-s.minus / n(losses));
    s
}

/// The units of the bootstrap: the pluses and minuses of the row and of live by a key of a lot.
fn units<K: Ord>(
    row: &[&Trade],
    live: &[&Trade],
    keys: BTreeSet<K>,
    of: impl Fn(&Trade) -> K,
) -> Vec<(Sides, Sides)> {
    let mut by: BTreeMap<K, (Sides, Sides)> =
        keys.into_iter().map(|k| (k, Default::default())).collect();
    for (v, is_row) in [(row, true), (live, false)] {
        for t in v {
            let u = by.entry(of(t)).or_default();
            let side = if is_row { &mut u.0 } else { &mut u.1 };
            if t.pnl > 0.0 {
                side.0 += t.pnl / 4.0;
            } else {
                side.1 -= t.pnl / 4.0;
            }
        }
    }
    by.into_values().collect()
}

/// 3-day blocks of the span, those without a lot too.
fn blocks(span: &Span, row: &[&Trade], live: &[&Trade]) -> Vec<(Sides, Sides)> {
    let keys = (0..span.days.div_ceil(3)).collect();
    units(row, live, keys, |t| span.day(t.l.t_in) / 3)
}

/// The coin-days with a lot of either side.
fn coin_days(span: &Span, row: &[&Trade], live: &[&Trade]) -> Vec<(Sides, Sides)> {
    units(row, live, BTreeSet::new(), |t| {
        (t.l.coin.clone(), span.day(t.l.t_in))
    })
}

/// The 500 $ rule over one row on one step (`fine`) of the lots.
fn book(lots: &[Lot], fine: bool, ruled: bool, take: bool) -> Vec<Trade<'_>> {
    granted(
        lots.iter()
            .filter(|l| !fine || l.fine)
            .filter_map(|l| trade(l, ruled, take, 0))
            .collect(),
    )
}

fn table(span: &Span, days: &str, live: &[Lot], life: &[Lot], dead: &[Lot]) -> String {
    let mut out = String::from(HEAD);
    for (fine, set) in [(true, "fine"), (false, "every")] {
        let books: Vec<Vec<Trade>> = ROWS
            .iter()
            .map(|&(_, of_life, take, arrival_dead)| {
                let lots = match (of_life, arrival_dead) {
                    (false, _) => live,
                    (true, false) => life,
                    (true, true) => dead,
                };
                book(lots, fine, of_life, take)
            })
            .collect();
        for (side, side_name) in [(0i8, "all"), (1, "long"), (-1, "short")] {
            let pick = |b: &[Trade]| -> Vec<usize> {
                (0..b.len())
                    .filter(|&i| side == 0 || b.get(i).is_some_and(|t| t.l.sd == side))
                    .collect()
            };
            let of = |k: usize| -> Vec<&Trade> {
                books.get(k).map_or_else(Vec::new, |b| {
                    pick(b).into_iter().filter_map(|i| b.get(i)).collect()
                })
            };
            let base = of(0);
            let lv = stat(&base);
            for (k, (name, ..)) in ROWS.iter().enumerate() {
                let v = of(k);
                let s = stat(&v);
                let pm = s.plus / -s.minus;
                let blk = ratio_band(&blocks(span, &v, &base));
                let cd = ratio_band(&coin_days(span, &v, &base));
                let at_fall = lv.usd * s.fall / lv.fall;
                let _ = write!(out, "{days}\t{set}\t{side_name}\t{name}");
                for x in [
                    s.usd,
                    s.trades,
                    s.fall,
                    s.fall5,
                    s.plus,
                    s.minus,
                    pm,
                    pm / (lv.plus / -lv.minus),
                    blk[0],
                    blk[1],
                    blk[2],
                    cd[0],
                    cd[1],
                    cd[2],
                    s.usd / lv.usd,
                    s.win_loss,
                    at_fall,
                    s.usd - at_fall,
                    s.lots_3r,
                    s.worst,
                ] {
                    let _ = write!(out, "\t{x:.3}");
                }
                let months: Vec<String> = s
                    .months
                    .iter()
                    .map(|(m, usd)| format!("{m}:{usd:.1}"))
                    .collect();
                let answer = if k == 0 || !fine || side != 0 {
                    "-"
                } else if yes(wider(blk, cd)[0], s.usd, lv.usd) {
                    "yes"
                } else {
                    "no"
                };
                let _ = writeln!(out, "\t{}\t{answer}", months.join(","));
            }
        }
    }
    out
}

/// The lots of one book: the stored ones (`dir/lots.tsv`), or straight from the runs and their walk.
fn lots_of(
    a: &Args,
    steps: &lots::Steps,
    of_life: bool,
    first: i64,
    last: i64,
    pool: Option<&Pool>,
) -> Result<Vec<Lot>> {
    let (runs, walk, dir, cell) = if of_life {
        (&a.life_runs, &a.life_walk, &a.life, a.life_cell)
    } else {
        (&a.runs, &a.walk, &a.base, a.base_cell)
    };
    if runs.is_empty() {
        return lots::read(dir, steps, first, last, lots::FLIGHT_MS);
    }
    let walk = walk.as_ref().context("the walk of the runs")?;
    let days = a.days.as_ref().context("--days")?;
    lots::from_runs(runs, walk, days, cell, steps, (first, last), pool)
}

/// The life's lots without the prints of the ms in which the sell of the take arrives.
fn arrival_dead(life: &[Lot]) -> Vec<Lot> {
    let mut dead = life.to_vec();
    for l in &mut dead {
        let arrival = l.t_in + 2 * l.flight;
        l.quals.retain(|q| q.0 > arrival);
    }
    dead
}

/// One of the lots to leave out: its coin, filled within a minute of the ms named.
pub(super) fn is_dropped(dropped: &[(String, i64)], l: &Lot) -> bool {
    dropped
        .iter()
        .any(|(coin, t)| *coin == l.coin && (l.t_in - t).abs() < 60_000)
}

/// `COIN:ms` of the lots to leave out.
pub(super) fn drops(said: &[String]) -> Result<Vec<(String, i64)>> {
    said.iter()
        .map(|s| {
            let (coin, ms) = s.split_once(':').context("--drop COIN:ms")?;
            Ok((coin.to_string(), ms.parse().context("--drop COIN:ms")?))
        })
        .collect()
}

pub fn read(a: &Args) -> Result<String> {
    locked(a.from, a.to, a.opened.as_deref())?;
    ensure!(a.from <= a.to, "no day");
    ensure!(
        a.runs.is_empty() == a.life_runs.is_empty(),
        "--runs and --life-runs go together"
    );
    let steps = lots::steps(&a.ticks)?;
    let (first, last) = (day_of(a.from), day_of(a.to));
    let pool = match (&a.walk, a.runs.is_empty()) {
        (Some(walk), false) => Some(Pool {
            runs: a.runs.clone(),
            walk: walk.clone(),
            cell: a.charge_cell,
        }),
        _ => None,
    };
    let dropped = drops(&a.drop)?;
    let mut said = format!(
        "days\t{} .. {}\ncharge_cell\t{}\n",
        a.from, a.to, a.charge_cell
    );
    let mut books_of = |of_life: bool| -> Result<(Vec<Lot>, Vec<f64>)> {
        let kept = |v: Vec<Lot>| -> Vec<Lot> {
            v.into_iter().filter(|l| !is_dropped(&dropped, l)).collect()
        };
        let all = lots_of(a, &steps, of_life, first, last, pool.as_ref())?;
        let had = all.len();
        let v = kept(all);
        let name = if of_life { "life" } else { "live" };
        let _ = writeln!(said, "{name}\tdropped {}", had - v.len());
        // the same lots at the model's price where no exit was walked
        let mut model = Vec::new();
        if pool.is_some() {
            let raw = kept(lots_of(a, &steps, of_life, first, last, None)?);
            ensure!(
                raw.len() == v.len()
                    && raw
                        .iter()
                        .zip(&v)
                        .all(|(x, y)| (x.grid, &x.coin, x.t_in) == (y.grid, &y.coin, y.t_in)),
                "the two charges gave two sets of lots"
            );
            model = raw.iter().map(|l| l.net).collect();
            let charged = |fine: bool| {
                raw.iter()
                    .zip(&v)
                    .filter(|(x, y)| (x.net - y.net).abs() > 1e-12 && (!fine || y.fine))
                    .count()
            };
            let _ = writeln!(
                said,
                "{name}\tcharged {}\tcharged_fine {}",
                charged(false),
                charged(true)
            );
        }
        Ok((v, model))
    };
    let (mut live, live_model) = books_of(false)?;
    let (mut life, life_model) = books_of(true)?;
    for (name, v) in [("live", &mut live), ("life", &mut life)] {
        walk::prints(v, &a.tape, last, a.threads)?;
        let (hours, fetched, absent) = books::mark(v, &a.store, a.threads, a.stored_only)?;
        let _ = writeln!(
            said,
            "{name}\tlots {}\tcoin_hours {hours}\tfetched {fetched}\tabsent {absent}\tno_book {}\tfirst_day {}\tlast_day {}",
            v.len(),
            v.iter().filter(|l| !l.book).count(),
            v.iter().map(|l| l.t_in).min().unwrap_or(0).div_euclid(DAY_MS),
            v.iter().map(|l| l.t_in).max().unwrap_or(0).div_euclid(DAY_MS),
        );
    }
    let dead = arrival_dead(&life);
    let span = Span {
        first,
        days: usize::try_from(last - first + 1).unwrap_or(1),
    };
    let days = format!("{}_{}", a.from, a.to);
    let text = table(&span, &days, &live, &life, &dead);
    let falls = falls_table(&span, &days, &live, &life, &dead);
    let mut files = vec![
        ("row.tsv", text),
        ("falls.tsv", falls),
        ("row-gate.txt", said.clone()),
    ];
    if pool.is_some() {
        for (v, model) in [(&mut live, &live_model), (&mut life, &life_model)] {
            for (l, net) in v.iter_mut().zip(model) {
                l.net = *net;
            }
        }
        let dead = arrival_dead(&life);
        files.push(("row-raw.tsv", table(&span, &days, &live, &life, &dead)));
    }
    for (name, body) in &files {
        std::fs::write(a.out.join(name), body).with_context(|| format!("write {name}"))?;
    }
    Ok(said)
}
