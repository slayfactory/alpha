//! A row = the parts of one or more cells, each a share of its size, dealt on one 500 $ deposit a grid; its numbers and its
//! difference to live by coin-days.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

use alpha::wickentry::book::read::drawdown_of;
use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::CoinTape;
use anyhow::{anyhow, Result};
use chrono::Datelike;

use super::load::{Book, Part, DAY_MS, LIVE};
use super::Args;
use crate::riskset::lots::Lot;
use crate::riskset::money::{granted, trade, Trade, GRIDS};

const DEPOSIT: f64 = 500.0;
const R_USD: f64 = 5.0;
const GMT4: i64 = 4 * 3_600_000;
/// The evening of the seen days' largest fall, 23.10 19:55 - 24.10 01:30 UTC.
const EVENING: (i64, i64) = (1_792_785_300_000, 1_792_805_400_000);
/// The flight, ms: a take sent at the news of the fill stands from fill + 2 flights.
const FLIGHT: i64 = 4;

/// One part of a row.
#[derive(Clone, Copy)]
pub struct Leg {
    pub cell: u32,
    /// the share of the cell's size
    pub w: f64,
    /// only the blows live never fills
    pub new_only: bool,
    /// half of the lot sold at this share of the price our way
    pub take: Option<f64>,
}

#[derive(Clone)]
pub struct Row {
    pub name: String,
    pub long: Vec<Leg>,
    pub short: Vec<Leg>,
}

fn row(name: String, legs: Vec<Leg>) -> Row {
    Row {
        name,
        long: legs.clone(),
        short: legs,
    }
}

fn leg(cell: u32, w: f64) -> Leg {
    Leg {
        cell,
        w,
        new_only: false,
        take: None,
    }
}

/// The grids of the page: (name, offsets, bounces).
const GRID_ROWS: [(&str, &[f64], &[f64]); 7] = [
    ("G1", &[-0.3, -0.5, -0.7], &[1.0, 1.5, 2.0, 3.0]),
    ("G2", &[0.0, -0.3, -0.5, -0.7], &[1.0, 1.5, 2.0, 3.0]),
    ("G3", &[-0.3, 0.0, 0.3], &[1.0, 1.5, 2.0, 3.0]),
    ("G4", &[0.0, 0.15, 0.3, 0.5], &[2.0]),
    ("G5", &[0.0, -0.3], &[2.0]),
    ("G6", &[0.0, -0.15], &[2.0]),
    ("G7", &[-0.15], &[2.0]),
];
/// The offsets an order beside live's stands at, and its size as a share of live's. 0 = a second lot at the extreme itself: the
/// control, what the same added size does with no new price.
const BESIDE: [f64; 10] = [0.0, -0.05, -0.1, -0.15, -0.2, -0.3, -0.5, -0.7, -1.0, -1.5];
const SIZES: [f64; 2] = [0.5, 1.0];
const TAKES: [f64; 4] = [0.005, 0.01, 0.015, 0.025];

fn cell_at(b: &Book, bounce: f64, off: f64) -> Option<u32> {
    b.cells
        .iter()
        .find(|c| (c.bounce - bounce).abs() < 1e-9 && (c.off - off).abs() < 1e-9)
        .map(|c| c.id)
}

fn pct(x: f64) -> String {
    format!("{x}")
}

/// The name of a single cell's row.
pub fn single(bounce: f64, off: f64) -> String {
    format!("b{}o{}", pct(bounce), pct(off))
}

/// Every row of the page whose cells are read.
pub fn rows_of(b: &Book, mix: &[String]) -> Result<Vec<Row>> {
    let mut out = vec![row("live".to_string(), vec![leg(LIVE, 1.0)])];
    for c in &b.cells {
        if c.id != LIVE {
            out.push(row(single(c.bounce, c.off), vec![leg(c.id, 1.0)]));
        }
    }
    let grid = |offs: &[f64], bounce: f64, take: Option<f64>| -> Option<Vec<Leg>> {
        let share = 1.0 / f64::from(u32::try_from(offs.len()).ok()?);
        offs.iter()
            .map(|&o| {
                cell_at(b, bounce, o).map(|c| Leg {
                    take: take.filter(|_| o < 0.0),
                    ..leg(c, share)
                })
            })
            .collect()
    };
    for (name, offs, bounces) in GRID_ROWS {
        for &bounce in bounces {
            if let Some(legs) = grid(offs, bounce, None) {
                out.push(row(format!("{name}@{}", pct(bounce)), legs));
            }
            if (bounce - 2.0).abs() > 1e-9 || !offs.iter().any(|&o| o < 0.0) {
                continue;
            }
            for x in TAKES {
                if let Some(legs) = grid(offs, bounce, Some(x)) {
                    out.push(row(format!("{name}@2+take{}", pct(x * 100.0)), legs));
                }
            }
        }
    }
    for off in BESIDE {
        let Some(cell) = cell_at(b, 2.0, off) else {
            continue;
        };
        for w in SIZES {
            for (new_only, tail) in [(false, "beside"), (true, "newonly")] {
                // at the extreme there is no blow live never fills
                if new_only && off.abs() < 1e-9 {
                    continue;
                }
                let part = Leg {
                    new_only,
                    ..leg(cell, w)
                };
                let name = format!("live+{}:{}$:{tail}", pct(off), pct(w * R_USD));
                out.push(row(name.clone(), vec![leg(LIVE, 1.0), part]));
                if new_only && (w - 1.0).abs() < 1e-9 {
                    for x in TAKES {
                        let taken = Leg {
                            take: Some(x),
                            ..part
                        };
                        out.push(row(
                            format!("{name}+take{}", pct(x * 100.0)),
                            vec![leg(LIVE, 1.0), taken],
                        ));
                    }
                }
            }
        }
    }
    for m in mix {
        let (long, short) = m
            .split_once(',')
            .and_then(|(l, s)| Some((l.strip_prefix("long=")?, s.strip_prefix("short=")?)))
            .ok_or_else(|| anyhow!("--mix takes long=ROW,short=ROW, not {m}"))?;
        let find = |name: &str| {
            out.iter()
                .find(|r| r.name == name)
                .ok_or_else(|| anyhow!("no row {name}"))
        };
        let mixed = Row {
            name: format!("mix[{long}|{short}]"),
            long: find(long)?.long.clone(),
            short: find(short)?.short.clone(),
        };
        out.push(mixed);
    }
    Ok(out)
}

/// A blow of a grid: what a position is.
type Key = (u32, String, i8, i64);

fn key(p: &Part) -> Key {
    (p.grid, p.coin.clone(), p.sd, p.t_blow)
}

/// (cell, take in 1/1000 of the price) -> the prints that may fill the take of each lot, by (grid, coin, side, fill).
type Quals = HashMap<(u32, u32), HashMap<Key, (f64, Vec<(i64, f64)>)>>;

fn per_mille(x: f64) -> u32 {
    format!("{:.0}", x * 1000.0).parse().unwrap_or(0)
}

/// The take's limit, a whole step of the price our way.
pub fn limit(p_in: f64, sd: i8, step: f64, take: f64) -> f64 {
    let steps = p_in * (1.0 + f64::from(sd) * take) / step;
    let whole = if sd > 0 {
        (steps - 1e-6).ceil()
    } else {
        (steps + 1e-6).floor()
    };
    whole * step
}

/// The prints that may fill our limit: from two flights after the fill to the exit's fill, a taker of the other side, a whole
/// price step past it. (ms, price, $, the buyer was the maker.)
pub fn quals(p: &Part, lim: f64, prints: &[(i64, f64, f64, bool)]) -> Vec<(i64, f64)> {
    prints
        .iter()
        .filter(|&&(t, price, _, bm)| {
            t >= p.t_in + 2 * FLIGHT
                && t < p.t_out
                && bm == (p.sd < 0)
                && f64::from(p.sd) * (price - lim) >= p.step * (1.0 - 1e-6)
        })
        .map(|&(t, price, usd, _)| (t, usd / price))
        .collect()
}

/// Reads the tape once for every (cell, take) the rows ask for.
fn takes(b: &Book, rows: &[Row], a: &Args) -> Result<Quals> {
    let mut want: BTreeSet<(u32, u32)> = BTreeSet::new();
    for r in rows {
        for l in r.long.iter().chain(&r.short) {
            if let Some(x) = l.take {
                want.insert((l.cell, per_mille(x)));
            }
        }
    }
    // coin -> the lots that want a take, in time
    let mut by: BTreeMap<&str, Vec<(u32, &Part)>> = BTreeMap::new();
    let cells: BTreeSet<u32> = want.iter().map(|w| w.0).collect();
    for cell in &cells {
        for p in b.lots.get(cell).into_iter().flatten() {
            by.entry(p.coin.as_str()).or_default().push((*cell, p));
        }
    }
    for v in by.values_mut() {
        v.sort_by_key(|(_, p)| p.t_in);
    }
    let coins: Vec<_> = by.into_iter().collect();
    let threads = a.threads.max(1);
    let last = b.first + i64::try_from(b.days).unwrap_or(0);
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let (coins, want) = (&coins, &want);
                scope.spawn(move || {
                    let mut got = Vec::new();
                    for (coin, list) in coins.iter().skip(w).step_by(threads) {
                        let mut tape = CoinTape::with_last_day(&a.tape, coin, last);
                        for &(cell, p) in list {
                            let (s, usd, bm) =
                                tape.slice_usd_bm(p.t_in, p.t_out + 1, p.t_in - 1_000);
                            let prints: Vec<(i64, f64, f64, bool)> =
                                s.t.iter()
                                    .zip(&s.pe8)
                                    .zip(usd.iter().zip(&bm))
                                    .map(|((&t, &pe8), (&usd, &bm))| {
                                        (t, f64_from_i64(pe8) / 1e8, usd, bm)
                                    })
                                    .collect();
                            for &(c, x) in want.iter().filter(|w| w.0 == cell) {
                                let lim = limit(p.p_in, p.sd, p.step, f64::from(x) / 1000.0);
                                got.push(((c, x), key(p), p.t_in, lim, quals(p, lim, &prints)));
                            }
                        }
                    }
                    got
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow!("a tape reader failed")))
            .collect::<Result<Vec<_>>>()
    })?;
    let mut out = Quals::new();
    for (of, (grid, coin, sd, _), t_in, lim, q) in parts.into_iter().flatten() {
        out.entry(of)
            .or_default()
            .insert((grid, coin, sd, t_in), (lim, q));
    }
    Ok(out)
}

/// The lots a row puts on the market: each part's size a share of its cell's; `t_arrive` carries the blow.
fn lots(
    b: &Book,
    r: &Row,
    q: &Quals,
    side: i8,
    fine: bool,
    live: &BTreeSet<Key>,
) -> Vec<(Lot, bool)> {
    let mut out = Vec::new();
    for (sd, legs) in [(1i8, &r.long), (-1, &r.short)] {
        if side != 0 && side != sd {
            continue;
        }
        for l in legs {
            for p in b.lots.get(&l.cell).into_iter().flatten() {
                if p.sd != sd || (fine && !p.fine) || (l.new_only && live.contains(&key(p))) {
                    continue;
                }
                let taken = l.take.and_then(|x| {
                    q.get(&(l.cell, per_mille(x)))?
                        .get(&(p.grid, p.coin.clone(), p.sd, p.t_in))
                });
                let (lim, quals) = taken.cloned().unwrap_or((f64::NAN, Vec::new()));
                out.push((
                    Lot {
                        grid: p.grid,
                        coin: p.coin.clone(),
                        sd: p.sd,
                        t_in: p.t_in,
                        t_out: p.t_out,
                        t_arrive: p.t_blow,
                        flight: FLIGHT,
                        p_in: p.p_in,
                        p_out: f64::NAN,
                        how: String::new(),
                        stop_px: p.p_in,
                        size: p.size * l.w,
                        net: p.net,
                        extreme: p.p_in,
                        step: p.step,
                        fine: p.fine,
                        behind: None,
                        book: false,
                        quals,
                        lim,
                        path: Vec::new(),
                        mfe_r: 0.0,
                        mae_r: 0.0,
                    },
                    taken.is_some(),
                ));
            }
        }
    }
    out
}

/// One position of a dealt row.
pub struct Position {
    key: Key,
    usd: f64,
    t_in: i64,
    /// filled within 1 ms of its order's arrival
    first_ms: bool,
}

/// The deposit dealt over a row's lots: the positions, and the pieces of money by grid.
struct Dealt {
    positions: Vec<Position>,
    pieces: Vec<(u32, i64, f64)>,
}

fn deal(all: &[(Lot, bool)], arrived: &HashMap<(u32, String, i8, i64), i64>) -> Dealt {
    let trades: Vec<Trade<'_>> = granted(
        all.iter()
            .filter_map(|(l, take)| trade(l, false, *take, 0))
            .collect(),
    );
    let mut by: BTreeMap<Key, Position> = BTreeMap::new();
    let mut pieces = Vec::new();
    for t in &trades {
        let k = (t.l.grid, t.l.coin.clone(), t.l.sd, t.l.t_arrive);
        let first_ms = arrived
            .get(&(t.l.grid, t.l.coin.clone(), t.l.sd, t.l.t_in))
            .is_some_and(|&a| t.l.t_in - a <= 1);
        let p = by.entry(k.clone()).or_insert(Position {
            key: k,
            usd: 0.0,
            t_in: t.l.t_in,
            first_ms,
        });
        p.usd += t.pnl;
        p.t_in = p.t_in.min(t.l.t_in);
        pieces.extend(t.pieces.iter().map(|x| (t.l.grid, x.t, x.pnl)));
    }
    Dealt {
        positions: by.into_values().collect(),
        pieces,
    }
}

fn count(x: usize) -> f64 {
    f64::from(u32::try_from(x).unwrap_or(u32::MAX))
}

fn month(t: i64) -> u32 {
    chrono::DateTime::from_timestamp_millis(t + GMT4).map_or(0, |d| {
        u32::try_from(d.year()).unwrap_or(0) * 100 + d.month()
    })
}

fn day(t: i64) -> i64 {
    (t + GMT4).div_euclid(DAY_MS)
}

#[derive(Default)]
pub struct Stats {
    pub usd: f64,
    pub fall: f64,
    pub minus: f64,
    pub trades: f64,
    won: f64,
    win_loss: f64,
    sharpe: f64,
    worst: f64,
    months: BTreeMap<u32, f64>,
    no_best3: f64,
    first_ms: f64,
}

fn stats(b: &Book, d: &Dealt) -> Stats {
    let mut s = Stats::default();
    let end = (b.first + i64::try_from(b.days).unwrap_or(0)) * DAY_MS - GMT4 - 1;
    let mut daily = vec![0.0; b.days];
    for &grid in &GRIDS {
        let mut exits: Vec<(i64, f64)> = d
            .pieces
            .iter()
            .filter(|p| p.0 == grid)
            .map(|p| (p.1, p.2))
            .collect();
        for &(t, pnl) in &exits {
            *s.months.entry(month(t.min(end))).or_default() += pnl / 4.0;
            let at = usize::try_from(day(t.min(end)) - b.first).unwrap_or(0);
            if let Some(x) = daily.get_mut(at.min(b.days.saturating_sub(1))) {
                *x += pnl / 4.0;
            }
        }
        s.fall += drawdown_of(&mut exits).0 / 4.0;
    }
    let (mut wins, mut losses, mut win_sum, mut loss_sum) = (0, 0, 0.0, 0.0);
    let mut by_coin: BTreeMap<&str, f64> = BTreeMap::new();
    for p in &d.positions {
        s.usd += p.usd / 4.0;
        s.worst = s.worst.min(p.usd);
        *by_coin.entry(p.key.1.as_str()).or_default() += p.usd / 4.0;
        if p.first_ms {
            s.first_ms += p.usd / 4.0;
        }
        if p.usd > 0.0 {
            wins += 1;
            win_sum += p.usd;
        } else {
            losses += 1;
            loss_sum += p.usd;
            s.minus += p.usd / 4.0;
        }
    }
    s.trades = count(d.positions.len()) / 4.0;
    s.won = 100.0 * count(wins) / count(d.positions.len().max(1));
    s.win_loss = (win_sum / count(wins.max(1))) / (-loss_sum / count(losses.max(1)));
    let mean = daily.iter().sum::<f64>() / count(daily.len().max(1));
    let var = daily.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / count(daily.len().max(1));
    s.sharpe = mean / var.sqrt() * 365.0_f64.sqrt();
    let mut coins: Vec<f64> = by_coin.into_values().collect();
    coins.sort_by(|a, b| b.total_cmp(a));
    s.no_best3 = s.usd - coins.iter().take(3).sum::<f64>();
    s
}

/// $ of the row less live's by (coin, day of the fill), and its 2.5 .. 97.5 % band when coin-days are drawn again.
pub fn band(diffs: &[f64], draws: usize) -> (f64, f64) {
    if diffs.is_empty() {
        return (f64::NAN, f64::NAN);
    }
    let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
    let n = u64::try_from(diffs.len()).unwrap_or(1);
    let mut sums: Vec<f64> = (0..draws)
        .map(|_| {
            (0..diffs.len())
                .filter_map(|_| {
                    x ^= x << 13;
                    x ^= x >> 7;
                    x ^= x << 17;
                    diffs.get(usize::try_from(x % n).unwrap_or(0))
                })
                .sum()
        })
        .collect();
    sums.sort_by(f64::total_cmp);
    let q = |pm: usize| {
        sums.get(sums.len().saturating_sub(1) * pm / 1000)
            .copied()
            .unwrap_or(f64::NAN)
    };
    (q(25), q(975))
}

fn coin_days(row: &Dealt, live: &Dealt) -> Vec<f64> {
    let mut by: BTreeMap<(&str, i64), f64> = BTreeMap::new();
    for (d, sign) in [(row, 1.0), (live, -1.0)] {
        for p in &d.positions {
            *by.entry((p.key.1.as_str(), day(p.t_in))).or_default() += sign * p.usd / 4.0;
        }
    }
    by.into_values().collect()
}

fn keys(d: &Dealt) -> BTreeMap<&Key, f64> {
    d.positions.iter().map(|p| (&p.key, p.usd)).collect()
}

/// The live row on the fine step, both sides in one deposit: the gate.
pub fn live_fine(b: &Book) -> Stats {
    let r = row("live".to_string(), vec![leg(LIVE, 1.0)]);
    let all = lots(b, &r, &Quals::new(), 0, true, &BTreeSet::new());
    stats(b, &deal(&all, &HashMap::new()))
}

/// (grid, coin, side, fill) -> the order's arrival, of every lot.
fn arrivals(b: &Book) -> HashMap<(u32, String, i8, i64), i64> {
    b.lots
        .values()
        .flatten()
        .map(|p| ((p.grid, p.coin.clone(), p.sd, p.t_in), p.t_order))
        .collect()
}

const HEAD: &str = "set\tside\trow\tusd\tpct\tfall\tminus\ttrades\twon\twin_loss\tr\tsharpe\tworst\tdiff\tdiff_lo\tdiff_hi\tnew_n\tnew_usd\tshared_n\tshared_usd\tshared_live_usd\tlost_n\tlost_usd\tusd_no_best3\tusd_no_evening\tdiff_no_evening\tfirst_ms_usd\tctl_diff\tctl_lo\tctl_hi\tmonths\n";

/// The same added size at the extreme itself: the control of a row that is live plus one more order beside it.
fn control(r: &Row) -> Option<Row> {
    let [first, part] = r.long.as_slice() else {
        return None;
    };
    let plain = !part.new_only && part.take.is_none() && part.cell != LIVE;
    (first.cell == LIVE && plain && r.short.len() == 2).then(|| {
        row(
            "control".to_string(),
            vec![leg(LIVE, 1.0), leg(LIVE, part.w)],
        )
    })
}

struct Out {
    line: String,
    surface: Option<String>,
}

fn one(
    b: &Book,
    r: &Row,
    q: &Quals,
    side: i8,
    fine: bool,
    arrived: &HashMap<(u32, String, i8, i64), i64>,
    draws: usize,
) -> Out {
    let live_row = row("live".to_string(), vec![leg(LIVE, 1.0)]);
    let live_keys: BTreeSet<Key> = b.lots.get(&LIVE).into_iter().flatten().map(key).collect();
    let mine = lots(b, r, q, side, fine, &live_keys);
    let base = lots(b, &live_row, q, side, fine, &live_keys);
    let (d, l) = (deal(&mine, arrived), deal(&base, arrived));
    let s = stats(b, &d);
    let diffs = coin_days(&d, &l);
    let diff: f64 = diffs.iter().sum();
    let (lo, hi) = band(&diffs, draws);
    let (mine_keys, live_dealt) = (keys(&d), keys(&l));
    let (mut new_n, mut new_usd, mut shared_n, mut shared, mut shared_live) = (0, 0.0, 0, 0.0, 0.0);
    for (k, usd) in &mine_keys {
        match live_dealt.get(k) {
            Some(was) => {
                shared_n += 1;
                shared += usd / 4.0;
                shared_live += was / 4.0;
            }
            None => {
                new_n += 1;
                new_usd += usd / 4.0;
            }
        }
    }
    let (mut lost_n, mut lost) = (0, 0.0);
    for (k, usd) in &live_dealt {
        if !mine_keys.contains_key(k) {
            lost_n += 1;
            lost += usd / 4.0;
        }
    }
    let without = |all: &[(Lot, bool)]| -> Vec<(Lot, bool)> {
        all.iter()
            .filter(|(l, _)| l.t_in < EVENING.0 || l.t_in >= EVENING.1)
            .cloned()
            .collect()
    };
    let (de, le) = (
        deal(&without(&mine), arrived),
        deal(&without(&base), arrived),
    );
    let no_eve = stats(b, &de).usd;
    let diff_eve = no_eve - stats(b, &le).usd;
    let (ctl, ctl_lo, ctl_hi) = control(r).map_or((f64::NAN, f64::NAN, f64::NAN), |c| {
        let diffs = coin_days(&d, &deal(&lots(b, &c, q, side, fine, &live_keys), arrived));
        let (lo, hi) = band(&diffs, draws);
        (diffs.iter().sum(), lo, hi)
    });
    let set = if fine { "fine" } else { "every" };
    let side_name = match side {
        1 => "long",
        -1 => "short",
        _ => "both",
    };
    let mut line = format!("{set}\t{side_name}\t{}", r.name);
    for x in [
        s.usd,
        100.0 * s.usd / DEPOSIT,
        s.fall,
        s.minus,
        s.trades,
        s.won,
        s.win_loss,
        s.usd / s.trades / R_USD,
        s.sharpe,
        s.worst,
        diff,
        lo,
        hi,
        count(new_n) / 4.0,
        new_usd,
        count(shared_n) / 4.0,
        shared,
        shared_live,
        count(lost_n) / 4.0,
        lost,
        s.no_best3,
        no_eve,
        diff_eve,
        s.first_ms,
        ctl,
        ctl_lo,
        ctl_hi,
    ] {
        let _ = write!(line, "\t{x:.3}");
    }
    let months: Vec<String> = s
        .months
        .iter()
        .map(|(m, v)| format!("{}-{:02}:{v:.1}", m / 100, m % 100))
        .collect();
    let _ = writeln!(line, "\t{}", months.join(","));
    let surface = match (r.long.as_slice(), r.short.as_slice()) {
        ([l], [_]) if l.take.is_none() && !l.new_only && !r.name.starts_with("mix") => b
            .cells
            .iter()
            .find(|c| c.id == l.cell)
            .map(|c| {
                format!(
                    "{set}\t{side_name}\t{}\t{}\t{:.3}\t{:.3}\t{diff:.3}\t{lo:.3}\t{hi:.3}\t{:.3}\t{:.3}\n",
                    c.bounce, c.off, s.usd, s.fall, s.trades, new_usd
                )
            }),
        _ => None,
    };
    Out { line, surface }
}

/// Every row on the fine step and on every contract, both sides in one deposit and each side on its own.
pub fn tables(b: &Book, a: &Args) -> Result<(String, String)> {
    let rows = rows_of(b, &a.mix)?;
    let q = takes(b, &rows, a)?;
    let arrived = arrivals(b);
    let mut jobs = Vec::new();
    for fine in [true, false] {
        for side in [0i8, 1, -1] {
            for r in &rows {
                jobs.push((r, side, fine));
            }
        }
    }
    let threads = a.threads.max(1);
    let done = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let (jobs, q, arrived) = (&jobs, &q, &arrived);
                scope.spawn(move || {
                    jobs.iter()
                        .enumerate()
                        .skip(w)
                        .step_by(threads)
                        .map(|(i, &(r, side, fine))| {
                            (i, one(b, r, q, side, fine, arrived, a.draws))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow!("a row failed")))
            .collect::<Result<Vec<_>>>()
    })?;
    let mut all: Vec<(usize, Out)> = done.into_iter().flatten().collect();
    all.sort_by_key(|x| x.0);
    let mut out = String::from(HEAD);
    let mut surface =
        String::from("set\tside\tbounce\toffset\tusd\tfall\tdiff\tlo\thi\ttrades\tnew_usd\n");
    for (_, o) in all {
        out.push_str(&o.line);
        if let Some(s) = o.surface {
            surface.push_str(&s);
        }
    }
    Ok((out, surface))
}
