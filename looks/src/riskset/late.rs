//! TK-1125 H-601, the take on a late clock: live (`base`), LS and LST at a flight of d ms (`--flight-ms`), the take standing 2 d after
//! the fill; LST also with the ms in which the sell arrives dead. `--base` and `--life` are the two books of that flight (one clock d / d).
//! With `--runs` the two books are the cells `--base-cell` / `--life-cell` of one walk instead, the exits without a walked price
//! charged from cell `--charge-cell` of the same walk. Rows beside: `life` = the life of 1 s alone, `take` = the take alone.
//! Descriptive: no verdict word. Owner: «и еще попробуй сэмулировать задержку на сигнал уже сетевую. посмотреть как будет изменяться
//! стратегия».

use std::collections::BTreeMap;
use std::fmt::Write as _;

use alpha::wickentry::book::read::drawdown_of;
use alpha::wickentry::book::{locked, Pool};
use anyhow::{ensure, Context, Result};

use super::lots::{self, Lot, DAY_MS};
use super::money::{self, Book, Span, Trade, GRIDS};
use super::{books, row, walk, Args};

/// Of a block of days, one grid: (the $, its highest running sum, its lowest, the largest fall inside it).
#[derive(Clone, Copy, Default)]
struct Run {
    total: f64,
    high: f64,
    low: f64,
    fall: f64,
}

/// `[block][grid]`, the blocks by the day of the fill, three days each.
fn blocks(span: &Span, v: &[&Trade]) -> Vec<[Run; 4]> {
    let count = span.days.div_ceil(3);
    let mut out = vec![[Run::default(); 4]; count];
    for (g, grid) in GRIDS.iter().enumerate() {
        let mut exits: Vec<Vec<(i64, f64)>> = vec![Vec::new(); count];
        for t in v.iter().filter(|t| t.l.grid == *grid) {
            if let Some(e) = exits.get_mut(span.day(t.l.t_in) / 3) {
                e.extend(t.pieces.iter().map(|p| (p.t, p.pnl)));
            }
        }
        for (block, mine) in out.iter_mut().zip(&mut exits) {
            mine.sort_by_key(|e| e.0);
            let mut r = Run::default();
            for &(_, pnl) in mine.iter() {
                r.total += pnl;
                r.high = r.high.max(r.total);
                r.low = r.low.min(r.total);
                r.fall = r.fall.max(r.high - r.total);
            }
            if let Some(x) = block.get_mut(g) {
                *x = r;
            }
        }
    }
    out
}

/// ($, fall) of the blocks in the order drawn, the mean of the grids.
fn path(b: &[[Run; 4]], order: &[usize]) -> (f64, f64) {
    let (mut usd, mut fall) = (0.0, 0.0);
    for g in 0..4 {
        let (mut total, mut high, mut deep) = (0.0f64, 0.0f64, 0.0f64);
        for &i in order {
            let r = b.get(i).and_then(|x| x.get(g)).copied().unwrap_or_default();
            deep = deep.max(r.fall).max(high - (total + r.low));
            high = high.max(total + r.high);
            total += r.total;
        }
        usd += total / 4.0;
        fall += deep / 4.0;
    }
    (usd, fall)
}

/// The draws of `money::band`: blocks drawn again with replacement.
fn draws(len: usize) -> Vec<Vec<usize>> {
    let mut state = 1u64.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let n = u64::try_from(len.max(1)).unwrap_or(1);
    (0..money::DRAWS)
        .map(|_| {
            (0..len)
                .map(|_| {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    usize::try_from(state % n).unwrap_or(0)
                })
                .collect()
        })
        .collect()
}

fn quantiles(mut x: Vec<f64>) -> [f64; 3] {
    x.sort_by(f64::total_cmp);
    [5, 50, 95].map(|q| {
        x.get(x.len().saturating_sub(1) * q / 100)
            .copied()
            .unwrap_or(0.0)
    })
}

/// The mean of the five deepest falls (from a high of the closed $ to the next), the mean of the grids; a fall not there is zero.
fn five_deepest(v: &[&Trade]) -> f64 {
    let mut out = 0.0;
    for grid in GRIDS {
        let mut exits: Vec<(i64, f64)> = v
            .iter()
            .filter(|t| t.l.grid == grid)
            .flat_map(|t| t.pieces.iter().map(|p| (p.t, p.pnl)))
            .collect();
        exits.sort_by_key(|e| e.0);
        let (mut total, mut high, mut deep) = (0.0f64, 0.0f64, 0.0f64);
        let mut falls: Vec<f64> = Vec::new();
        for (_, pnl) in exits {
            total += pnl;
            if total >= high {
                if deep > 0.0 {
                    falls.push(deep);
                }
                (high, deep) = (total, 0.0);
            } else {
                deep = deep.max(high - total);
            }
        }
        if deep > 0.0 {
            falls.push(deep);
        }
        falls.sort_by(|a, b| b.total_cmp(a));
        out += falls.iter().take(5).sum::<f64>() / 5.0 / 4.0;
    }
    out
}

fn fall_of(v: &[&Trade]) -> f64 {
    GRIDS
        .iter()
        .map(|&grid| {
            let mut exits: Vec<(i64, f64)> = v
                .iter()
                .filter(|t| t.l.grid == grid)
                .flat_map(|t| t.pieces.iter().map(|p| (p.t, p.pnl)))
                .collect();
            drawdown_of(&mut exits).0 / 4.0
        })
        .sum()
}

/// The closed $ by the calendar month of their study day, the mean of the grids.
pub(super) fn months(v: &[&Trade]) -> BTreeMap<String, f64> {
    let mut out = BTreeMap::new();
    for p in v.iter().flat_map(|t| &t.pieces) {
        *out.entry(row::month(p.t)).or_default() += p.pnl / 4.0;
    }
    out
}

const HEAD: &str = "flight\tset\tside\trow\tusd\ttrades\tfall\tfall5\tminus\tplus_minus\twin_loss\tworst\tlive_at_fall\tover_live_at_fall\tdiff\tdiff5\tdiff50\tdiff95\tdfall\tdfall5\tdfall50\tdfall95\tvs_ls\tls5\tls50\tls95\tmonths\n";

fn table(span: &Span, flight: i64, rows: &[(&str, &Book)]) -> Result<String> {
    let mut out = String::from(HEAD);
    let order = draws(span.days.div_ceil(3));
    for (set, name) in [(1usize, "fine"), (0, "every")] {
        for (side, side_name) in [(0i8, "all"), (1, "long"), (-1, "short")] {
            let of = |book: &Book| -> Result<Vec<usize>> {
                let v = book.sets.get(set).context("no set")?;
                Ok((0..v.len())
                    .filter(|&i| side == 0 || v.get(i).is_some_and(|t| t.l.sd == side))
                    .collect())
            };
            let mut books: Vec<(&str, Vec<&Trade>)> = Vec::new();
            for &(row, book) in rows {
                let v = book.sets.get(set).context("no set")?;
                books.push((
                    row,
                    of(book)?.into_iter().filter_map(|i| v.get(i)).collect(),
                ));
            }
            let live = books.first().context("no live set")?.1.clone();
            let ls = books
                .iter()
                .find(|b| b.0 == "LS")
                .context("no LS row")?
                .1
                .clone();
            let base = money::sums(span, &live);
            let base_fall = fall_of(&live);
            let base_blocks = blocks(span, &live);
            let ls_usd = money::sums(span, &ls).usd;
            for (row, v) in &books {
                let s = money::sums(span, v);
                let [p5, p50, p95] = money::band(span, v, &live);
                let [l5, l50, l95] = money::band(span, v, &ls);
                let mine = blocks(span, v);
                let [f5, f50, f95] = quantiles(
                    order
                        .iter()
                        .map(|o| path(&mine, o).1 - path(&base_blocks, o).1)
                        .collect(),
                );
                let fall = fall_of(v);
                let at_fall = base.usd * fall / base_fall;
                let _ = write!(out, "{flight}\t{name}\t{side_name}\t{row}");
                for x in [
                    s.usd,
                    s.trades,
                    fall,
                    five_deepest(v),
                    s.minus,
                    (s.usd - s.minus) / -s.minus,
                    s.win_loss,
                    s.worst,
                    at_fall,
                    s.usd - at_fall,
                    s.usd - base.usd,
                    p5,
                    p50,
                    p95,
                    fall - base_fall,
                    f5,
                    f50,
                    f95,
                    s.usd - ls_usd,
                    l5,
                    l50,
                    l95,
                ] {
                    let _ = write!(out, "\t{x:.3}");
                }
                let said: Vec<String> = months(v)
                    .iter()
                    .map(|(m, usd)| format!("{m}:{usd:.1}"))
                    .collect();
                let _ = writeln!(out, "\t{}", said.join(","));
            }
        }
    }
    Ok(out)
}

/// The two books of one flight: the stored ones of `book flight --lots`, or two cells of the runs and their walk at this flight.
fn books_of(
    a: &Args,
    steps: &lots::Steps,
    first: i64,
    last: i64,
    said: &mut String,
) -> Result<(Vec<Lot>, Vec<Lot>)> {
    let d = a.flight_ms;
    if a.runs.is_empty() {
        return Ok((
            lots::read(&a.base, steps, first, last, d)?,
            lots::read(&a.life, steps, first, last, d)?,
        ));
    }
    let walk = a.walk.as_ref().context("the walk of the runs")?;
    let days = a.days.as_ref().context("--days")?;
    let pool = Pool {
        runs: a.runs.clone(),
        walk: walk.clone(),
        cell: a.charge_cell,
    };
    let dropped = row::drops(&a.drop)?;
    let _ = writeln!(said, "charge_cell\t{}", a.charge_cell);
    let mut of = |cell: u32| -> Result<Vec<Lot>> {
        let mut v = lots::from_runs(&a.runs, walk, days, cell, steps, (first, last), Some(&pool))?;
        let had = v.len();
        v.retain(|l| !row::is_dropped(&dropped, l));
        for l in &mut v {
            l.flight = d;
        }
        let _ = writeln!(said, "cell {cell}\tdropped {}", had - v.len());
        Ok(v)
    };
    Ok((of(a.base_cell)?, of(a.life_cell)?))
}

pub fn run(a: &Args) -> Result<String> {
    if !a.runs.is_empty() {
        locked(a.from, a.to, a.opened.as_deref())?;
    }
    let steps = lots::steps(&a.ticks)?;
    let (first, last) = (money::day_of(a.from), money::day_of(a.to));
    let d = a.flight_ms;
    let mut said = String::new();
    let (mut base, mut life) = books_of(a, &steps, first, last, &mut said)?;
    // the stored books read the day after for the exits still open; the runs stop at the last day asked for
    let tape_last = if a.runs.is_empty() { last + 1 } else { last };
    for (name, v) in [("base", &mut base), ("life", &mut life)] {
        walk::prints(v, &a.tape, tape_last, a.threads)?;
        let (hours, fetched, absent) = books::mark(v, &a.store, a.threads, a.stored_only)?;
        let _ = writeln!(
            said,
            "flight {d}\t{name}\tlots {}\tcoin_hours {hours}\tfetched {fetched}\tabsent {absent}",
            v.len()
        );
        ensure!(!v.is_empty(), "no lot in the {name} book");
        ensure!(
            v.iter().all(|l| l.t_in < (last + 1) * DAY_MS),
            "a later lot"
        );
    }
    // the same lots, the take's first ms of standing taken away
    let mut dead = life.clone();
    for l in &mut dead {
        let at = l.t_in + 2 * l.flight;
        l.quals.retain(|q| q.0 > at);
    }
    let span = Span {
        first,
        days: usize::try_from(last - first + 1).unwrap_or(1),
    };
    let live = money::book(&base, false, false, 0, false);
    let ls = money::book(&life, true, false, 0, false);
    let lst = money::book(&life, true, true, 0, false);
    let lst_dead = money::book(&dead, true, true, 0, false);
    let life_alone = money::book(&life, false, false, 0, false);
    let take_alone = money::book(&base, false, true, 0, false);
    let rows = [
        ("live", &live),
        ("LS", &ls),
        ("LST", &lst),
        ("LST_dead", &lst_dead),
        ("life", &life_alone),
        ("take", &take_alone),
    ];
    let save = |name: &str, text: &str| {
        std::fs::write(a.out.join(name), text).with_context(|| format!("write {name}"))
    };
    save("late.tsv", &table(&span, d, &rows)?)?;
    for (row, book) in rows {
        if let Some(v) = book.sets.get(1) {
            save(&format!("lots-{row}-fine.tsv"), &money::dump(v))?;
        }
    }
    Ok(said)
}
