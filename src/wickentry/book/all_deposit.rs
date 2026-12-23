//! TK-1125, the critic's § 2 and § 8 on PS-1504: the 500 $ deposit where orders rest side by side, beside the deposit that refuses
//! a fill; the choice by the price step; the step inside halves of volume, blow and NATR rank. Owner: «проверь еще с ебаным шагом
//! цены монеты» · «почему метрики не написал основные?».

use std::collections::HashSet;

use super::super::super::super::elsewhere::newlist::reinvest;
use super::*;

/// The step over the entry price: the four borders of the bins and the chosen one.
const BORDERS: [f64; 4] = [0.000_05, 0.000_1, 0.000_2, 0.000_5];
const CHOSEN: f64 = 0.000_1;

/// The book of the blows the list's cell has no order for.
const OUTSIDE: &str = "outside";

/// (name, the share it holds: from, to); `rest_001_up` = what the choice leaves out
const BOOKS: [(&str, f64, f64); 9] = [
    ("all", 0.0, f64::INFINITY),
    (OUTSIDE, 0.0, f64::INFINITY),
    ("step_under0005", 0.0, BORDERS[0]),
    ("step_0005_001", BORDERS[0], BORDERS[1]),
    ("step_001_002", BORDERS[1], BORDERS[2]),
    ("step_002_005", BORDERS[2], BORDERS[3]),
    ("step_005_up", BORDERS[3], f64::INFINITY),
    ("under001", 0.0, CHOSEN),
    ("rest_001_up", CHOSEN, f64::INFINITY),
];

/// (coin, day since 1970 UTC) -> the price step
type Ticks = HashMap<(String, i64), f64>;

fn read_ticks(paths: &[PathBuf]) -> Result<Ticks> {
    let mut out = HashMap::new();
    for path in paths {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
        for line in text.lines() {
            let mut f = line.split('\t');
            let (Some(sym), Some(day), Some(step)) = (f.next(), f.next(), f.next()) else {
                continue;
            };
            out.insert((sym.to_string(), tsv::parse(day)?), tsv::parse(step)?);
        }
    }
    Ok(out)
}

/// The step of the coin on the UTC day of the blow over the price.
fn share_of(ticks: &Ticks, coin: &str, t_blow: i64, price: f64) -> Option<f64> {
    ticks
        .get(&(coin.to_string(), t_blow.div_euclid(DAY_MS)))
        .map(|s| s / price)
}

/// One sent order of a grid: when it was sent, when it ended, the $ it would fill, and its lots as (index, exit time, $).
#[derive(Clone, Debug, Default)]
struct Sent {
    at: i64,
    gone: i64,
    usd: f64,
    lots: Vec<(usize, i64, f64)>,
}

/// What the resting deposit did with one grid's orders.
#[derive(Debug, Default)]
struct Rested {
    taken: HashSet<usize>,
    not_sent: usize,
    /// a filled order of the engine that was taken back before its fill
    taken_back: usize,
}

/// Orders rest side by side and hold nothing; a fill that leaves no room for another resting order takes it back `delay` ms later
/// (it may still fill until then); no order is sent while there is no room. A filled lot holds its $ to its exit.
fn rest(orders: &[Sent], delay: i64) -> Rested {
    // (time, sends before ends, the order)
    let mut events: Vec<(i64, u8, usize)> = orders
        .iter()
        .enumerate()
        .flat_map(|(i, o)| [(o.at, 1, i), (o.gone, 2, i)])
        .collect();
    events.sort_unstable();
    let mut held: Vec<(i64, f64)> = Vec::new();
    // the resting orders: the time each stops to rest after a take-back
    let mut live: BTreeMap<usize, Option<i64>> = BTreeMap::new();
    let mut out = Rested::default();
    for (t, kind, i) in events {
        let Some(o) = orders.get(i) else { continue };
        held.retain(|h| h.0 > t);
        let mut used: f64 = held.iter().map(|h| h.1).sum();
        if kind == 1 {
            if used + o.usd <= DEPOSIT + 1e-9 {
                live.insert(i, None);
            } else {
                out.not_sent += 1;
            }
            continue;
        }
        let Some(dead) = live.remove(&i) else {
            continue;
        };
        if dead.is_some_and(|d| d <= t) {
            out.taken_back += usize::from(!o.lots.is_empty());
            continue;
        }
        if o.lots.is_empty() {
            continue;
        }
        for &(lot, exit, usd) in &o.lots {
            out.taken.insert(lot);
            held.push((exit, usd));
            used += usd;
        }
        for (other, dead) in &mut live {
            if dead.is_none()
                && orders
                    .get(*other)
                    .is_some_and(|y| used + y.usd > DEPOSIT + 1e-9)
            {
                *dead = Some(t + delay);
            }
        }
    }
    out
}

/// The planned size of an order that never filled: the stop is a quarter of the blow, 5 % at most.
fn planned_usd(blow_pct: f64) -> f64 {
    let stop = (blow_pct / 4.0).min(5.0) / 100.0;
    (RISK / (stop + FEES)).min(DEPOSIT)
}

/// The send delay of a cell, from its label (`...-4ms-...`).
fn delay_of(label: &str) -> Option<i64> {
    label
        .split('-')
        .find_map(|p| p.strip_suffix("ms").and_then(|v| v.parse().ok()))
}

/// (phase, job, coin, pos, lot): one lot of a cell
type LotId = (String, String, String, String, String);

fn id_of(t: &Trade) -> LotId {
    (
        t.phase.clone(),
        t.job.clone(),
        t.coin.clone(),
        t.pos.clone(),
        t.lot.clone(),
    )
}

/// The lots one book of one cell takes under the resting deposit, with (not sent, taken back) over all grids.
fn resting(
    lots: &[&Lot],
    orders: &[&Order],
    delay: i64,
    keep: &dyn Fn(Option<&Lot>, &Order) -> bool,
) -> (HashSet<LotId>, usize, usize) {
    let mut of: HashMap<&Key, Vec<usize>> = HashMap::new();
    for (i, l) in lots.iter().enumerate() {
        of.entry(&l.order.key).or_default().push(i);
    }
    let mut grids: BTreeMap<&str, Vec<Sent>> = BTreeMap::new();
    for o in orders.iter().filter(|o| o.sent) {
        let mine: Vec<(usize, i64, f64)> = of
            .get(&o.key)
            .map(|v| {
                v.iter()
                    .filter_map(|&i| lots.get(i).map(|l| (i, l.trade.t_out, l.trade.size)))
                    .collect()
            })
            .unwrap_or_default();
        // a filled order is chosen as its lot is
        let first = mine.first().and_then(|m| lots.get(m.0)).copied();
        if !keep(first, o) {
            continue;
        }
        let usd = if mine.is_empty() {
            planned_usd(o.blow_pct)
        } else {
            mine.iter().map(|m| m.2).sum()
        };
        grids.entry(o.key.1.as_str()).or_default().push(Sent {
            at: o.t_order,
            gone: o.key.5,
            usd,
            lots: mine,
        });
    }
    let (mut taken, mut not_sent, mut taken_back) = (HashSet::new(), 0, 0);
    for sent in grids.values() {
        let r = rest(sent, delay);
        not_sent += r.not_sent;
        taken_back += r.taken_back;
        taken.extend(
            r.taken
                .iter()
                .filter_map(|&i| lots.get(i).map(|l| id_of(&l.trade))),
        );
    }
    (taken, not_sent, taken_back)
}

/// The trades of a book at the five prices; `worst` = lot by lot the lowest of the three real ones.
fn at_prices(lots: &[&Lot], gaps: &Charges) -> Vec<(&'static str, Vec<Trade>)> {
    let mut out: Vec<(&'static str, Vec<Trade>)> = AT
        .iter()
        .map(|&(price, name)| (name, priced(lots, price, gaps)))
        .collect();
    let mut worst: Vec<Trade> = out
        .iter()
        .find(|x| x.0 == "last")
        .map_or_else(Vec::new, |x| x.1.clone());
    for (name, trades) in &out {
        if *name == "own" || *name == "after" {
            for (w, t) in worst.iter_mut().zip(trades) {
                w.net = w.net.min(t.net);
            }
        }
    }
    out.push(("worst", worst));
    out
}

/// The week (Monday first, GMT+4) of a time.
fn week_of(t: i64) -> i64 {
    ((t + GMT4).div_euclid(DAY_MS) + 3).div_euclid(7)
}

/// The full set of one book and side; the sums are of the four grids / 4, the rest is a grid's mean unless said.
fn metrics(ctx: &Ctx, line: &mut Line, t: &[&Trade]) {
    let blocks = blocks_of(ctx, t);
    let usd: f64 = blocks.iter().sum();
    let (lo, hi, _) = ctx.band(&blocks);
    let mut grids: BTreeMap<&str, Vec<&Trade>> = BTreeMap::new();
    for &x in t {
        grids.entry(x.phase.as_str()).or_default().push(x);
    }
    let months: Vec<u32> = MONTHS.iter().map(|m| m.1).collect();
    let (mut ends, mut falls, mut dd, mut sharpes) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut row, mut below) = (0, 0);
    for of in grids.values() {
        let taken: Vec<(i64, i64, f64)> = of.iter().map(|x| (x.t_in, x.t_out, usd_of(x))).collect();
        let r = reinvest(&taken, &months);
        ends.push(r.end - DEPOSIT);
        falls.push(r.drawdown_pct);
        let mut exits: Vec<(i64, f64)> = of.iter().map(|x| (x.t_out, usd_of(x))).collect();
        dd.push(drawdown_of(&mut exits).0);
        sharpes.push(sharpe(of));
        let mut run = 0;
        let mut weeks: BTreeMap<i64, f64> = BTreeMap::new();
        for &(t_out, u) in &exits {
            run = if u > 0.0 { 0 } else { run + 1 };
            row = row.max(run);
            *weeks.entry(week_of(t_out)).or_default() += u;
        }
        below += weeks.values().filter(|&&v| v < 0.0).count();
    }
    let all: Vec<f64> = t.iter().map(|x| usd_of(x)).collect();
    let wins: Vec<f64> = all.iter().copied().filter(|&u| u > 0.0).collect();
    let losses: Vec<f64> = all.iter().copied().filter(|&u| u <= 0.0).collect();
    let (gained, lost) = (wins.iter().sum::<f64>(), losses.iter().sum::<f64>());
    for (column, v) in [
        ("usd", usd),
        ("lo", lo),
        ("hi", hi),
        ("pct_of_500", usd / DEPOSIT * 100.0),
        ("reinvest_usd", mean(&ends)),
        ("reinvest_dd_pct", mean(&falls)),
        ("trades", ctx.per_grid(t.len())),
        ("usd_trade", usd / ctx.per_grid(t.len())),
        ("won", float(wins.len()) / float(all.len())),
        ("mean_win_usd", mean(&wins)),
        ("mean_loss_usd", mean(&losses)),
        ("win_loss", mean(&wins) / -mean(&losses)),
        ("profit_factor", gained / -lost),
        ("losses_over_wins", -lost / gained),
        ("usd_at_dd50", usd * 50.0 / mean(&dd)),
        ("dd", mean(&dd)),
        ("dd_pct", mean(&dd) / DEPOSIT * 100.0),
        ("sharpe", mean(&sharpes)),
        ("worst_usd", all.iter().copied().fold(f64::NAN, f64::min)),
        ("loss_row", float(row)),
        (
            "mfe_pct_median",
            median(t.iter().map(|x| x.mfe * 100.0).collect()),
        ),
        (
            "mae_pct_median",
            median(t.iter().map(|x| x.mae * 100.0).collect()),
        ),
    ] {
        num(line, column, v);
    }
    for (name, month) in MONTHS {
        let m = of_month(t, month);
        num(
            line,
            name,
            m.iter().map(|x| usd_of(x)).sum::<f64>() / ctx.grids,
        );
    }
    num(line, "weeks_below_zero", ctx.per_grid(below));
}

/// `all-deposit.tsv`: every book of the step under both deposits, at the send delays of the all-contracts cell, and the list.
/// Returns the table and, for the all-contracts book at our side's price, every lot with what each deposit did with it.
fn deposit_table(r: &Read<'_>, v: &Views<'_>) -> Result<(Vec<Line>, Vec<Line>)> {
    let mine = v
        .cells
        .iter()
        .find(|c| c.id == r.a.cell)
        .context("the all-contracts cell is not named")?;
    let delay = delay_of(&mine.label).context("no delay in the label")?;
    let shown: Vec<&Cell> = v
        .cells
        .iter()
        .filter(|c| {
            c.id == r.a.list
                || [2, 4, 8].iter().any(|d| {
                    c.label
                        == mine
                            .label
                            .replace(&format!("-{delay}ms"), &format!("-{d}ms"))
                })
        })
        .collect();
    // (grid, coin, blow time) the list's cell has an order for
    let listed: HashSet<(&str, &str, i64)> = v
        .orders
        .iter()
        .filter(|o| o.key.0 == r.a.list)
        .map(|o| (o.key.1.as_str(), o.key.3.as_str(), o.t_blow))
        .collect();
    let (mut lines, mut dump) = (Vec::new(), Vec::new());
    for cell in shown {
        let ms = delay_of(&cell.label).context("no delay in the label")?;
        let lots: Vec<&Lot> = v.lots.iter().filter(|l| l.cell == cell.id).collect();
        let orders: Vec<&Order> = v.orders.iter().filter(|o| o.key.0 == cell.id).collect();
        for (book, from, to) in BOOKS {
            if cell.id == r.a.list && !(book == "all" || book == "under001") {
                continue;
            }
            let keep = |lot: Option<&Lot>, o: &Order| {
                if book == "all" {
                    return true;
                }
                // a lot is told as the rows of `all_coins.rs` tell it, a fill never made by the list's orders
                if book == OUTSIDE {
                    return !lot
                        .and_then(|l| r.attrs.get(&key_of(l.cell, &l.trade)))
                        .map_or_else(
                            || listed.contains(&(o.key.1.as_str(), o.key.3.as_str(), o.t_blow)),
                            |a| a.ours,
                        );
                }
                let price = lot.map_or(o.price, |l| l.trade.p_in);
                share_of(&v.ticks, &o.key.3, o.t_blow, price).is_some_and(|s| s >= from && s < to)
            };
            let of: Vec<&Lot> = lots
                .iter()
                .copied()
                .filter(|&l| keep(Some(l), &l.order))
                .collect();
            let (taken_ids, not_sent, taken_back) = resting(&of, &orders, ms, &keep);
            for (price, first) in at_prices(&of, r.gaps) {
                let mut second = first.clone();
                for t in &mut second {
                    t.taken = taken_ids.contains(&id_of(t));
                }
                if cell.id == r.a.cell && book == "all" && price == "own" {
                    dump.extend(lot_lines(&of, &first, &second));
                }
                for (deposit, trades) in [("first_come", &first), ("resting", &second)] {
                    for (side, sd) in SIDES {
                        let mut line = Line::new();
                        put(&mut line, "cell", cell.id);
                        put(&mut line, "label", &cell.label);
                        put(&mut line, "book", book);
                        put(&mut line, "deposit", deposit);
                        put(&mut line, "price", price);
                        put(&mut line, "side", side);
                        metrics(r.ctx, &mut line, &taken(trades, sd));
                        let resting = deposit == "resting";
                        for (column, n) in [("not_sent", not_sent), ("taken_back", taken_back)] {
                            num(
                                &mut line,
                                column,
                                if resting { r.ctx.per_grid(n) } else { f64::NAN },
                            );
                        }
                        lines.push(line);
                    }
                }
            }
        }
    }
    Ok((lines, dump))
}

/// Which lots each deposit takes, their size, $ and whether the exit had a book.
fn lot_lines(lots: &[&Lot], first: &[Trade], second: &[Trade]) -> Vec<Line> {
    let walked: HashSet<LotId> = lots
        .iter()
        .filter(|l| l.walk.is_some())
        .map(|l| id_of(&l.trade))
        .collect();
    first
        .iter()
        .zip(second)
        .map(|(a, b)| {
            let mut line = Line::new();
            put(&mut line, "phase", &a.phase);
            put(&mut line, "job", &a.job);
            put(&mut line, "coin", &a.coin);
            put(&mut line, "pos", &a.pos);
            put(&mut line, "lot", &a.lot);
            put(&mut line, "sd", a.sd);
            put(&mut line, "t_in_ms", a.t_in);
            num(&mut line, "size", a.size);
            num(&mut line, "usd", usd_of(a));
            put(&mut line, "walked", u8::from(walked.contains(&id_of(a))));
            put(&mut line, "first_come", u8::from(a.taken));
            put(&mut line, "resting", u8::from(b.taken));
            line
        })
        .collect()
}

/// `all-step.tsv`: the step under and from 0.01 % inside each half of the day volume, the blow size and the NATR rank, over the lots
/// the all-contracts book takes (first come); a half is cut at the median of those lots.
fn step_table(r: &Read<'_>, v: &Views<'_>) -> Vec<Line> {
    type Of<'a> = &'a dyn Fn(&Trade) -> Option<f64>;
    let cell = r.a.cell;
    let lots: HashMap<LotId, (i64, f64)> = r
        .all
        .iter()
        .map(|l| (id_of(&l.trade), (l.order.t_blow, l.order.blow_pct)))
        .collect();
    let volume = |t: &Trade| r.attr(cell, t).vol;
    let blow = |t: &Trade| lots.get(&id_of(t)).map(|x| x.1);
    let rank = |t: &Trade| {
        let rank = r.attr(cell, t).rank;
        (rank > 0).then(|| f64::from(rank))
    };
    let axes: [(&str, Of<'_>); 3] = [
        ("volume_usd", &volume),
        ("blow_pct", &blow),
        ("natr_rank", &rank),
    ];
    let mut lines = Vec::new();
    for (price, trades) in at_prices(&r.all, r.gaps) {
        let t = taken(&trades, 0);
        for (axis, value) in axes {
            let border = median(t.iter().filter_map(|x| value(x)).collect());
            for half in ["under", "from", "none"] {
                for step in ["under001", "001_up", "unknown"] {
                    let of: Vec<f64> = t
                        .iter()
                        .filter(|x| {
                            let h = match value(x) {
                                None => "none",
                                Some(n) if n < border => "under",
                                Some(_) => "from",
                            };
                            let s = lots
                                .get(&id_of(x))
                                .and_then(|l| share_of(&v.ticks, &x.coin, l.0, x.p_in));
                            let s = match s {
                                None => "unknown",
                                Some(s) if s < CHOSEN => "under001",
                                Some(_) => "001_up",
                            };
                            h == half && s == step
                        })
                        .map(|x| usd_of(x))
                        .collect();
                    if of.is_empty() {
                        continue;
                    }
                    let mut line = Line::new();
                    put(&mut line, "price", price);
                    put(&mut line, "axis", axis);
                    num(&mut line, "border", border);
                    put(&mut line, "half", half);
                    put(&mut line, "step", step);
                    num(&mut line, "lots", r.ctx.per_grid(of.len()));
                    num(&mut line, "usd", of.iter().sum::<f64>() / r.ctx.grids);
                    num(&mut line, "usd_trade", mean(&of));
                    lines.push(line);
                }
            }
        }
    }
    lines
}

/// What the two tables read beside `Read`.
struct Views<'a> {
    lots: &'a [Lot],
    orders: &'a [Order],
    cells: &'a [Cell],
    ticks: Ticks,
}

pub(super) fn write(
    out: &Path,
    ticks: &[PathBuf],
    r: &Read<'_>,
    lots: &[Lot],
    orders: &[Order],
    cells: &[Cell],
) -> Result<()> {
    let v = Views {
        lots,
        orders,
        cells,
        ticks: read_ticks(ticks)?,
    };
    let (deposit, lots_of_it) = deposit_table(r, &v)?;
    for (name, lines) in [
        ("all-deposit.tsv", deposit),
        ("all-deposit-lots.tsv", lots_of_it),
        ("all-step.tsv", step_table(r, &v)),
    ] {
        let p = out.join(name);
        std::fs::write(&p, table(&lines)).with_context(|| format!("write {}", p.display()))?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "all_deposit_tests.rs"]
mod tests;
