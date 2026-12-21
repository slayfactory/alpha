//! TK-1125 fill realism: our lot's notional against the market's traded $ that could have filled it, for every lot of a `--dump-fills` layer (the four MACD books of the H-J combos grid: OFF, OFF + stop, C2, C4).
//!
//! Owner (21.12.2026, layer `wk-macd-stop`): «по лин самая большая прибыль и один из самых больших убытков. ни то ни это невозможно достичь на такой марже там просто нет такого объёма» · «ake такая же хуйня какой там объём то вообще».
//! A MEASURE, not a fix and not a trading conclusion: nothing is removed from a book.
//!
//! Every lot has two fills (events). The entry: a maker limit at the level (a buy for a long, a sell for a short); the engine fills it at the first print at or through the level, so the touch and the fill are the same print.
//! The exit: the opposite side; a maker limit at the live centre for `how` 0 (and 33), a taker for 1, 3, 4, 30 - 32; `how` 21 is netted by an opposite fill of the same book and has no market exit of its own.
//! * market $ of an event in a window = the notional (`price x quantity`) of the prints in the window whose aggressor could have traded against our order (our maker buy: a sell hit the bid, `bm`; our maker sell: a buy lifted the
//!   ask; our taker buy: the other buyers' prints; our taker sell: the other sellers') AND whose price is our price or better for us (a buy: <= ours; a sell: >= ours);
//! * ours $ of an event in a window = the notional of every event of the same book, coin, side and role (maker / taker) whose time is in the window and whose price is our price or DEEPER (a buy: <=; a sell: >=): the orders that only
//!   the same prints can fill (Hall's condition: the market $ must cover them all), the event itself included;
//! * participation = ours / market (+inf when the market $ is 0); a lot's participation in a window = the larger of its entry's and its exit's (the entry's alone for a netted exit); an unread window is NaN.
//!
//! Windows: `ms` = the fill's own millisecond `[t, t + 1)` (one sweep); `fill` = `[t, t + 1 s)` (the rung and the live centre are re-placed every second: the life of the order at that price after the touch); `1m` = `[t - 30 s, t + 30 s)`;
//! `5m` = `[t - 150 s, t + 150 s)`. A window that reaches a missing day of the tape is unread.
//!
//! Minutes: on every day that holds an entry or an exit of a coin (any book), the traded $ of each of its 1 440 clock minutes (all prints, both sides): «какой там объём» against our lot.
//!
//! The fill print (the critic's F1 - F2, `docs/research/reviews/tk1125-critic-2026-12-21-fill-realism.md`): the engine fills a resting order (a maker entry, a maker exit) on a print of EITHER side at its price, and a taker exit (the MACD exit, the stop) at the first print of either
//! side (`macd.rs`: «a print of either side fills the exit»). So the print that filled an order may be one that could not trade against it. The prints that can have filled it, in the fill's own millisecond: a resting order (a maker entry, a maker exit) - a print at its price
//! or through it (the engine fills a limit at its level on the first print at or through it); a taker exit - a print at exactly its price (the engine takes the print's price). Per fill: `valid` = one of those prints is of an aggressor that could trade against our order;
//! `other` = such prints are there, all of the other aggressor (a taker exit so priced is at the other side's quote: its price is better than a real fill's by the spread; a resting order so filled had to wait for a valid print); `none` = no such print.
//! Counted per book, coin and kind of fill (`fillprint.tsv`), never removed from a book. `part_valid` = the participation by the fills whose print could trade: the entry, a maker exit, and a taker exit whose print is `valid` (a taker exit priced at the other side's print
//! has its depth at that price unmeasured, not counted as 0 there).
//!
//! The fillable share of a lot (a MODEL, our reading): `min(1, 1 / participation)` of the lot's larger participation (the market $ at our side and price covers `ours / participation` of the group's orders at that price; the queue ahead is ignored; linear in the share);
//! the lot's net $ × that share beside the measured net. Two versions: by the maker fills alone (the entry and a maker exit: the hard part) and by the fills whose print could trade (`part_valid`). Parts by calendar month of the entry (`months.tsv`): counts and sums, no averages.
//!
//! The direction of every bias left (stated, none removed): the queue ahead of our resting order is not counted (a real participation is larger: towards the owner); our own price impact on the next prints is not counted (towards the owner); a taker's depth is counted at
//! our price or better only (a real taker also takes worse levels, so its participation is overstated: towards the owner), while a taker exit whose fill print is `other` is priced better than a real fill by the spread (towards the book, in $; the depth at the real price is unmeasured);
//! the 1m / 5m windows hold prints from before our order existed (towards the book); the engine fills a resting order on an `other` print, the measure counts only prints that could trade, so such a fill shows 0 matching $ in its own millisecond.
//!
//! The input is `fills.tsv` of `alpha-wickentry retune run --dump-fills`; the tape is the engine's (`wickwalk::tape`, the accessor `slice_usd_bm`). The output: `lots.tsv` (every lot, every window), `coins.tsv` (per book and coin),
//! `fillprint.tsv` (per book, coin and kind of fill), `months.tsv` (per book, coin and month), `minutes.tsv` (per coin), `tables.md`, `summary.json`. Python computes none of it (В-339).

use super::liquidity::quantile;
use super::retune::volcut::fmt_g;
use crate::wickwalk::calmonth::civil_from_days;
use crate::wickwalk::num::{f64_from_usize, i64_from_f64};
use crate::wickwalk::tape::{extend_last_day_to_month, CoinTape, DAY_MS};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// The windows: name, start and end relative to the fill's print, ms (`[t + a, t + b)`).
pub const WIN: [(&str, i64, i64); 4] = [
    ("ms", 0, 1),
    ("fill", 0, 1_000),
    ("1m", -30_000, 30_000),
    ("5m", -150_000, 150_000),
];
pub const NW: usize = 4;
/// The span every window lies in.
const SPAN: (i64, i64) = (-150_000, 150_000);
/// The participation bars of the tables: 100 %, 25 %, 10 %.
pub const BARS: [f64; 3] = [1.0, 0.25, 0.1];
const MINUTE_MS: i64 = 60_000;
const MINUTES: usize = 1_440;
/// `how` of a lot closed by the end of the tape: a mark at the last print, not a fill.
pub const HOW_END_OF_TAPE: u8 = 3;

// ---------------------------------------------------------------------------------------------------------------------------------
// the lots and their fills

/// One lot of `fills.tsv` (the columns this pass reads) and the name of its book.
#[derive(Clone, Debug)]
pub struct Lot {
    pub book: String,
    pub cell: String,
    pub job: String,
    pub coin: String,
    pub pos: String,
    pub lot: String,
    /// +1 a long (the entry buys), -1 a short
    pub sd: i64,
    pub how: u8,
    pub t_in: i64,
    pub p_in: f64,
    pub t_out: i64,
    pub p_out: f64,
    pub net_usd: f64,
    pub net_bps: f64,
}

/// One fill of a lot: its time, price (×1e8), our side, our role and our notional.
#[derive(Clone, Copy, Debug)]
pub struct Ev {
    pub lot: usize,
    pub exit: bool,
    pub t: i64,
    pub pe8: i64,
    pub buy: bool,
    pub maker: bool,
    pub usd: f64,
}

/// The role of a lot's exit by its `how`: `Some(true)` a maker (the live centre, the maker target), `Some(false)` a taker, `None` netted by an opposite fill (no market exit).
#[must_use]
pub fn exit_role(how: u8) -> Option<bool> {
    match how {
        21 => None,
        0 | 33 => Some(true),
        _ => Some(false),
    }
}

/// A price as the tape's integer (×1e8, rounded).
#[must_use]
pub fn pe8_of(p: f64) -> i64 {
    i64_from_f64((p * 1e8).round())
}

/// The fills of every lot: the entry (maker, notional `lot_usd`), then the exit unless netted (notional `lot_usd × p_out / p_in`).
#[must_use]
pub fn events(lots: &[Lot], lot_usd: f64) -> Vec<Ev> {
    let mut out = Vec::with_capacity(lots.len() * 2);
    for (i, l) in lots.iter().enumerate() {
        let buy = l.sd > 0;
        out.push(Ev {
            lot: i,
            exit: false,
            t: l.t_in,
            pe8: pe8_of(l.p_in),
            buy,
            maker: true,
            usd: lot_usd,
        });
        if let Some(maker) = exit_role(l.how) {
            let usd = if l.p_in > 0.0 {
                lot_usd * l.p_out / l.p_in
            } else {
                f64::NAN
            };
            out.push(Ev {
                lot: i,
                exit: true,
                t: l.t_out,
                pe8: pe8_of(l.p_out),
                buy: !buy,
                maker,
                usd,
            });
        }
    }
    out
}

/// Whether a print (price `pe8`, `bm` = the buyer was the maker) could have traded against our order `ev`: the aggressor of the other side for a maker, of our side for a taker, at our price or better for us.
#[inline]
#[must_use]
pub fn matches(ev: &Ev, pe8: i64, bm: bool) -> bool {
    let side = bm == (ev.buy == ev.maker);
    let price = if ev.buy { pe8 <= ev.pe8 } else { pe8 >= ev.pe8 };
    side && price
}

/// The market $ of `ev` in every window (`pob`: the prints that match it; `all`: every print) from the prints `t, pe8, usd, bm` (any superset of the windows, `t` sorted).
#[must_use]
pub fn market(ev: &Ev, t: &[i64], pe8: &[i64], usd: &[f64], bm: &[bool]) -> ([f64; NW], [f64; NW]) {
    let mut pob = [0.0; NW];
    let mut all = [0.0; NW];
    let i = t.partition_point(|&x| x < ev.t + SPAN.0);
    let j = t.partition_point(|&x| x < ev.t + SPAN.1);
    let it = t
        .get(i..j)
        .unwrap_or(&[])
        .iter()
        .zip(pe8.get(i..j).unwrap_or(&[]))
        .zip(usd.get(i..j).unwrap_or(&[]))
        .zip(bm.get(i..j).unwrap_or(&[]));
    for (((&tk, &pk), &uk), &bk) in it {
        let hit = matches(ev, pk, bk);
        for ((w, p), a) in WIN.iter().zip(pob.iter_mut()).zip(all.iter_mut()) {
            if tk >= ev.t + w.1 && tk < ev.t + w.2 {
                *a += uk;
                if hit {
                    *p += uk;
                }
            }
        }
    }
    (pob, all)
}

/// What the print of a fill was to the order it filled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillPrint {
    /// a print at the fill's millisecond that can have filled the order (a resting order: at its price or through it; a taker exit: at exactly its price) whose aggressor could trade against our order
    Valid,
    /// such prints are there, all of the other aggressor
    Other,
    /// no such print in that millisecond
    Missing,
}

impl FillPrint {
    /// The word of the tables.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Valid => "valid",
            Self::Other => "other",
            Self::Missing => "none",
        }
    }
}

/// The class of the print that filled `ev`: among the prints of its own millisecond that can have filled it (a resting order: at its price or through it; a taker exit: at exactly its price), one that could trade against it (`Valid`),
/// only others (`Other`), none (`Missing`). `t, pe8, bm` are any superset of that millisecond's prints, `t` sorted.
#[must_use]
pub fn fill_print(ev: &Ev, t: &[i64], pe8: &[i64], bm: &[bool]) -> FillPrint {
    let i = t.partition_point(|&x| x < ev.t);
    let j = t.partition_point(|&x| x < ev.t + 1);
    let mut seen = false;
    for (&pk, &bk) in pe8
        .get(i..j)
        .unwrap_or(&[])
        .iter()
        .zip(bm.get(i..j).unwrap_or(&[]))
    {
        let at_price = match (ev.maker, ev.buy) {
            (false, _) => pk == ev.pe8,
            (true, true) => pk <= ev.pe8,
            (true, false) => pk >= ev.pe8,
        };
        if at_price {
            if matches(ev, pk, bk) {
                return FillPrint::Valid;
            }
            seen = true;
        }
    }
    if seen {
        FillPrint::Other
    } else {
        FillPrint::Missing
    }
}

/// Whether an exit's depth enters `part_ok`: a maker exit, or a taker exit whose print could trade against it (a taker exit priced at the other side's print has its depth at that price unmeasured); a netted exit has none.
#[must_use]
pub fn exit_counts(exit_maker: Option<bool>, fp_out: Option<FillPrint>) -> bool {
    match exit_maker {
        Some(true) => true,
        Some(false) => fp_out == Some(FillPrint::Valid),
        None => false,
    }
}

/// The share of a lot's notional the prints could fill (a model): 1 / participation, at most 1; 0 when the market is 0 (+inf), 1 for an unread window (NaN).
#[must_use]
pub fn fill_share(part: f64) -> f64 {
    if part.is_nan() || part <= 1.0 {
        1.0
    } else {
        1.0 / part
    }
}

/// Ours $ of every event in every window: for event `f`, the notional of the events `g` of `f`'s group (the same book, coin, side and role) with `g.t` in `f`'s window and `g`'s price `f`'s or deeper.
/// `groups` holds the indices into `evs` of each group; the result is aligned with `evs`.
#[must_use]
pub fn ours(evs: &[Ev], groups: &[Vec<usize>]) -> Vec<[f64; NW]> {
    let mut out = vec![[0.0; NW]; evs.len()];
    for g in groups {
        let mut idx: Vec<usize> = g.clone();
        idx.sort_by_key(|&i| evs.get(i).map_or(0, |e| e.t));
        let ts: Vec<i64> = idx.iter().map(|&i| evs.get(i).map_or(0, |e| e.t)).collect();
        for &fi in &idx {
            let Some(f) = evs.get(fi) else { continue };
            let a = ts.partition_point(|&x| x < f.t + SPAN.0);
            let b = ts.partition_point(|&x| x < f.t + SPAN.1);
            let mut s = [0.0; NW];
            for &gi in idx.get(a..b).unwrap_or(&[]) {
                let Some(e) = evs.get(gi) else { continue };
                let deeper = if f.buy {
                    e.pe8 <= f.pe8
                } else {
                    e.pe8 >= f.pe8
                };
                if !deeper {
                    continue;
                }
                for (w, x) in WIN.iter().zip(s.iter_mut()) {
                    if e.t >= f.t + w.1 && e.t < f.t + w.2 {
                        *x += e.usd;
                    }
                }
            }
            if let Some(o) = out.get_mut(fi) {
                *o = s;
            }
        }
    }
    out
}

/// ours / market: +inf when the market is 0 and ours is not, NaN when either is NaN.
#[must_use]
pub fn ratio(ours: f64, mkt: f64) -> f64 {
    if ours.is_nan() || mkt.is_nan() {
        f64::NAN
    } else if mkt > 0.0 {
        ours / mkt
    } else if ours > 0.0 {
        f64::INFINITY
    } else {
        0.0
    }
}

/// The traded $ of each clock minute of the day that starts at `day_ms`, from the day's prints `t, usd` (1 440 bins; a minute with no print is 0).
#[must_use]
pub fn minute_bins(t: &[i64], usd: &[f64], day_ms: i64) -> Vec<f64> {
    let mut b = vec![0.0; MINUTES];
    for (&tk, &uk) in t.iter().zip(usd) {
        let m = (tk - day_ms).div_euclid(MINUTE_MS);
        if let Some(x) = usize::try_from(m).ok().and_then(|m| b.get_mut(m)) {
            *x += uk;
        }
    }
    b
}

// ---------------------------------------------------------------------------------------------------------------------------------
// reading

/// The lots of `path` whose cell is one of `books` (cell -> book name), in file order.
pub fn read_fills(path: &Path, books: &[(String, String)]) -> Result<Vec<Lot>> {
    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines
        .next()
        .ok_or_else(|| anyhow!("{}: empty", path.display()))?
        .split('\t')
        .collect();
    let col = |name: &str| -> Result<usize> {
        head.iter()
            .position(|h| *h == name)
            .ok_or_else(|| anyhow!("{}: no column `{name}`", path.display()))
    };
    let names = [
        "cell", "job", "coin", "pos", "lot", "sd", "how", "t_in_ms", "p_in", "t_out_ms", "p_out",
        "net_usd", "net_bps",
    ];
    let c: Vec<usize> = names.iter().map(|n| col(n)).collect::<Result<_>>()?;
    let mut out = Vec::new();
    for (n, line) in lines.enumerate() {
        if line.is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        let s = |k: usize| -> Result<&str> {
            c.get(k)
                .and_then(|&ci| f.get(ci))
                .copied()
                .ok_or_else(|| anyhow!("{}: row {} is short", path.display(), n + 2))
        };
        let Some(book) = books.iter().find(|(cell, _)| cell == s(0).unwrap_or("")) else {
            continue;
        };
        let num = |k: usize| -> Result<f64> {
            let x = s(k)?;
            x.parse::<f64>()
                .map_err(|e| anyhow!("{}: row {} `{x}`: {e}", path.display(), n + 2))
        };
        let int = |k: usize| -> Result<i64> {
            let x = s(k)?;
            x.parse::<i64>()
                .map_err(|e| anyhow!("{}: row {} `{x}`: {e}", path.display(), n + 2))
        };
        out.push(Lot {
            book: book.1.clone(),
            cell: s(0)?.to_string(),
            job: s(1)?.to_string(),
            coin: s(2)?.to_string(),
            pos: s(3)?.to_string(),
            lot: s(4)?.to_string(),
            sd: int(5)?,
            how: u8::try_from(int(6)?).map_err(|e| anyhow!("how: {e}"))?,
            t_in: int(7)?,
            p_in: num(8)?,
            t_out: int(9)?,
            p_out: num(10)?,
            net_usd: num(11)?,
            net_bps: num(12)?,
        });
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------------------------------------------
// measuring

/// The market of one event: per window the matching $ and all $, and whether the span's tape was fully read.
#[derive(Clone, Copy)]
struct EvMkt {
    pob: [f64; NW],
    all: [f64; NW],
    fp: FillPrint,
    read: bool,
}

/// The traded $ per minute on the coin's trade days.
#[derive(Clone, Debug, Default)]
pub struct Minutes {
    pub days: usize,
    pub days_read: usize,
    pub per_min: Vec<f64>,
    /// the traded $ of every UTC day that holds a fill of the coin and of the day before it (epoch day -> $, all prints; NaN when the day is not in the tape)
    pub day_usd: BTreeMap<i64, f64>,
}

/// Every event's market (aligned with `evs`) and every coin's minutes, one worker per coin at a time.
fn measure(
    lots: &[Lot],
    evs: &[Ev],
    root: &Path,
    threads: usize,
) -> Result<(Vec<EvMkt>, BTreeMap<String, Minutes>)> {
    let mut by_coin: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, e) in evs.iter().enumerate() {
        if let Some(l) = lots.get(e.lot) {
            by_coin.entry(l.coin.as_str()).or_default().push(i);
        }
    }
    let mut groups: Vec<(&str, Vec<usize>)> = by_coin.into_iter().collect();
    for g in &mut groups {
        g.1.sort_by_key(|&i| evs.get(i).map_or(0, |e| e.t));
    }
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, EvMkt)>> = Mutex::new(Vec::new());
    let mins: Mutex<BTreeMap<String, Minutes>> = Mutex::new(BTreeMap::new());
    std::thread::scope(|sc| {
        for _ in 0..threads.max(1) {
            sc.spawn(|| loop {
                let gi = next.fetch_add(1, Ordering::Relaxed);
                let Some((coin, idx)) = groups.get(gi) else {
                    break;
                };
                let mut tape = CoinTape::new(root, coin);
                let mut part = Vec::with_capacity(idx.len());
                let mut cache: Option<(i64, crate::wickwalk::tape::Slice, Vec<f64>, Vec<bool>)> =
                    None;
                for &i in idx {
                    let Some(e) = evs.get(i) else { continue };
                    if cache.as_ref().is_none_or(|c| c.0 != e.t) {
                        let (s, u, b) = tape.slice_usd_bm(e.t + SPAN.0, e.t + SPAN.1, e.t + SPAN.0);
                        cache = Some((e.t, s, u, b));
                    }
                    if let Some((_, s, u, b)) = cache.as_ref() {
                        let (pob, all) = market(e, &s.t, &s.pe8, u, b);
                        part.push((
                            i,
                            EvMkt {
                                pob,
                                all,
                                fp: fill_print(e, &s.t, &s.pe8, b),
                                read: s.ok,
                            },
                        ));
                    }
                }
                // the minutes of the coin's trade days, a fresh tape walked forward
                let days: BTreeSet<i64> = idx
                    .iter()
                    .filter_map(|&i| evs.get(i))
                    .map(|e| e.t.div_euclid(DAY_MS))
                    .collect();
                let mut m = Minutes {
                    days: days.len(),
                    ..Minutes::default()
                };
                let mut tape = CoinTape::new(root, coin);
                // the trade days and the day before each (the turnover known before an entry)
                let walk: BTreeSet<i64> = days.iter().flat_map(|&d| [d - 1, d]).collect();
                for d in walk {
                    let (s, u) = tape.slice_usd(d * DAY_MS, d * DAY_MS + DAY_MS, d * DAY_MS);
                    m.day_usd.insert(
                        d,
                        if s.ok {
                            u.iter().sum::<f64>()
                        } else {
                            f64::NAN
                        },
                    );
                    if s.ok && days.contains(&d) {
                        m.days_read += 1;
                        m.per_min.extend(minute_bins(&s.t, &u, d * DAY_MS));
                    }
                }
                if let Ok(mut g) = done.lock() {
                    g.extend(part);
                }
                if let Ok(mut g) = mins.lock() {
                    g.insert((*coin).to_string(), m);
                }
            });
        }
    });
    let mut all = done
        .into_inner()
        .map_err(|_| anyhow!("a worker panicked"))?;
    all.sort_by_key(|x| x.0);
    if all.len() != evs.len() {
        bail!("measured {} of {} events", all.len(), evs.len());
    }
    let mins = mins
        .into_inner()
        .map_err(|_| anyhow!("a worker panicked"))?;
    Ok((all.into_iter().map(|x| x.1).collect(), mins))
}

/// One lot's numbers: our notional, ours and the market per window for the entry and the exit (NaN for a netted exit), participation.
#[derive(Clone, Debug)]
pub struct Row {
    pub usd_in: f64,
    pub usd_out: f64,
    pub exit_maker: Option<bool>,
    pub ours_in: [f64; NW],
    pub mkt_in: [f64; NW],
    pub all_in: [f64; NW],
    pub ours_out: [f64; NW],
    pub mkt_out: [f64; NW],
    pub all_out: [f64; NW],
    pub part_in: [f64; NW],
    pub part_out: [f64; NW],
    /// the larger of the entry's and the exit's (a NaN side is skipped; NaN when both are)
    pub part: [f64; NW],
    /// the same over the maker fills only (the entry and a maker exit): the prints are the only way such an order fills, so over 100 % the modelled fill did not happen in full (the queue ahead of us is not counted either)
    pub part_mk: [f64; NW],
    /// the same over the fills whose print could trade: the entry, a maker exit and a taker exit whose print is `valid` (a taker exit priced at the other side's print has its depth at that price unmeasured)
    pub part_ok: [f64; NW],
    /// the class of the print that filled the entry / the exit (`None`: an unread window, or a netted exit)
    pub fp_in: Option<FillPrint>,
    pub fp_out: Option<FillPrint>,
    /// the fillable share of the lot per window (a model): `fill_share` of `part_ok` / of `part_mk`
    pub share_ok: [f64; NW],
    pub share_mk: [f64; NW],
    pub read: bool,
}

fn rows_of(lots: &[Lot], evs: &[Ev], mk: &[EvMkt], ours_v: &[[f64; NW]]) -> Vec<Row> {
    let nan = [f64::NAN; NW];
    let mut rows: Vec<Row> = lots
        .iter()
        .map(|l| Row {
            usd_in: f64::NAN,
            usd_out: f64::NAN,
            exit_maker: exit_role(l.how),
            ours_in: nan,
            mkt_in: nan,
            all_in: nan,
            ours_out: nan,
            mkt_out: nan,
            all_out: nan,
            part_in: nan,
            part_out: nan,
            part: nan,
            part_mk: nan,
            part_ok: nan,
            fp_in: None,
            fp_out: None,
            share_ok: [1.0; NW],
            share_mk: [1.0; NW],
            read: true,
        })
        .collect();
    for ((e, m), o) in evs.iter().zip(mk).zip(ours_v) {
        let Some(r) = rows.get_mut(e.lot) else {
            continue;
        };
        let pob = if m.read { m.pob } else { nan };
        let all = if m.read { m.all } else { nan };
        let mut part = [f64::NAN; NW];
        for ((p, &x), &y) in part.iter_mut().zip(o.iter()).zip(pob.iter()) {
            *p = ratio(x, y);
        }
        r.read &= m.read;
        let fp = m.read.then_some(m.fp);
        if e.exit {
            r.usd_out = e.usd;
            r.ours_out = *o;
            r.mkt_out = pob;
            r.all_out = all;
            r.part_out = part;
            r.fp_out = fp;
        } else {
            r.usd_in = e.usd;
            r.ours_in = *o;
            r.mkt_in = pob;
            r.all_in = all;
            r.part_in = part;
            r.fp_in = fp;
        }
    }
    for r in &mut rows {
        let mk_out = r.exit_maker == Some(true);
        let ok_out = exit_counts(r.exit_maker, r.fp_out);
        for ((((p, q), o), &a), &b) in r
            .part
            .iter_mut()
            .zip(r.part_mk.iter_mut())
            .zip(r.part_ok.iter_mut())
            .zip(&r.part_in)
            .zip(&r.part_out)
        {
            *p = a.max(b);
            *q = if mk_out { a.max(b) } else { a };
            *o = if ok_out { a.max(b) } else { a };
        }
        for ((s, sm), (&p, &q)) in r
            .share_ok
            .iter_mut()
            .zip(r.share_mk.iter_mut())
            .zip(r.part_ok.iter().zip(&r.part_mk))
        {
            *s = fill_share(p);
            *sm = fill_share(q);
        }
    }
    rows
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the tables

fn at(v: &[f64], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(f64::NAN)
}

fn fnum(x: f64) -> String {
    fmt_g(x, 10)
}

fn sorted_known(v: impl Iterator<Item = f64>) -> Vec<f64> {
    let mut s: Vec<f64> = v.filter(|x| !x.is_nan()).collect();
    s.sort_by(f64::total_cmp);
    s
}

fn share(v: &[f64], bar: f64) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    f64_from_usize(v.iter().filter(|&&x| x > bar).count()) / f64_from_usize(v.len())
}

/// One row of `coins.tsv`: a coin of a book.
#[derive(Clone, Debug)]
pub struct CoinRow {
    pub book: String,
    pub coin: String,
    pub lots: usize,
    pub net: f64,
    pub max_win: f64,
    pub max_loss: f64,
    /// per window: median, max, shares over the `BARS`, the net $ of the lots over 100 %
    pub med: [f64; NW],
    pub max: [f64; NW],
    pub over: [[f64; 3]; NW],
    pub net_over100: [f64; NW],
    pub n_over100: [usize; NW],
    /// the lots over 100 % by their maker fills only, and their net $
    pub n_over100_mk: [usize; NW],
    pub net_over100_mk: [f64; NW],
    /// the lots over 100 % by the fills whose print could trade (`part_ok`) and their net $
    pub n_over100_ok: [usize; NW],
    pub net_over100_ok: [f64; NW],
    /// the net $ scaled to the fillable share, per window (a MODEL, our reading: each lot's net × its share; the measured `net` beside it): by the fills whose print could trade / by the maker fills alone
    pub net_scaled: [f64; NW],
    pub net_scaled_mk: [f64; NW],
    /// the lots closed by the end of the tape (`how` 3): a mark at the last print, not a fill; their count and net $
    pub n_mark: usize,
    pub net_mark: f64,
    pub med_in_fill: f64,
    pub med_out_fill: f64,
    pub mkt_in_fill_med: f64,
    pub mkt_out_fill_med: f64,
    pub all_in_1m_med: f64,
    pub unread: usize,
}

#[must_use]
pub fn coin_row(book: &str, coin: &str, idx: &[usize], lots: &[Lot], rows: &[Row]) -> CoinRow {
    let ls: Vec<&Lot> = idx.iter().filter_map(|&i| lots.get(i)).collect();
    let rs: Vec<&Row> = idx.iter().filter_map(|&i| rows.get(i)).collect();
    let net: f64 = ls.iter().map(|l| l.net_usd).sum();
    let max_win = ls
        .iter()
        .map(|l| l.net_usd)
        .fold(f64::NEG_INFINITY, f64::max);
    let max_loss = ls.iter().map(|l| l.net_usd).fold(f64::INFINITY, f64::min);
    let mut med = [f64::NAN; NW];
    let mut max = [f64::NAN; NW];
    let mut over = [[f64::NAN; 3]; NW];
    let mut net_over100 = [0.0; NW];
    let mut n_over100 = [0usize; NW];
    let mut net_over100_mk = [0.0; NW];
    let mut n_over100_mk = [0usize; NW];
    let mut net_scaled = [0.0; NW];
    let mut net_scaled_mk = [0.0; NW];
    let mut net_over100_ok = [0.0; NW];
    let mut n_over100_ok = [0usize; NW];
    let marks: Vec<f64> = ls
        .iter()
        .filter(|l| l.how == HOW_END_OF_TAPE)
        .map(|l| l.net_usd)
        .collect();
    for w in 0..NW {
        let v = sorted_known(
            rs.iter()
                .map(|r| r.part.get(w).copied().unwrap_or(f64::NAN)),
        );
        if let Some(x) = med.get_mut(w) {
            *x = quantile(&v, 0.5);
        }
        if let Some(x) = max.get_mut(w) {
            *x = v.last().copied().unwrap_or(f64::NAN);
        }
        if let Some(o) = over.get_mut(w) {
            for (x, &b) in o.iter_mut().zip(BARS.iter()) {
                *x = share(&v, b);
            }
        }
        for (l, r) in ls.iter().zip(&rs) {
            if r.part.get(w).is_some_and(|&p| p > 1.0) {
                if let Some(x) = net_over100.get_mut(w) {
                    *x += l.net_usd;
                }
                if let Some(x) = n_over100.get_mut(w) {
                    *x += 1;
                }
            }
            if r.part_mk.get(w).is_some_and(|&p| p > 1.0) {
                if let Some(x) = net_over100_mk.get_mut(w) {
                    *x += l.net_usd;
                }
                if let Some(x) = n_over100_mk.get_mut(w) {
                    *x += 1;
                }
            }
            if r.part_ok.get(w).is_some_and(|&p| p > 1.0) {
                if let Some(x) = net_over100_ok.get_mut(w) {
                    *x += l.net_usd;
                }
                if let Some(x) = n_over100_ok.get_mut(w) {
                    *x += 1;
                }
            }
            if let Some(x) = net_scaled.get_mut(w) {
                *x += l.net_usd * at(&r.share_ok, w);
            }
            if let Some(x) = net_scaled_mk.get_mut(w) {
                *x += l.net_usd * at(&r.share_mk, w);
            }
        }
    }
    let med_of = |f: &dyn Fn(&Row) -> f64| quantile(&sorted_known(rs.iter().map(|r| f(r))), 0.5);
    CoinRow {
        book: book.to_string(),
        coin: coin.to_string(),
        lots: ls.len(),
        net,
        max_win,
        max_loss,
        med,
        max,
        over,
        net_over100,
        n_over100,
        n_over100_mk,
        net_over100_mk,
        n_over100_ok,
        net_over100_ok,
        net_scaled,
        net_scaled_mk,
        n_mark: marks.len(),
        net_mark: marks.iter().sum(),
        med_in_fill: med_of(&|r| at(&r.part_in, 1)),
        med_out_fill: med_of(&|r| at(&r.part_out, 1)),
        mkt_in_fill_med: med_of(&|r| at(&r.mkt_in, 1)),
        mkt_out_fill_med: med_of(&|r| at(&r.mkt_out, 1)),
        all_in_1m_med: med_of(&|r| at(&r.all_in, 2)),
        unread: rs.iter().filter(|r| !r.read).count(),
    }
}

/// The coin rows of every book: per book the focus coins first, then the rest by |net| descending; and the book totals (coin `all`).
fn coin_rows(
    lots: &[Lot],
    rows: &[Row],
    books: &[(String, String)],
    focus: &[String],
) -> Vec<CoinRow> {
    let mut out = Vec::new();
    for (_, book) in books {
        let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        let mut every = Vec::new();
        for (i, l) in lots.iter().enumerate() {
            if &l.book == book {
                by.entry(l.coin.as_str()).or_default().push(i);
                every.push(i);
            }
        }
        let mut cr: Vec<CoinRow> = by
            .iter()
            .map(|(c, idx)| coin_row(book, c, idx, lots, rows))
            .collect();
        cr.sort_by(|a, b| {
            let fa = focus
                .iter()
                .position(|f| f == &a.coin)
                .unwrap_or(usize::MAX);
            let fb = focus
                .iter()
                .position(|f| f == &b.coin)
                .unwrap_or(usize::MAX);
            fa.cmp(&fb).then(b.net.abs().total_cmp(&a.net.abs()))
        });
        out.push(coin_row(book, "all", &every, lots, rows));
        out.extend(cr);
    }
    out
}

fn coins_tsv(cr: &[CoinRow]) -> String {
    let mut s = String::from("book\tcoin\tlots\tnet_usd\tmax_win_usd\tmax_loss_usd");
    for (w, _, _) in WIN {
        let _ = write!(
            s,
            "\tpart_med_{w}\tpart_max_{w}\tshare_gt100_{w}\tshare_gt25_{w}\tshare_gt10_{w}\tn_gt100_{w}\tnet_gt100_{w}\tn_gt100_maker_{w}\tnet_gt100_maker_{w}"
        );
    }
    s.push_str("\tpart_in_fill_med\tpart_out_fill_med\tmkt_in_fill_med_usd\tmkt_out_fill_med_usd\tall_in_1m_med_usd\tunread_lots");
    for (w, _, _) in WIN {
        let _ = write!(s, "\tnet_scaled_{w}\tnet_scaled_maker_{w}");
    }
    s.push_str("\tn_end_of_tape_mark\tnet_end_of_tape_mark");
    for (w, _, _) in WIN {
        let _ = write!(s, "\tn_gt100_valid_{w}\tnet_gt100_valid_{w}");
    }
    s.push('\n');
    for r in cr {
        let _ = write!(
            s,
            "{}\t{}\t{}\t{}\t{}\t{}",
            r.book,
            r.coin,
            r.lots,
            fnum(r.net),
            fnum(r.max_win),
            fnum(r.max_loss)
        );
        for w in 0..NW {
            let [o0, o1, o2] = r.over.get(w).copied().unwrap_or([f64::NAN; 3]);
            let _ = write!(
                s,
                "\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                fnum(at(&r.med, w)),
                fnum(at(&r.max, w)),
                fnum(o0),
                fnum(o1),
                fnum(o2),
                r.n_over100.get(w).copied().unwrap_or(0),
                fnum(at(&r.net_over100, w)),
                r.n_over100_mk.get(w).copied().unwrap_or(0),
                fnum(at(&r.net_over100_mk, w))
            );
        }
        let _ = write!(
            s,
            "\t{}\t{}\t{}\t{}\t{}\t{}",
            fnum(r.med_in_fill),
            fnum(r.med_out_fill),
            fnum(r.mkt_in_fill_med),
            fnum(r.mkt_out_fill_med),
            fnum(r.all_in_1m_med),
            r.unread
        );
        for w in 0..NW {
            let _ = write!(
                s,
                "\t{}\t{}",
                fnum(at(&r.net_scaled, w)),
                fnum(at(&r.net_scaled_mk, w))
            );
        }
        let _ = write!(s, "\t{}\t{}", r.n_mark, fnum(r.net_mark));
        for w in 0..NW {
            let _ = write!(
                s,
                "\t{}\t{}",
                r.n_over100_ok.get(w).copied().unwrap_or(0),
                fnum(at(&r.net_over100_ok, w))
            );
        }
        s.push('\n');
    }
    s
}

/// One row of `fillprint.tsv`: the fills of one kind in a book and coin (`all`) by the class of the print that filled them.
#[derive(Clone, Debug)]
pub struct FpRow {
    pub book: String,
    pub coin: String,
    /// `entry`, or `exit how N maker|taker`
    pub kind: String,
    pub n: usize,
    pub valid: usize,
    pub other: usize,
    pub missing: usize,
    pub unread: usize,
    /// the fills with 0 matching $ in their own millisecond (any price of ours or better)
    pub ms0: usize,
}

/// The fills of every lot by class of fill print: per book, coin (and `all`) and kind.
#[must_use]
pub fn fp_rows(lots: &[Lot], rows: &[Row]) -> Vec<FpRow> {
    let mut m: BTreeMap<(String, String, String), FpRow> = BTreeMap::new();
    for (l, r) in lots.iter().zip(rows) {
        let mut put = |kind: String, fp: Option<FillPrint>, ms: f64| {
            for coin in [l.coin.as_str(), "all"] {
                let e = m
                    .entry((l.book.clone(), coin.to_string(), kind.clone()))
                    .or_insert_with(|| FpRow {
                        book: l.book.clone(),
                        coin: coin.to_string(),
                        kind: kind.clone(),
                        n: 0,
                        valid: 0,
                        other: 0,
                        missing: 0,
                        unread: 0,
                        ms0: 0,
                    });
                e.n += 1;
                match fp {
                    Some(FillPrint::Valid) => e.valid += 1,
                    Some(FillPrint::Other) => e.other += 1,
                    Some(FillPrint::Missing) => e.missing += 1,
                    None => e.unread += 1,
                }
                if ms <= 0.0 {
                    e.ms0 += 1;
                }
            }
        };
        put("entry".to_string(), r.fp_in, at(&r.mkt_in, 0));
        if let Some(maker) = r.exit_maker {
            let role = if maker { "maker" } else { "taker" };
            put(
                format!("exit how {} {role}", l.how),
                r.fp_out,
                at(&r.mkt_out, 0),
            );
        }
    }
    m.into_values().collect()
}

fn fp_tsv(fr: &[FpRow]) -> String {
    let mut s =
        String::from("book\tcoin\tkind\tfills\tvalid\tother\tnone\tunread\tms_zero_matching_usd\n");
    for r in fr {
        let _ = writeln!(
            s,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            r.book, r.coin, r.kind, r.n, r.valid, r.other, r.missing, r.unread, r.ms0
        );
    }
    s
}

/// The calendar month (UTC, `YYYY-MM`) of an epoch ms.
#[must_use]
pub fn month_of(ms: i64) -> String {
    let (y, m, _) = civil_from_days(ms.div_euclid(DAY_MS));
    format!("{y:04}-{m:02}")
}

/// One row of `months.tsv`: a book and coin (`all`) in the calendar month of the entry.
#[derive(Clone, Debug)]
pub struct MonthRow {
    pub month: String,
    pub row: CoinRow,
}

/// The parts by month of every book: `all` and each focus coin, the months that hold a lot of it.
fn month_rows(
    lots: &[Lot],
    rows: &[Row],
    books: &[(String, String)],
    focus: &[String],
) -> Vec<MonthRow> {
    let mut out = Vec::new();
    for (_, book) in books {
        let mut coins: Vec<&str> = vec!["all"];
        coins.extend(focus.iter().map(String::as_str));
        for coin in coins {
            let mine: Vec<usize> = lots
                .iter()
                .enumerate()
                .filter(|(_, l)| &l.book == book && (coin == "all" || l.coin == coin))
                .map(|(i, _)| i)
                .collect();
            let months: BTreeSet<String> = mine
                .iter()
                .filter_map(|&i| lots.get(i))
                .map(|l| month_of(l.t_in))
                .collect();
            for month in months {
                let idx: Vec<usize> = mine
                    .iter()
                    .copied()
                    .filter(|&i| lots.get(i).is_some_and(|l| month_of(l.t_in) == month))
                    .collect();
                out.push(MonthRow {
                    month,
                    row: coin_row(book, coin, &idx, lots, rows),
                });
            }
        }
    }
    out
}

fn months_tsv(mr: &[MonthRow]) -> String {
    let mut s =
        String::from("book\tcoin\tmonth\tlots\tnet_usd\tn_end_of_tape_mark\tnet_end_of_tape_mark");
    for (w, _, _) in WIN.iter().skip(1) {
        let _ = write!(
            s,
            "\tn_gt100_{w}\tnet_gt100_{w}\tn_gt100_valid_{w}\tnet_gt100_valid_{w}\tn_gt100_maker_{w}\tnet_gt100_maker_{w}\tnet_scaled_valid_{w}\tnet_scaled_maker_{w}"
        );
    }
    s.push('\n');
    for m in mr {
        let r = &m.row;
        let _ = write!(
            s,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}",
            r.book,
            r.coin,
            m.month,
            r.lots,
            fnum(r.net),
            r.n_mark,
            fnum(r.net_mark)
        );
        for w in 1..NW {
            let _ = write!(
                s,
                "\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                r.n_over100.get(w).copied().unwrap_or(0),
                fnum(at(&r.net_over100, w)),
                r.n_over100_ok.get(w).copied().unwrap_or(0),
                fnum(at(&r.net_over100_ok, w)),
                r.n_over100_mk.get(w).copied().unwrap_or(0),
                fnum(at(&r.net_over100_mk, w)),
                fnum(at(&r.net_scaled, w)),
                fnum(at(&r.net_scaled_mk, w))
            );
        }
        s.push('\n');
    }
    s
}

fn lots_tsv(lots: &[Lot], rows: &[Row]) -> String {
    let mut s = String::from(
        "book\tcell\tjob\tcoin\tpos\tlot\tsd\thow\texit_role\tt_in_ms\tp_in\tt_out_ms\tp_out\tnet_usd\tusd_in\tusd_out\tread",
    );
    for side in ["in", "out"] {
        for k in ["ours", "mkt", "all", "part"] {
            for (w, _, _) in WIN {
                let _ = write!(s, "\t{k}_{side}_{w}");
            }
        }
    }
    for k in ["part", "part_maker", "part_valid"] {
        for (w, _, _) in WIN {
            let _ = write!(s, "\t{k}_{w}");
        }
    }
    s.push_str("\tfp_in\tfp_out");
    for k in ["share_valid", "share_maker"] {
        for (w, _, _) in WIN {
            let _ = write!(s, "\t{k}_{w}");
        }
    }
    s.push('\n');
    for (l, r) in lots.iter().zip(rows) {
        let role = match r.exit_maker {
            Some(true) => "maker",
            Some(false) => "taker",
            None => "netted",
        };
        let _ = write!(
            s,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            l.book,
            l.cell,
            l.job,
            l.coin,
            l.pos,
            l.lot,
            l.sd,
            l.how,
            role,
            l.t_in,
            fnum(l.p_in),
            l.t_out,
            fnum(l.p_out),
            fnum(l.net_usd),
            fnum(r.usd_in),
            fnum(r.usd_out),
            u8::from(r.read)
        );
        for v in [
            &r.ours_in,
            &r.mkt_in,
            &r.all_in,
            &r.part_in,
            &r.ours_out,
            &r.mkt_out,
            &r.all_out,
            &r.part_out,
            &r.part,
            &r.part_mk,
            &r.part_ok,
        ] {
            for x in v {
                let _ = write!(s, "\t{}", fnum(*x));
            }
        }
        let _ = write!(s, "\t{}\t{}", fp_name(r.fp_in), fp_name(r.fp_out));
        for v in [&r.share_ok, &r.share_mk] {
            for x in v {
                let _ = write!(s, "\t{}", fnum(*x));
            }
        }
        s.push('\n');
    }
    s
}

/// The word of a fill print's class; `-` for an unread window or a netted exit.
fn fp_name(fp: Option<FillPrint>) -> &'static str {
    fp.map_or("-", FillPrint::name)
}

/// `liquidity-lots.tsv`: every lot of every book and coin with what a liquidity bar needs (the turbo-critic's input, owner 21.12: «пусть супер критик перепридумает порог по ликвидности»): the lot, its side and roles,
/// participation at the entry and the exit in the fill second and the minute, the net $, and the coin's traded $ of the UTC day before the entry (known before it; NaN when that day is not in the tape).
fn liquidity_tsv(lots: &[Lot], rows: &[Row], mins: &BTreeMap<String, Minutes>) -> String {
    let mut s = String::from(
        "book\tcoin\tjob\tpos\tlot\tt_in_ms\tutc_date\tside\tlot_usd\tentry_role\thow\texit_role\texit_usd\tnet_usd\tend_of_tape_mark\t\
ours_in_fill\tmkt_in_fill\tpart_in_fill\tours_in_1m\tmkt_in_1m\tpart_in_1m\tours_out_fill\tmkt_out_fill\tpart_out_fill\tours_out_1m\tmkt_out_1m\tpart_out_1m\t\
part_fill\tpart_1m\tpart_maker_fill\tpart_maker_1m\tpart_valid_fill\tpart_valid_1m\tshare_maker_fill\tshare_maker_1m\tfp_in\tfp_out\tprior_day_usd\tprior_day_usd_per_min\n",
    );
    for (l, r) in lots.iter().zip(rows) {
        let day = l.t_in.div_euclid(DAY_MS);
        let (y, mo, d) = civil_from_days(day);
        let prior = mins
            .get(&l.coin)
            .and_then(|m| m.day_usd.get(&(day - 1)))
            .copied()
            .unwrap_or(f64::NAN);
        let role = match r.exit_maker {
            Some(true) => "maker",
            Some(false) => "taker",
            None => "netted",
        };
        let _ = write!(
            s,
            "{}\t{}\t{}\t{}\t{}\t{}\t{y:04}-{mo:02}-{d:02}\t{}\t{}\tmaker\t{}\t{}\t{}\t{}\t{}",
            l.book,
            l.coin,
            l.job,
            l.pos,
            l.lot,
            l.t_in,
            if l.sd > 0 { "long" } else { "short" },
            fnum(r.usd_in),
            l.how,
            role,
            fnum(r.usd_out),
            fnum(l.net_usd),
            u8::from(l.how == HOW_END_OF_TAPE)
        );
        for (a, w) in [
            (&r.ours_in, 1),
            (&r.mkt_in, 1),
            (&r.part_in, 1),
            (&r.ours_in, 2),
            (&r.mkt_in, 2),
            (&r.part_in, 2),
            (&r.ours_out, 1),
            (&r.mkt_out, 1),
            (&r.part_out, 1),
            (&r.ours_out, 2),
            (&r.mkt_out, 2),
            (&r.part_out, 2),
            (&r.part, 1),
            (&r.part, 2),
            (&r.part_mk, 1),
            (&r.part_mk, 2),
            (&r.part_ok, 1),
            (&r.part_ok, 2),
            (&r.share_mk, 1),
            (&r.share_mk, 2),
        ] {
            let _ = write!(s, "\t{}", fnum(at(a, w)));
        }
        let _ = writeln!(
            s,
            "\t{}\t{}\t{}\t{}",
            fp_name(r.fp_in),
            fp_name(r.fp_out),
            fnum(prior),
            fnum(prior / f64_from_usize(MINUTES))
        );
    }
    s
}

/// One row of `minutes.tsv`.
#[derive(Clone, Debug)]
pub struct MinRow {
    pub coin: String,
    pub days: usize,
    pub days_read: usize,
    pub med: f64,
    pub p25: f64,
    pub p75: f64,
    pub mean: f64,
    pub zero_share: f64,
    pub lot_usd: f64,
    /// the median of ours $ in the entry's fill window (the lots of every book)
    pub ours_in_fill_med: f64,
    pub lots: usize,
}

fn min_rows(
    lots: &[Lot],
    rows: &[Row],
    mins: &BTreeMap<String, Minutes>,
    lot_usd: f64,
) -> Vec<MinRow> {
    mins.iter()
        .map(|(c, m)| {
            let v = sorted_known(m.per_min.iter().copied());
            let mine: Vec<usize> = lots
                .iter()
                .enumerate()
                .filter(|(_, l)| &l.coin == c)
                .map(|(i, _)| i)
                .collect();
            let oi = sorted_known(
                mine.iter()
                    .filter_map(|&i| rows.get(i))
                    .map(|r| r.ours_in.get(1).copied().unwrap_or(f64::NAN)),
            );
            MinRow {
                coin: c.clone(),
                days: m.days,
                days_read: m.days_read,
                med: quantile(&v, 0.5),
                p25: quantile(&v, 0.25),
                p75: quantile(&v, 0.75),
                mean: if v.is_empty() {
                    f64::NAN
                } else {
                    v.iter().sum::<f64>() / f64_from_usize(v.len())
                },
                zero_share: if v.is_empty() {
                    f64::NAN
                } else {
                    f64_from_usize(v.iter().filter(|&&x| x <= 0.0).count())
                        / f64_from_usize(v.len())
                },
                lot_usd,
                ours_in_fill_med: quantile(&oi, 0.5),
                lots: mine.len(),
            }
        })
        .collect()
}

fn minutes_tsv(mr: &[MinRow]) -> String {
    let mut s = String::from("coin\tlots_all_books\ttrade_days\tdays_read\tusd_per_min_med\tusd_per_min_p25\tusd_per_min_p75\tusd_per_min_mean\tzero_min_share\tlot_usd\tours_in_fill_med_usd\n");
    for r in mr {
        let _ = writeln!(
            s,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            r.coin,
            r.lots,
            r.days,
            r.days_read,
            fnum(r.med),
            fnum(r.p25),
            fnum(r.p75),
            fnum(r.mean),
            fnum(r.zero_share),
            fnum(r.lot_usd),
            fnum(r.ours_in_fill_med)
        );
    }
    s
}

fn pct(x: f64) -> String {
    if x.is_nan() {
        "–".to_string()
    } else if x.is_infinite() {
        "inf".to_string()
    } else if x >= 10.0 {
        format!("{:.0} %", x * 100.0)
    } else {
        format!("{:.1} %", x * 100.0)
    }
}

fn usd(x: f64) -> String {
    if x.is_nan() {
        "–".to_string()
    } else {
        format!("{x:.0}")
    }
}

/// What `tables.md` is made of.
#[derive(Clone, Copy)]
struct Tables<'a> {
    lots: &'a [Lot],
    rows: &'a [Row],
    cr: &'a [CoinRow],
    mr: &'a [MinRow],
    fr: &'a [FpRow],
    mo: &'a [MonthRow],
    books: &'a [(String, String)],
    focus: &'a [String],
    top: usize,
}

#[allow(clippy::too_many_lines)]
fn tables_md(t: &Tables) -> String {
    let Tables {
        lots,
        rows,
        cr,
        mr,
        fr,
        mo,
        books,
        focus,
        top,
    } = *t;
    let mut s = String::new();
    let head = "| book | coin | lots | net $ | max win $ | max loss $ | fill: median | fill: max | fill > 100 % | > 25 % | > 10 % | fill > 100 % by maker fills | 1m: median | 1m > 100 % | 5m: median | 5m > 100 % | net scaled to the fillable share, fill s (model, maker fills) | same, 1m (model) |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n";
    let line = |s: &mut String, r: &CoinRow| {
        let [f0, f1, f2] = r.over.get(1).copied().unwrap_or([f64::NAN; 3]);
        let [m1, _, _] = r.over.get(2).copied().unwrap_or([f64::NAN; 3]);
        let [m5, _, _] = r.over.get(3).copied().unwrap_or([f64::NAN; 3]);
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            r.book,
            r.coin,
            r.lots,
            usd(r.net),
            usd(r.max_win),
            usd(r.max_loss),
            pct(at(&r.med, 1)),
            pct(at(&r.max, 1)),
            pct(f0),
            pct(f1),
            pct(f2),
            pct(if r.lots > 0 {
                f64_from_usize(r.n_over100_mk.get(1).copied().unwrap_or(0)) / f64_from_usize(r.lots)
            } else {
                f64::NAN
            }),
            pct(at(&r.med, 2)),
            pct(m1),
            pct(at(&r.med, 3)),
            pct(m5),
            usd(at(&r.net_scaled_mk, 1)),
            usd(at(&r.net_scaled_mk, 2)),
        );
    };
    s.push_str("## The focus coins in every book (participation = ours / market $ at our side and price or better)\n\n");
    s.push_str(head);
    for f in focus {
        for r in cr.iter().filter(|r| &r.coin == f) {
            line(&mut s, r);
        }
    }
    for (_, book) in books {
        let _ = writeln!(
            s,
            "\n## Book `{book}`: the focus coins, then the {top} coins with the largest |net|\n"
        );
        s.push_str(head);
        let mine: Vec<&CoinRow> = cr.iter().filter(|r| &r.book == book).collect();
        for r in mine.iter().filter(|r| r.coin == "all") {
            line(&mut s, r);
        }
        for r in mine.iter().filter(|r| focus.contains(&r.coin)) {
            line(&mut s, r);
        }
        for r in mine
            .iter()
            .filter(|r| r.coin != "all" && !focus.contains(&r.coin))
            .take(top)
        {
            line(&mut s, r);
        }
    }
    s.push_str("\n## Per book (no sum over the books: they are alternatives): the lots over 100 % of the market $ at our side and price or better, their net $ and their share of the book's net. `all` = every fill, a taker exit priced at the other side's print included (its depth at that price is 0 by construction); `valid` = the entry, a maker exit and a taker exit whose print could trade; `maker` = the entry and a maker exit alone (the hard part). 5 min: `coins.tsv`\n\n");
    s.push_str("| book | lots | net $ | end-of-tape marks (`how` 3, a mark, not a fill): lots | their net $ |");
    for (w, _, _) in WIN.iter().skip(1).take(2) {
        let _ = write!(
            s,
            " {w} > 100 % all: lots | their net $ | share of book net | valid: lots | their net $ | share of book net | maker: lots | their net $ | share of book net |"
        );
    }
    s.push_str(" unread lots |\n|---|---|---|---|---|");
    for _ in 1..3 {
        s.push_str("---|---|---|---|---|---|---|---|---|");
    }
    s.push_str("---|\n");
    for r in cr.iter().filter(|r| r.coin == "all") {
        let _ = write!(
            s,
            "| {} | {} | {} | {} | {} |",
            r.book,
            r.lots,
            usd(r.net),
            r.n_mark,
            usd(r.net_mark)
        );
        for w in 1..3 {
            let _ = write!(
                s,
                " {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                r.n_over100.get(w).copied().unwrap_or(0),
                usd(at(&r.net_over100, w)),
                pct(at(&r.net_over100, w) / r.net),
                r.n_over100_ok.get(w).copied().unwrap_or(0),
                usd(at(&r.net_over100_ok, w)),
                pct(at(&r.net_over100_ok, w) / r.net),
                r.n_over100_mk.get(w).copied().unwrap_or(0),
                usd(at(&r.net_over100_mk, w)),
                pct(at(&r.net_over100_mk, w) / r.net)
            );
        }
        let _ = writeln!(s, " {} |", r.unread);
    }
    s.push_str("\n## What filled each fill: the class of the print at the fill's millisecond and price (`valid` = a print of an aggressor that could trade against our order, at our price or through it for a resting order, at exactly our price for a taker exit; `other` = only the other side printed there: a taker exit so priced is at the other side's quote, a resting order so filled had to wait; `none` = no such print); `0 matching $` = no matching print at our price or better in the fill's own millisecond\n\n| book | coin | kind | fills | valid | other | none | other % | 0 matching $ in the ms |\n|---|---|---|---|---|---|---|---|---|\n");
    for (_, book) in books {
        for coin in std::iter::once(&"all".to_string()).chain(focus.iter()) {
            for x in fr.iter().filter(|x| &x.book == book && &x.coin == coin) {
                let _ = writeln!(
                    s,
                    "| {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                    x.book,
                    x.coin,
                    x.kind,
                    x.n,
                    x.valid,
                    x.other,
                    x.missing,
                    pct(f64_from_usize(x.other) / f64_from_usize(x.n)),
                    x.ms0
                );
            }
        }
    }
    s.push_str("\n## Parts by calendar month of the entry (UTC): counts and sums, no averages; `maker` = by the maker fills alone; scaled = the net × the fillable share (model; maker fills; the valid-print variant: `months.tsv`)\n\n| book | coin | month | lots | net $ | marks (`how` 3): lots | net $ | fill s > 100 % maker: lots | their net $ | scaled net, fill s (model) | 1m > 100 % maker: lots | their net $ | scaled net, 1m (model) |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for m in mo {
        let r = &m.row;
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            r.book,
            r.coin,
            m.month,
            r.lots,
            usd(r.net),
            r.n_mark,
            usd(r.net_mark),
            r.n_over100_mk.get(1).copied().unwrap_or(0),
            usd(at(&r.net_over100_mk, 1)),
            usd(at(&r.net_scaled_mk, 1)),
            r.n_over100_mk.get(2).copied().unwrap_or(0),
            usd(at(&r.net_over100_mk, 2)),
            usd(at(&r.net_scaled_mk, 2))
        );
    }
    s.push_str("\n## The biggest win and the biggest loss lot of the focus coins in every book: our $ and the market's $ (our side, our price or better); an exit `3` is the end of the tape: a mark at the last print, not a fill\n\n| book | coin | lot (job / pos / lot) | net $ | exit | our entry $ in the fill s (all our lots) | market $ fill s | market $ 1m | all prints $ 1m | our exit $ in the fill s | market $ fill s | market $ 1m | all prints $ 1m | participation fill / 1m | print class entry / exit |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for f in focus {
        for (_, book) in books {
            let mine: Vec<usize> = lots
                .iter()
                .enumerate()
                .filter(|(_, l)| &l.coin == f && &l.book == book)
                .map(|(i, _)| i)
                .collect();
            let net = |i: &usize| lots.get(*i).map_or(f64::NAN, |l| l.net_usd);
            let hi = mine
                .iter()
                .copied()
                .max_by(|a, b| net(a).total_cmp(&net(b)));
            let lo = mine
                .iter()
                .copied()
                .min_by(|a, b| net(a).total_cmp(&net(b)));
            for i in [hi, lo].into_iter().flatten() {
                let (Some(l), Some(r)) = (lots.get(i), rows.get(i)) else {
                    continue;
                };
                let role = match r.exit_maker {
                    Some(true) => "maker",
                    Some(false) => "taker",
                    None => "netted",
                };
                let mark = if l.how == HOW_END_OF_TAPE {
                    " (mark)"
                } else {
                    ""
                };
                let _ = writeln!(
                    s,
                    "| {} | {} | {} / {} / {} | {} | {} {}{} | {} | {} | {} | {} | {} | {} | {} | {} | {} / {} | {} / {} |",
                    l.book,
                    l.coin,
                    l.job,
                    l.pos,
                    l.lot,
                    usd(l.net_usd),
                    l.how,
                    role,
                    mark,
                    usd(at(&r.ours_in, 1)),
                    usd(at(&r.mkt_in, 1)),
                    usd(at(&r.mkt_in, 2)),
                    usd(at(&r.all_in, 2)),
                    usd(at(&r.ours_out, 1)),
                    usd(at(&r.mkt_out, 1)),
                    usd(at(&r.mkt_out, 2)),
                    usd(at(&r.all_out, 2)),
                    pct(at(&r.part, 1)),
                    pct(at(&r.part, 2)),
                    fp_name(r.fp_in),
                    fp_name(r.fp_out)
                );
            }
        }
    }
    s.push_str("\n## «какой там объём»: traded $ per clock minute on the coin's trade days (all prints) vs our lot\n\n| coin | lots (4 books) | trade days | median $ / min | p25 | p75 | mean | minutes with no print | our lot $ | our median entry $ in the fill window |\n|---|---|---|---|---|---|---|---|---|---|\n");
    for f in focus {
        for r in mr.iter().filter(|r| &r.coin == f) {
            let _ = writeln!(
                s,
                "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                r.coin,
                r.lots,
                r.days_read,
                usd(r.med),
                usd(r.p25),
                usd(r.p75),
                usd(r.mean),
                pct(r.zero_share),
                usd(r.lot_usd),
                usd(r.ours_in_fill_med)
            );
        }
    }
    s
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the run

/// What the run reads.
pub struct Args {
    pub fills: PathBuf,
    pub root: PathBuf,
    pub out: PathBuf,
    /// cell -> book name, in the order of the tables
    pub books: Vec<(String, String)>,
    /// our lot's notional, $
    pub lot_usd: f64,
    pub focus: Vec<String>,
    /// the coins with the largest |net| per book in `tables.md`
    pub top: usize,
    pub threads: usize,
}

/// What the run counted.
pub struct Summary {
    pub lots: usize,
    pub events: usize,
    pub netted: usize,
    pub unread: usize,
    /// lots whose `net_usd` is not `lot_usd × net_bps / 1e4`
    pub notional_mismatch: usize,
    pub coins: usize,
}

/// `0:off,1001:stop` -> pairs.
pub fn parse_books(s: &str) -> Result<Vec<(String, String)>> {
    s.split(',')
        .filter(|x| !x.is_empty())
        .map(|x| {
            x.split_once(':')
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .ok_or_else(|| anyhow!("books: `{x}` is not cell:name"))
        })
        .collect()
}

pub fn run(a: &Args) -> Result<Summary> {
    let lots = read_fills(&a.fills, &a.books)?;
    if lots.is_empty() {
        bail!("{}: no lots of the books", a.fills.display());
    }
    let notional_mismatch = lots
        .iter()
        .filter(|l| {
            (l.net_usd - a.lot_usd * l.net_bps / 1e4).abs() > 1e-6 * l.net_usd.abs().max(1.0)
        })
        .count();
    let last = lots.iter().map(|l| l.t_out.max(l.t_in)).max().unwrap_or(0);
    extend_last_day_to_month(last + SPAN.1 + 1);
    let evs = events(&lots, a.lot_usd);
    let mut gm: BTreeMap<(&str, &str, bool, bool), Vec<usize>> = BTreeMap::new();
    for (i, e) in evs.iter().enumerate() {
        if let Some(l) = lots.get(e.lot) {
            gm.entry((l.book.as_str(), l.coin.as_str(), e.buy, e.maker))
                .or_default()
                .push(i);
        }
    }
    let groups: Vec<Vec<usize>> = gm.into_values().collect();
    let ours_v = ours(&evs, &groups);
    let (mk, mins) = measure(&lots, &evs, &a.root, a.threads)?;
    let rows = rows_of(&lots, &evs, &mk, &ours_v);
    std::fs::create_dir_all(&a.out)?;
    std::fs::write(a.out.join("lots.tsv"), lots_tsv(&lots, &rows))?;
    let cr = coin_rows(&lots, &rows, &a.books, &a.focus);
    std::fs::write(a.out.join("coins.tsv"), coins_tsv(&cr))?;
    let mr = min_rows(&lots, &rows, &mins, a.lot_usd);
    std::fs::write(a.out.join("minutes.tsv"), minutes_tsv(&mr))?;
    let fr = fp_rows(&lots, &rows);
    std::fs::write(a.out.join("fillprint.tsv"), fp_tsv(&fr))?;
    let mo = month_rows(&lots, &rows, &a.books, &a.focus);
    std::fs::write(a.out.join("months.tsv"), months_tsv(&mo))?;
    std::fs::write(
        a.out.join("liquidity-lots.tsv"),
        liquidity_tsv(&lots, &rows, &mins),
    )?;
    std::fs::write(
        a.out.join("tables.md"),
        tables_md(&Tables {
            lots: &lots,
            rows: &rows,
            cr: &cr,
            mr: &mr,
            fr: &fr,
            mo: &mo,
            books: &a.books,
            focus: &a.focus,
            top: a.top,
        }),
    )?;
    let s = Summary {
        lots: lots.len(),
        events: evs.len(),
        netted: lots.iter().filter(|l| exit_role(l.how).is_none()).count(),
        unread: rows.iter().filter(|r| !r.read).count(),
        notional_mismatch,
        coins: mins.len(),
    };
    std::fs::write(
        a.out.join("summary.json"),
        format!(
            "{{\"lots\":{},\"events\":{},\"netted_exits\":{},\"lots_with_unread_window\":{},\"notional_mismatch\":{},\"coins\":{},\"lot_usd\":{}}}\n",
            s.lots,
            s.events,
            s.netted,
            s.unread,
            s.notional_mismatch,
            s.coins,
            fnum(a.lot_usd)
        ),
    )?;
    Ok(s)
}
