//! The money of the eight rows: the levers on the lots, the 500 $ rule, the numbers of the page, the gates.
//!
//! A grid is one 500 $ deposit; $ of a row = the sum of the four grids / 4; the fall = the largest fall of the closed $ by the exits,
//! the mean of the grids.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

use alpha::wickentry::book::read::drawdown_of;
use alpha::wickentry::book::tsv;
use alpha::wickentry::book::{grant, load, Lot as Recheck};
use anyhow::{ensure, Context, Result};
use chrono::NaiveDate;

use super::lots::{self, Lot, DAY_MS, HOUR_MS};
use super::{books, walk, Args};
use crate::exit_ahead::orders::{DEPOSIT, MAKER};

pub(crate) const GRIDS: [u32; 4] = [0, 250, 500, 750];
/// The border of the size rule, $ (`behind.md`, rule E): short, long.
const BORDER: [f64; 2] = [50_067.0, 35_425.0];
const GMT4: i64 = 4 * HOUR_MS;
/// 1 October 2026, days since 1970
const OCT1: i64 = 20_727;
/// 22 and 24 October 2026
const EVENING: (i64, i64) = (20_748, 20_750);
pub(super) const DRAWS: usize = 4_000;
/// (name, life of 1 s, size by the book, take on half)
const ROWS: [(&str, bool, bool, bool); 8] = [
    ("base", false, false, false),
    ("L", true, false, false),
    ("S", false, true, false),
    ("T", false, false, true),
    ("LS", true, true, false),
    ("LT", true, false, true),
    ("ST", false, true, true),
    ("LST", true, true, true),
];

pub(super) fn n(x: usize) -> f64 {
    f64::from(u32::try_from(x).unwrap_or(u32::MAX))
}

pub(super) fn day_of(d: NaiveDate) -> i64 {
    d.signed_duration_since(NaiveDate::default()).num_days()
}

/// The day of a moment as the study counts days: from 20:00 UTC.
pub(super) fn study_day(t: i64) -> i64 {
    (t + GMT4).div_euclid(DAY_MS)
}

pub(crate) fn scale(l: &Lot) -> f64 {
    scale_by(l, 1.0)
}

/// [`scale`] with both borders `times` as far.
pub(crate) fn scale_by(l: &Lot, times: f64) -> f64 {
    let border = BORDER.get(usize::from(l.sd > 0)).copied().unwrap_or(1.0) * times;
    l.behind.map_or(1.0, |usd| (usd / border).min(1.0))
}

/// Money of a lot leaving the market: when, the $ of the lot's size it frees, the result.
#[derive(Clone, Copy)]
pub(crate) struct Piece {
    pub(crate) t: i64,
    pub(crate) freed: f64,
    pub(crate) pnl: f64,
    take: bool,
}

#[derive(Clone)]
pub(crate) struct Trade<'a> {
    pub(crate) l: &'a Lot,
    pub(crate) size: f64,
    pub(crate) pnl: f64,
    pub(crate) pieces: Vec<Piece>,
    /// coins the take sold
    taken: f64,
}

/// `lead` = how long before the exit's fill the take stops: 0 = walked with the rest (the page), 4 = `exit-ahead`'s reading.
pub(crate) fn trade(l: &Lot, ruled: bool, take: bool, lead: i64) -> Option<Trade<'_>> {
    let size = l.size * if ruled { scale(l) } else { 1.0 };
    if size <= 0.0 {
        return None;
    }
    let quals = l.quals.iter().copied().take_while(|&(t, _)| {
        if lead == 0 {
            t < l.t_out
        } else {
            t <= l.t_out - lead
        }
    });
    let share = if take { 0.5 } else { 0.0 };
    Some(taking(l, size, l.lim, share, quals))
}

/// A lot of `size` $ whose `share` waits at `lim`: `quals` = (ms, coins) that may fill it, in time; the rest leaves at the stored exit.
pub(crate) fn taking(
    l: &Lot,
    size: f64,
    lim: f64,
    share: f64,
    quals: impl Iterator<Item = (i64, f64)>,
) -> Trade<'_> {
    let mut pieces = Vec::new();
    let mut taken = 0.0;
    let mut left = size * share / l.p_in;
    for (t, coins) in quals {
        if left <= 0.0 {
            break;
        }
        let got = coins.min(left);
        left -= got;
        taken += got;
        pieces.push(Piece {
            t,
            freed: got * l.p_in,
            pnl: got * l.sign() * (lim - l.p_in) - got * (lim + l.p_in) * MAKER,
            take: true,
        });
    }
    let rest = (size - taken * l.p_in).max(0.0);
    pieces.push(Piece {
        t: l.t_out,
        freed: rest,
        pnl: rest * l.net,
        take: false,
    });
    Trade {
        l,
        size,
        pnl: pieces.iter().map(|p| p.pnl).sum(),
        pieces,
        taken,
    }
}

/// A part that waits at its own price: (price, share of the lot, the prints (ms, coins) that may fill it).
pub(crate) type Waiting<'q> = (f64, f64, &'q [(i64, f64)]);

/// A lot of `size` $ whose parts wait each at its own price, filled each by its own prints: `takes` holds them; what is left leaves at `t_out` for `net`, a share of its size.
pub(crate) fn parted<'a>(
    l: &'a Lot,
    size: f64,
    takes: &[Waiting],
    t_out: i64,
    net: f64,
) -> Trade<'a> {
    let mut pieces = Vec::new();
    let mut taken = 0.0;
    for &(lim, share, quals) in takes {
        let mut left = size * share / l.p_in;
        for &(t, coins) in quals {
            if left <= 0.0 {
                break;
            }
            let got = coins.min(left);
            left -= got;
            taken += got;
            pieces.push(Piece {
                t,
                freed: got * l.p_in,
                pnl: got * l.sign() * (lim - l.p_in) - got * (lim + l.p_in) * MAKER,
                take: true,
            });
        }
    }
    let rest = (size - taken * l.p_in).max(0.0);
    pieces.push(Piece {
        t: t_out,
        freed: rest,
        pnl: rest * net,
        take: false,
    });
    Trade {
        l,
        size,
        pnl: pieces.iter().map(|p| p.pnl).sum(),
        pieces,
        taken,
    }
}

/// A trade of the pieces (ms, $ freed, $ result) another reading made of a lot.
pub(super) fn made<'a>(l: &'a Lot, size: f64, pieces: &[(i64, f64, f64)]) -> Trade<'a> {
    let pieces: Vec<Piece> = pieces
        .iter()
        .map(|&(t, freed, pnl)| Piece {
            t,
            freed,
            pnl,
            take: false,
        })
        .collect();
    Trade {
        l,
        size,
        pnl: pieces.iter().map(|p| p.pnl).sum(),
        pieces,
        taken: 0.0,
    }
}

/// The 500 $ rule inside a grid, in the order of the fills: a lot is taken if it fits beside what still stands.
pub(crate) fn granted<'a>(all: Vec<Trade<'a>>) -> Vec<Trade<'a>> {
    granted_capped(all, &|_| false, usize::MAX)
}

/// `granted`, with no more than `cap` of the lots `counted` names open at once.
pub(crate) fn granted_capped<'a>(
    all: Vec<Trade<'a>>,
    counted: &dyn Fn(&Lot) -> bool,
    cap: usize,
) -> Vec<Trade<'a>> {
    within(all, counted, cap, DEPOSIT)
}

/// [`granted`] in a deposit of `deposit` $.
pub(crate) fn granted_in(all: Vec<Trade<'_>>, deposit: f64) -> Vec<Trade<'_>> {
    within(all, &|_| false, usize::MAX, deposit)
}

fn within<'a>(
    mut all: Vec<Trade<'a>>,
    counted: &dyn Fn(&Lot) -> bool,
    cap: usize,
    deposit: f64,
) -> Vec<Trade<'a>> {
    let mut open: Vec<i64> = Vec::new();
    all.sort_by(|a, b| (a.l.grid, a.l.t_in, &a.l.coin).cmp(&(b.l.grid, b.l.t_in, &b.l.coin)));
    let mut out = Vec::new();
    let mut held: Vec<(i64, f64)> = Vec::new();
    let mut grid = None;
    for t in all {
        if grid != Some(t.l.grid) {
            held.clear();
            open.clear();
            grid = Some(t.l.grid);
        }
        held.retain(|h| h.0 > t.l.t_in);
        open.retain(|&end| end > t.l.t_in);
        let one = counted(t.l);
        if one && open.len() >= cap {
            continue;
        }
        if held.iter().map(|h| h.1).sum::<f64>() + t.size <= deposit + 1e-9 {
            if one {
                open.push(t.pieces.iter().map(|p| p.t).max().unwrap_or(t.l.t_out));
            }
            held.extend(t.pieces.iter().map(|p| (p.t, p.freed)));
            out.push(t);
        }
    }
    out
}

pub(super) struct Book<'a> {
    /// `[every contract, the fine step]`
    pub(super) sets: [Vec<Trade<'a>>; 2],
}

pub(super) fn book<'a>(
    lots: &'a [Lot],
    ruled: bool,
    take: bool,
    lead: i64,
    without: bool,
) -> Book<'a> {
    let of = |fine: bool| {
        granted(
            lots.iter()
                .filter(|l| !fine || l.fine)
                .filter(|l| !without || !(EVENING.0..=EVENING.1).contains(&study_day(l.t_in)))
                .filter_map(|l| trade(l, ruled, take, lead))
                .collect(),
        )
    };
    Book {
        sets: [of(false), of(true)],
    }
}

pub(crate) struct Span {
    pub(crate) first: i64,
    pub(crate) days: usize,
}

impl Span {
    pub(crate) fn day(&self, t: i64) -> usize {
        usize::try_from(study_day(t) - self.first)
            .unwrap_or(0)
            .min(self.days - 1)
    }
}

#[derive(Default)]
pub(super) struct Sums {
    pub(super) usd: f64,
    fall: f64,
    pub(super) trades: f64,
    won: f64,
    pub(super) win_loss: f64,
    sharpe: f64,
    pub(super) minus: f64,
    pub(super) worst: f64,
    worst_day: f64,
    worst_week: f64,
    mpp: f64,
    mpu: f64,
    months: [f64; 3],
    taken: f64,
}

fn month(t: i64) -> usize {
    // 1 November and 1 December 2026, GMT+4 days
    let d = study_day(t);
    usize::from(d >= 20_758) + usize::from(d >= 20_788)
}

pub(super) fn sums(span: &Span, v: &[&Trade]) -> Sums {
    let mut s = Sums {
        worst: 0.0,
        ..Sums::default()
    };
    let mut daily = vec![0.0f64; span.days];
    let (mut wins, mut losses) = (Vec::new(), Vec::new());
    let mut sharpes = 0.0;
    for grid in GRIDS {
        let mine: Vec<&&Trade> = v.iter().filter(|t| t.l.grid == grid).collect();
        let mut exits: Vec<(i64, f64)> = mine
            .iter()
            .flat_map(|t| t.pieces.iter().map(|p| (p.t, p.pnl)))
            .collect();
        s.fall += drawdown_of(&mut exits).0 / 4.0;
        let mut own = vec![0.0f64; span.days];
        for &(t, pnl) in &exits {
            if let Some(x) = own.get_mut(span.day(t)) {
                *x += pnl;
            }
            if let Some(x) = s.months.get_mut(month(t)) {
                *x += pnl / 4.0;
            }
        }
        let mean = own.iter().sum::<f64>() / n(span.days);
        let var = own.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / n(span.days - 1);
        if var > 0.0 {
            sharpes += mean / var.sqrt() * 365f64.sqrt();
        }
        for (d, x) in daily.iter_mut().zip(&own) {
            *d += x / 4.0;
        }
    }
    s.sharpe = sharpes / 4.0;
    for t in v {
        s.usd += t.pnl / 4.0;
        s.worst = s.worst.min(t.pnl);
        s.mpp += t.l.mfe_r;
        s.mpu += t.l.mae_r;
        if t.taken > 0.0 {
            s.taken += 1.0 / 4.0;
        }
        if t.pnl > 0.0 {
            wins.push(t.pnl);
        } else {
            losses.push(t.pnl);
            s.minus += t.pnl / 4.0;
        }
    }
    s.trades = n(v.len()) / 4.0;
    s.won = 100.0 * n(wins.len()) / n(v.len().max(1));
    s.mpp /= n(v.len().max(1));
    s.mpu /= n(v.len().max(1));
    let mean = |x: &[f64]| x.iter().sum::<f64>() / n(x.len().max(1));
    s.win_loss = if losses.is_empty() {
        f64::NAN
    } else {
        mean(&wins) / -mean(&losses)
    };
    s.worst_day = daily.iter().copied().fold(0.0, f64::min);
    s.worst_week = daily
        .windows(7.min(span.days))
        .map(|w| w.iter().sum::<f64>())
        .fold(0.0, f64::min);
    s
}

/// The row less the base in 3-day blocks drawn again with replacement: (5 %, 50 %, 95 %).
pub(crate) fn band(span: &Span, row: &[&Trade], base: &[&Trade]) -> [f64; 3] {
    let mut blocks = vec![0.0f64; span.days.div_ceil(3)];
    let mut add = |v: &[&Trade], sign: f64| {
        for t in v {
            if let Some(x) = blocks.get_mut(span.day(t.l.t_in) / 3) {
                *x += sign * t.pnl / 4.0;
            }
        }
    };
    add(row, 1.0);
    add(base, -1.0);
    let mut state = 1u64.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let len = u64::try_from(blocks.len().max(1)).unwrap_or(1);
    let mut draws: Vec<f64> = (0..DRAWS)
        .map(|_| {
            (0..blocks.len())
                .map(|_| {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    let i = usize::try_from(state % len).unwrap_or(0);
                    blocks.get(i).copied().unwrap_or(0.0)
                })
                .sum()
        })
        .collect();
    draws.sort_by(f64::total_cmp);
    [5, 50, 95].map(|q| draws.get((DRAWS - 1) * q / 100).copied().unwrap_or(0.0))
}

/// The deepest the deposit stood under its highest closed balance with every open lot marked at every print, $ at 1x, the mean of the
/// grids.
fn open_fall(v: &[&Trade]) -> f64 {
    let mut out = 0.0;
    for grid in GRIDS {
        // (ms, kind: 0 the fill, 1 a print, 2 a take, 3 the exit, lot, the price of a print, the piece's place)
        let mut events: Vec<(i64, u8, usize, f64, usize)> = Vec::new();
        let mine: Vec<&&Trade> = v.iter().filter(|t| t.l.grid == grid).collect();
        for (i, t) in mine.iter().enumerate() {
            events.push((t.l.t_in, 0, i, 0.0, 0));
            events.extend(t.l.path.iter().map(|&(at, p)| (at, 1, i, p, 0)));
            for (k, p) in t.pieces.iter().enumerate() {
                events.push((p.t, if p.take { 2 } else { 3 }, i, 0.0, k));
            }
        }
        events.sort_by_key(|e| (e.0, e.1, e.2));
        // lot -> (standing $, mark $)
        let mut open: HashMap<usize, (f64, f64)> = HashMap::new();
        let (mut closed, mut high, mut deep) = (0.0f64, 0.0f64, 0.0f64);
        let mut price: HashMap<usize, f64> = HashMap::new();
        for (_, kind, i, x, k) in events {
            let Some(t) = mine.get(i) else { continue };
            match kind {
                0 => {
                    open.insert(i, (t.size, 0.0));
                }
                1 => {
                    price.insert(i, x);
                    if let Some(o) = open.get_mut(&i) {
                        o.1 = t.l.sign() * (x / t.l.p_in - 1.0) * o.0;
                    }
                }
                2 => {
                    if let (Some(p), Some(o)) = (t.pieces.get(k), open.get_mut(&i)) {
                        closed += p.pnl;
                        o.0 -= p.freed;
                        let at = price.get(&i).copied().unwrap_or(t.l.p_in);
                        o.1 = t.l.sign() * (at / t.l.p_in - 1.0) * o.0;
                    }
                }
                _ => {
                    closed += t.pieces.last().map_or(0.0, |p| p.pnl);
                    open.remove(&i);
                }
            }
            high = high.max(closed);
            let marked: f64 = open.values().map(|o| o.1.min(0.0)).sum();
            deep = deep.max(high - closed - marked);
        }
        out += deep / 4.0;
    }
    out
}

const HEAD: &str = "days\tset\tside\trow\tusd\tpct\tfall\tfall_pct\ttrades\twon\twin_loss\tsharpe\tminus\tworst\tworst_day\tworst_week\tmpp\tmpu\toct\tnov\tdec\ttaken_lots\tlive_at_fall\tdiff\tdiff5\tdiff50\tdiff95\tfall2x_pct\topen2x_usd\topen2x_pct\n";

fn pick<'a, 'b>(v: &'b [Trade<'a>], side: i8) -> Vec<&'b Trade<'a>> {
    v.iter().filter(|t| side == 0 || t.l.sd == side).collect()
}

fn rows(span: &Span, out: &mut String, days: &str, books: &[Book]) {
    for (set, name) in [(1usize, "fine"), (0, "every")] {
        for (side, side_name) in [(0i8, "all"), (1, "long"), (-1, "short")] {
            let Some(base) = books.first().and_then(|b| b.sets.get(set)) else {
                continue;
            };
            let base = pick(base, side);
            let live = sums(span, &base);
            for ((row, ..), b) in ROWS.iter().zip(books) {
                let Some(v) = b.sets.get(set) else { continue };
                let v = pick(v, side);
                let s = sums(span, &v);
                let [p5, p50, p95] = band(span, &v, &base);
                let open = 2.0 * open_fall(&v);
                let _ = write!(out, "{days}\t{name}\t{side_name}\t{row}");
                for x in [
                    s.usd,
                    100.0 * s.usd / DEPOSIT,
                    s.fall,
                    100.0 * s.fall / DEPOSIT,
                    s.trades,
                    s.won,
                    s.win_loss,
                    s.sharpe,
                    s.minus,
                    s.worst,
                    s.worst_day,
                    s.worst_week,
                    s.mpp,
                    s.mpu,
                    s.months[0],
                    s.months[1],
                    s.months[2],
                    s.taken,
                    live.usd * s.fall / live.fall,
                    s.usd - live.usd,
                    p5,
                    p50,
                    p95,
                    200.0 * s.fall / DEPOSIT,
                    open,
                    100.0 * open / DEPOSIT,
                ] {
                    let _ = write!(out, "\t{x:.3}");
                }
                out.push('\n');
            }
        }
    }
}

/// Gate 1: the base with every lever off against the stored fine lots, lot for lot.
fn gate(a: &Args, base: &Book, first: i64, last: i64) -> Result<String> {
    let (head, lines) = tsv::open(&a.stored)?;
    let at = tsv::places(
        &head,
        ["phase", "coin", "sd", "t_in_ms", "size_usd", "usd_real"],
    )?;
    let mut stored: BTreeMap<(u32, String, i8, i64), (f64, f64)> = BTreeMap::new();
    for line in lines {
        let line = line?;
        let [grid, coin, sd, t_in, size, usd] = tsv::fields(&line, &at)?;
        let t_in: i64 = tsv::parse(t_in)?;
        let day = t_in.div_euclid(DAY_MS);
        if day < first || day > last {
            continue;
        }
        stored.insert(
            (
                tsv::parse(grid)?,
                coin.to_string(),
                tsv::parse::<i8>(sd)?.signum(),
                t_in,
            ),
            (tsv::parse(size)?, tsv::parse(usd)?),
        );
    }
    let total = stored.len();
    let stored_usd: f64 = stored.values().map(|v| v.1).sum::<f64>() / 4.0;
    let (mut equal, mut differ, mut new, mut largest) = (0, 0, 0, 0.0f64);
    let fine = base.sets.get(1).context("no fine set")?;
    for t in fine {
        let key = (t.l.grid, t.l.coin.clone(), t.l.sd, t.l.t_in);
        match stored.remove(&key) {
            Some((size, usd)) => {
                let gap = (usd - t.pnl).abs();
                largest = largest.max(gap);
                if gap <= 1e-6 && (size - t.size).abs() <= 1e-6 {
                    equal += 1;
                } else {
                    differ += 1;
                }
            }
            None => new += 1,
        }
    }
    let mine: f64 = fine.iter().map(|t| t.pnl).sum::<f64>() / 4.0;
    Ok(format!(
        "gate_off\tstored {total}\tequal {equal}\tdiffer {differ}\tonly_stored {}\tonly_new {new}\tlargest_gap_usd {largest:.6}\tstored_usd {stored_usd:.3}\tnew_usd {mine:.3}\n",
        stored.len()
    ))
}

pub(super) fn dump(v: &[Trade]) -> String {
    let mut out = String::from("grid\tcoin\tsd\tt_in_ms\tt_out_ms\thow\tp_in\tp_out\tstop_px\tsize_usd\tusd\tfine\tplanned_usd\ttake_px\ttake_usd\ttake_t_ms\tbehind_usd\tbook\tmfe_r\tmae_r\n");
    for t in v {
        let l = t.l;
        let first = t.pieces.iter().find(|p| p.take).map_or(0, |p| p.t);
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{first}\t{}\t{}\t{}\t{}",
            l.grid,
            l.coin,
            l.sd,
            l.t_in,
            l.t_out,
            l.how,
            l.p_in,
            l.p_out,
            l.stop_px,
            t.size,
            t.pnl,
            u8::from(l.fine),
            l.size,
            if t.taken > 0.0 { l.lim } else { f64::NAN },
            t.taken * l.p_in,
            l.behind.unwrap_or(f64::NAN),
            u8::from(l.book),
            l.mfe_r,
            l.mae_r,
        );
    }
    out
}

/// What the levers met on the way: lots by mark, sizes, the take.
fn counts(books: &[Book], base: &[Lot], life: &[Lot]) -> String {
    let mut out = String::from(
        "set\trow\tlots\tno_book\tfar_stop\tsize_cut\tzero_size_dropped\tunder_5_usd\ttake_hit\n",
    );
    for (set, name) in [(1usize, "fine"), (0, "every")] {
        for ((row, of_life, ruled, _), b) in ROWS.iter().zip(books) {
            let Some(v) = b.sets.get(set) else { continue };
            let count = |f: &dyn Fn(&Trade) -> bool| n(v.iter().filter(|t| f(t)).count()) / 4.0;
            let zero = if *ruled {
                let lots = if *of_life { life } else { base };
                n(lots
                    .iter()
                    .filter(|l| set == 0 || l.fine)
                    .filter(|l| scale(l) <= 0.0)
                    .count())
                    / 4.0
            } else {
                0.0
            };
            let _ = writeln!(
                out,
                "{name}\t{row}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{zero:.2}\t{:.2}\t{:.2}",
                n(v.len()) / 4.0,
                count(&|t| !t.l.book),
                count(&|t| t.l.book && t.l.behind.is_none()),
                count(&|t| *ruled && scale(t.l) < 1.0),
                count(&|t| t.size < 5.0),
                count(&|t| t.taken > 0.0),
            );
        }
    }
    out
}

pub fn read(a: &Args) -> Result<String> {
    let steps = lots::steps(&a.ticks)?;
    let (first, last) = (day_of(a.from), day_of(a.to));
    ensure!(first >= OCT1 && first <= last, "days outside the study");
    let mut base = lots::read(&a.base, &steps, first, last, a.flight_ms)?;
    let mut life = lots::read(&a.life, &steps, first, last, a.flight_ms)?;
    let mut said = String::new();
    for (name, v) in [("base", &mut base), ("life", &mut life)] {
        walk::prints(v, &a.tape, last + 1, a.threads)?;
        let (hours, fetched, absent) = books::mark(v, &a.store, a.threads, false)?;
        let _ = writeln!(
            said,
            "{name}\tlots {}\tcoin_hours {hours}\tfetched {fetched}\tabsent {absent}",
            v.len()
        );
    }
    let span = Span {
        first,
        days: usize::try_from(last - first + 1).unwrap_or(1),
    };
    let books_of = |lead: i64, without: bool| -> Vec<Book> {
        ROWS.iter()
            .map(|&(_, l, s, t)| book(if l { &life } else { &base }, s, t, lead, without))
            .collect()
    };
    let all = books_of(0, false);
    let save = |name: &str, text: &str| {
        std::fs::write(a.out.join(name), text).with_context(|| format!("write {name}"))
    };
    let first_book = all.first().context("no book")?;
    if first >= OCT1 && a.stored.exists() {
        said.push_str(&gate(a, first_book, first, last)?);
    }
    let mut table = String::from(HEAD);
    rows(&span, &mut table, "all", &all);
    rows(&span, &mut table, "no_evening", &books_of(0, true));
    save("rows.tsv", &table)?;
    let mut early = String::from(HEAD);
    rows(
        &span,
        &mut early,
        "take_stops_4ms_early",
        &books_of(4, false),
    );
    save("rows-take-early.tsv", &early)?;
    save("counts.tsv", &counts(&all, &base, &life))?;
    for ((row, ..), b) in ROWS.iter().zip(&all) {
        if let Some(v) = b.sets.first() {
            save(&format!("lots-{row}-every.tsv"), &dump(v))?;
        }
        if let Some(v) = b.sets.get(1) {
            save(&format!("lots-{row}-fine.tsv"), &dump(v))?;
        }
    }
    save("gate.txt", &said)?;
    Ok(said)
}

/// Gate 3, the size rule alone on the lots its page read: cell 1700 of the re-check map at the mended walk.
pub fn size_gate(a: &Args) -> Result<String> {
    let walk = a.walk.as_ref().context("--walk")?;
    let days = a.days.as_ref().context("--days")?;
    let (_, _, all) = load(&a.runs, walk, days)?;
    let stops = lots::stops(&a.runs, 1700)?;
    let live: Vec<&Recheck> = all.iter().filter(|l| l.cell == 1700).collect();
    ensure!(!live.is_empty(), "no lot of cell 1700");
    let mut marks: Vec<Lot> = live
        .iter()
        .map(|l| {
            let step = l.step.unwrap_or(f64::NAN);
            lots::from_recheck(l, &stops, step, l.step.is_some_and(|s| s < 0.0001))
        })
        .collect::<Result<_>>()?;
    let (hours, fetched, absent) = books::mark(&mut marks, &a.store, a.threads, false)?;
    let mut out = format!(
        "lots {}\twith_the_mark {}\tcoin_hours {hours}\tfetched {fetched}\tabsent {absent}\nset\trow\tlots\tusd\tfall\n",
        n(marks.len()) / 4.0,
        n(marks.iter().filter(|m| m.behind.is_some()).count()) / 4.0,
    );
    let by: HashMap<(u32, &str, i8, i64), f64> = marks
        .iter()
        .map(|m| ((m.grid, m.coin.as_str(), m.sd, m.t_in), scale(m)))
        .collect();
    for (fine, name) in [(false, "every"), (true, "fine")] {
        for ruled in [false, true] {
            let set: Vec<Recheck> = live
                .iter()
                .filter(|l| !fine || l.step.is_some_and(|s| s < 0.0001))
                .map(|&l| {
                    let mut x = l.clone();
                    if ruled {
                        x.size *= by
                            .get(&(x.phase, x.coin.as_str(), x.sd, x.t_in))
                            .copied()
                            .unwrap_or(1.0);
                    }
                    x
                })
                .collect();
            let taken = grant(&set.iter().filter(|l| l.size > 0.0).collect::<Vec<_>>());
            let (mut usd, mut fall) = (0.0, 0.0);
            for grid in GRIDS {
                let mut exits: Vec<(i64, f64)> = taken
                    .iter()
                    .filter(|l| l.phase == grid)
                    .map(|l| (l.t_out, l.own_bps * l.size * 1e-4))
                    .collect();
                usd += exits.iter().map(|e| e.1).sum::<f64>() / 4.0;
                fall += drawdown_of(&mut exits).0 / 4.0;
            }
            let _ = writeln!(
                out,
                "{name}\t{}\t{:.2}\t{usd:.3}\t{fall:.3}",
                if ruled { "size_rule" } else { "all" },
                n(taken.len()) / 4.0
            );
        }
    }
    std::fs::write(a.out.join("size-gate.tsv"), &out)?;
    Ok(out)
}
