//! `book passport` (TK-1125, PS-1529: H-517, H-521, H-525 and the labels, BLIND): who holds the coin, what stands behind the extreme and
//! how the coin's blows end, one value a lot and a mark, all known at the send of the order (its arrival less the 4 ms flight). No R, no $
//! and no exit price of a lot is read, joined or printed; `memory` alone is made of the coin's earlier closed lots. The tables are in
//! `passport_tables.rs`.
//!
//! Owner: «если кто то сильно разгружается или сильно загружается, как на power, то лучше не лезть? я бы хотел происследовать феномен
//! power. Очевидно у монеты собственный характер.»

use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

#[path = "passport_reading.rs"]
mod reading;
#[path = "passport_tables.rs"]
mod tables;
#[cfg(test)]
pub(crate) use reading::{held, Point};
#[cfg(test)]
pub(crate) use tables::{between_share, day_ranks, rank_corr};

use super::short::over_tape;
use super::{float, load_based, num, step_before, Lot, Table, FINE, GRIDS};
use crate::breakout::feat::pdcompat::{date_str, parse_datetime_ms, parse_f64};
use crate::breakout::feat::trades::Csv;
use crate::wickentry::book::fetch::{Client, Fetched};
use crate::wickentry::book::hour;
use crate::wickentry::book::store::{self, LevelAsk};
use crate::wickentry::book::tsv;
use crate::wickentry::openint::{lag_of, marks_of, Marks};
use crate::wickentry::tape::CoinTape;
use crate::wickentry::whoblow;
use crate::wickwalk::num::f64_from_i64;

const CELL: u32 = 1700;
/// The cell's order flight, `bf=4`: the send is the arrival less it.
const FLIGHT_MS: i64 = 4;
const DAY_MS: i64 = 86_400_000;
const HOUR_MS: i64 = 3_600_000;
/// The look back of `load`, `crowd`, `return` and `stranger`.
pub(crate) const BACK_MS: i64 = 14 * DAY_MS;
/// A metrics snapshot is taken only when at least this old at the send.
pub(crate) const PUBLISHED_MS: i64 = 600_000;
const HAND_BACK_MS: i64 = 3 * DAY_MS;
const BLOW_MS: i64 = 1_000;
const STORM_MS: i64 = 60_000;
/// `return`: what a blow gives back is read this long after it.
pub(crate) const BACK_AFTER_MS: i64 = 10_000;
/// `return` and `stranger` need this many earlier blows.
const EARLIER_MIN: usize = 5;
/// `behind`: a stop further from the best price than this is past the stored book.
const FAR_STOP: f64 = 0.10;
/// Days after 18 December stay closed.
const CLOSED_FROM_MS: i64 = 20_806 * DAY_MS;
/// `heal` is read this long after a blow at most.
const HEAL_CAP_MS: i64 = 60_000;
const HEAL_AT: [i64; 18] = [
    50, 100, 200, 300, 500, 750, 1_000, 1_500, 2_000, 3_000, 5_000, 7_500, 10_000, 15_000, 20_000,
    30_000, 45_000, 60_000,
];
/// Depth bands of the book: within 1 % and within 2 % (`BANDS_PCT`).
const WITHIN_1: usize = 6;
const WITHIN_2: usize = 8;
pub(crate) const MARKS: [&str; 11] = [
    "load", "behind", "return", "stranger", "crowd", "memory", "storm", "hand", "age", "heal",
    "unload",
];
const LOAD: usize = 0;
const BEHIND: usize = 1;
const RETURN: usize = 2;
const STRANGER: usize = 3;
const CROWD: usize = 4;
const MEMORY: usize = 5;
const STORM: usize = 6;
const HAND: usize = 7;
const AGE: usize = 8;
const HEAL: usize = 9;
const UNLOAD: usize = 10;

pub struct Args {
    pub runs: Vec<PathBuf>,
    pub walk: PathBuf,
    pub days: PathBuf,
    /// directories of the daily `metrics` zips, the first that holds a file wins
    pub metrics: Vec<PathBuf>,
    /// directories of the daily 1-minute mark price zips
    pub mark_price: Vec<PathBuf>,
    pub store: PathBuf,
    /// every blow of 2.5 % in 1 s of every contract (`new-highs/run/wide.tsv`)
    pub blows: PathBuf,
    /// every blow of 2.5 % in up to 5 s (`blow-elsewhere/blows.tsv`), for `return`
    pub slow_blows: PathBuf,
    /// the tape marks of the blows of `blows` (`who-blow/marks25.tsv`), for `stranger` and `hand`
    pub who: PathBuf,
    /// `{"SYM": onboard ms}`
    pub ages: PathBuf,
    pub tape: PathBuf,
    pub out: PathBuf,
    pub threads: usize,
    /// the R step: the three tests of the registered page and the rows beside them
    pub read_r: bool,
}

/// One snapshot of the metrics at its own moment.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Snap {
    pub t: i64,
    pub oi: f64,
    pub usd: f64,
    /// accounts long over short
    pub ratio: f64,
}

/// One mark of one lot: the value, the latest time a source of it carries, and the inputs as text.
#[derive(Clone, Debug, Default)]
pub(crate) struct Value {
    pub v: Option<f64>,
    pub seen: i64,
    pub how: String,
}

fn value(v: Option<f64>, seen: i64, how: String) -> Value {
    Value {
        v: v.filter(|x| x.is_finite()),
        seen,
        how,
    }
}

/// The snapshots of `[send - back, send]`.
fn back_from(s: &[Snap], send: i64, back: i64) -> &[Snap] {
    let a = s.partition_point(|x| x.t < send - back);
    let b = s.partition_point(|x| x.t <= send);
    s.get(a..b).unwrap_or(&[])
}

/// What the open interest of the 14 days before says (snapshots at least 10 minutes old).
#[derive(Clone, Debug, Default)]
pub(crate) struct Loading {
    /// the last open interest over the lowest, and over the highest
    pub load: Value,
    pub unload: Value,
    /// the blow goes the way the price went since the low
    pub with: Option<bool>,
    /// the blow goes the way of the price over the whole window
    pub alone: Option<bool>,
    /// the price now over the price at the low, less 1
    pub rise: Option<f64>,
}

/// `dir`: the blow's, +1 up.
pub(crate) fn load_of(s: &[Snap], send: i64, dir: f64) -> Loading {
    let w = back_from(s, send - PUBLISHED_MS, BACK_MS - PUBLISHED_MS);
    let price = |x: &Snap| x.usd / x.oi;
    let has = || w.iter().filter(|x| x.oi > 0.0);
    let (Some(first), Some(last), Some(low), Some(high)) = (
        w.first(),
        w.last(),
        has().min_by(|a, b| a.oi.total_cmp(&b.oi)),
        has().max_by(|a, b| a.oi.total_cmp(&b.oi)),
    ) else {
        return Loading::default();
    };
    let how = format!(
        "oi_last={} at {}; oi_low={} at {}; price first {:.8} low {:.8} last {:.8}; blow {dir}",
        last.oi,
        last.t,
        low.oi,
        low.t,
        price(first),
        price(low),
        price(last)
    );
    Loading {
        load: value(Some(last.oi / low.oi), last.t, how),
        unload: value(
            Some(last.oi / high.oi),
            last.t,
            format!(
                "oi_last={} at {}; oi_high={} at {}",
                last.oi, last.t, high.oi, high.t
            ),
        ),
        with: Some((price(last) - price(low)) * dir > 0.0),
        alone: Some((price(last) - price(first)) * dir > 0.0),
        rise: Some(price(last) / price(low) - 1.0),
    }
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let hi = *v.get(n / 2)?;
    let lo = *v.get(n.checked_sub(1)? / 2)?;
    Some(f64::midpoint(lo, hi))
}

/// `-dir * ln(last ratio / its 14-day median)`: above 0 = the blow runs against the side the crowd leans to more than usual.
pub(crate) fn crowd_of(s: &[Snap], send: i64, dir: f64) -> Value {
    let w: Vec<&Snap> = back_from(s, send - PUBLISHED_MS, BACK_MS - PUBLISHED_MS)
        .iter()
        .filter(|x| x.ratio > 0.0)
        .collect();
    let (Some(last), Some(mid)) = (w.last(), median(w.iter().map(|x| x.ratio).collect())) else {
        return value(None, 0, String::new());
    };
    value(
        Some(-dir * (last.ratio / mid).ln()),
        last.t,
        format!(
            "ratio_last={} at {}; median14={mid}; blow {dir}",
            last.ratio, last.t
        ),
    )
}

/// The mean R of the coin's lots closed before the send, 3 and more. `closed` = (exit time, R).
pub(crate) fn memory_of(closed: &[(i64, f64)], send: i64) -> Value {
    let before: Vec<&(i64, f64)> = closed.iter().filter(|x| x.0 < send).collect();
    let seen = before.iter().map(|x| x.0).max().unwrap_or(0);
    if before.len() < 3 {
        return value(None, seen, format!("closed_before={}", before.len()));
    }
    let mean = before.iter().map(|x| x.1).sum::<f64>() / float(before.len());
    value(
        Some(mean),
        seen,
        format!("closed_before={}; last_exit={seen}", before.len()),
    )
}

/// One blow of the list.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Blow {
    pub t: i64,
    /// +1 up, -1 down
    pub dir: f64,
}

/// Other contracts with a blow in the 60 s before the send. `all` = (time, contract) sorted by time.
pub(crate) fn storm_of(all: &[(i64, &str)], own: &str, send: i64) -> Value {
    let a = all.partition_point(|x| x.0 < send - STORM_MS);
    let b = all.partition_point(|x| x.0 < send);
    let w = all.get(a..b).unwrap_or(&[]);
    let others: BTreeSet<&str> = w.iter().map(|x| x.1).filter(|&c| c != own).collect();
    let seen = w.iter().map(|x| x.0).max().unwrap_or(send - STORM_MS);
    value(
        Some(float(others.len())),
        seen,
        format!(
            "others={}",
            others.iter().take(8).copied().collect::<Vec<_>>().join(",")
        ),
    )
}

/// The share of the current blow's order sizes that were seen in the earlier blows' orders.
pub(crate) fn hand_of(current: &[i64], earlier: &BTreeSet<i64>) -> Option<f64> {
    if current.is_empty() || earlier.is_empty() {
        return None;
    }
    let seen = current.iter().filter(|q| earlier.contains(q)).count();
    Some(float(seen) / float(current.len()))
}

/// The first of the sampled moments after the blow at which the eaten side within 1 % is back to half of what stood before it; the cap
/// when it never was. `after` = (ms after the blow, $ within 1 %).
pub(crate) fn heal_of(before: f64, after: &[(i64, f64)]) -> Option<i64> {
    if before <= 0.0 || after.is_empty() {
        return None;
    }
    Some(
        after
            .iter()
            .find(|x| x.1 >= 0.5 * before)
            .map_or(HEAL_CAP_MS, |x| x.0),
    )
}

/// `(ms, quantity, $)` prints of one side, in time order: the quantity of every ms in 1e-4 of the coin.
pub(crate) fn order_sizes(prints: &[(i64, f64, f64)]) -> Vec<i64> {
    prints
        .chunk_by(|a, b| a.0 == b.0)
        .map(|c| {
            #[allow(clippy::cast_possible_truncation)]
            let q = (c.iter().map(|x| x.1).sum::<f64>() * 1e4).round() as i64;
            q
        })
        .collect()
}

/// What a blow gives back within 10 s: with `dir` +1 up, the extreme is the furthest print of the 10 s from the blow's moment on, the
/// answer the furthest print back after it, as a share of the way from `ref_price` to the extreme. `p` = the prints of those 10 s.
pub(crate) fn give_back(p: &[f64], ref_price: f64, dir: f64) -> Option<f64> {
    let (at, top) = p.iter().map(|&x| x * dir).enumerate().fold(
        None,
        |best: Option<(usize, f64)>, (i, x)| match best {
            Some(b) if b.1 >= x => Some(b),
            _ => Some((i, x)),
        },
    )?;
    let way = top - ref_price * dir;
    let low = p.get(at..)?.iter().map(|&x| x * dir).fold(top, f64::min);
    (way > 0.0).then(|| (top - low) / way)
}

/// One stored blow and what it gave back.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Gave {
    pub t: i64,
    pub share: f64,
}

/// The shares of the blows of the 14 days before `t` whose 10 s ended before it; `v` sorted by time.
pub(crate) fn ended_before(v: &[Gave], t: i64) -> &[Gave] {
    let a = v.partition_point(|x| x.t < t - BACK_MS);
    let b = v.partition_point(|x| x.t + BACK_AFTER_MS < t);
    v.get(a..b).unwrap_or(&[])
}

/// The tape marks of one blow (`who-blow`).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Who {
    pub t0: i64,
    pub sd: i64,
    pub t_e: i64,
    /// share of the way made in the largest millisecond
    pub one: f64,
    /// milliseconds with own prints
    pub orders: f64,
}

/// The distance of `x` from the median of `past` in units of their median absolute deviation; `None` without a spread.
pub(crate) fn distance(x: f64, past: &[f64]) -> Option<f64> {
    let mid = median(past.to_vec())?;
    let spread = median(past.iter().map(|v| (v - mid).abs()).collect())?;
    (spread > 0.0).then(|| (x - mid).abs() / spread)
}

/// The mean of the two distances of a blow (share in one ms, log of its orders) from the coin's blows of the 14 days before that ended
/// before the send.
fn stranger_of(history: &[Who], now: &whoblow::Marks, t0: i64, send: i64) -> Value {
    let past: Vec<&Who> = history
        .iter()
        .filter(|w| w.t0 >= t0 - BACK_MS && w.t0 < t0 - STORM_MS && w.t_e < send)
        .collect();
    let seen = past
        .iter()
        .map(|w| w.t_e)
        .chain([now.t_e])
        .max()
        .unwrap_or(0);
    if now.status != "ok" || past.len() < EARLIER_MIN {
        return value(None, seen, format!("earlier={}", past.len()));
    }
    let ones: Vec<f64> = past.iter().map(|w| w.one).collect();
    let logs: Vec<f64> = past.iter().map(|w| w.orders.max(1.0).ln()).collect();
    let a = distance(now.one, &ones);
    let b = distance(float(now.orders.max(1)).ln(), &logs);
    let both: Vec<f64> = [a, b].into_iter().flatten().collect();
    let v = (!both.is_empty()).then(|| both.iter().sum::<f64>() / float(both.len()));
    value(
        v,
        seen,
        format!(
            "one={:.3} median14={:.3} distance={a:?}; orders={} median14={:.0} distance={b:?}; earlier={}",
            now.one,
            median(ones).unwrap_or(f64::NAN),
            now.orders,
            median(logs).unwrap_or(f64::NAN).exp(),
            past.len()
        ),
    )
}

struct Ctx<'a> {
    /// coin -> the tape marks of its blows, by time
    who: HashMap<String, Vec<Who>>,
    /// coin -> what its stored blows gave back, by time
    gave: HashMap<String, Vec<Gave>>,
    /// coin -> snapshots sorted by moment
    snaps: HashMap<String, Vec<Snap>>,
    /// every blow by time
    all: Vec<(i64, &'a str)>,
    /// (coin) -> (blow time, heal ms) sorted by time
    heals: HashMap<String, Vec<(i64, i64)>>,
    ages: HashMap<String, i64>,
}

struct One<'a> {
    lot: &'a Lot,
    send: i64,
    r_pct: f64,
    book: AtSend,
}

/// What the book before the send says for one lot.
#[derive(Clone, Copy, Debug, Default)]
struct AtSend {
    behind: Option<Behind>,
    /// $ within 2 % of the side the blow eats
    depth: Option<f64>,
}

#[derive(Clone, Debug, Default)]
struct Seen {
    values: Vec<Value>,
    /// what the tape reader of the blow said
    tape_status: &'static str,
    with: Option<bool>,
    /// the blow goes the way of the price over the whole 14 days
    alone: Option<bool>,
    /// the price over that of the open interest's low, less 1
    rise: Option<f64>,
    /// $ within 2 % of the side the blow eats, at the send
    depth: Option<f64>,
    /// the stop lies past the 10 % the stored book holds
    far: bool,
    book_age: Option<i64>,
}

fn books_at(store: &Path, coin: &str, moments: &[i64]) -> Result<Vec<Option<super::super::Book>>> {
    let mut out = vec![None; moments.len()];
    let mut by: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for (i, &t) in moments.iter().enumerate() {
        by.entry(t.div_euclid(HOUR_MS)).or_default().push(i);
    }
    for (hour, ix) in by {
        let path = store::path(store, coin, hour)?;
        if !path.exists() {
            continue;
        }
        let stored = store::Stored::open(&path)?;
        let asked: Vec<(usize, i64)> = ix
            .iter()
            .filter_map(|&i| moments.get(i).map(|&t| (i, t)))
            .filter(|&(_, t)| store::covered(&stored.cover, t))
            .collect();
        let mut q: Vec<i64> = asked.iter().map(|x| x.1).collect();
        q.sort_unstable();
        q.dedup();
        let answers = stored.answer(&q)?;
        for (i, t) in asked {
            if let (Ok(k), Some(slot)) = (q.binary_search(&t), out.get_mut(i)) {
                *slot = answers.get(k).and_then(|a| a.book);
            }
        }
    }
    Ok(out)
}

/// The book before the send as the stop sees it: the $ standing between the extreme and the stop, whether the stop is past the book's
/// 10 %, and the book's age.
#[derive(Clone, Copy, Debug)]
struct Behind {
    usd: f64,
    stop: f64,
    at: i64,
    far: bool,
    age: i64,
}

fn at_send(stored: &store::Stored, x: &One) -> Result<AtSend> {
    let l = x.lot;
    let at = x.send - 1;
    let Some(book) = stored.answer(&[at])?.first().and_then(|a| a.book) else {
        return Ok(AtSend::default());
    };
    // a short's stop lies over its entry and buys from the asks; a long's under it and sells into the bids
    let bid = l.sd > 0;
    let depth = Some(if bid {
        book.b[WITHIN_2]
    } else {
        book.a[WITHIN_2]
    });
    let stop = l.p_in * (1.0 - f64::from(l.sd) * x.r_pct / 100.0);
    let best = if bid { book.bid } else { book.ask };
    let far = (stop / best - 1.0).abs() > FAR_STOP;
    let inside = l.extreme * (1.0 + f64::from(l.sd) * 1e-9);
    let ask = |price: f64| LevelAsk { t: at, price, bid };
    let a = stored.bound_usd(&[ask(inside)])?;
    let b = stored.bound_usd(&[ask(stop)])?;
    let usd = match (a.first().copied(), b.first().copied()) {
        (Some(Some(to_e)), Some(Some(to_s))) => (to_s - to_e).max(0.0),
        _ if far => f64::NAN,
        _ => {
            return Ok(AtSend {
                behind: None,
                depth,
            })
        }
    };
    Ok(AtSend {
        behind: Some(Behind {
            usd,
            stop,
            at,
            far,
            age: book.age,
        }),
        depth,
    })
}

/// The lots of one coin-hour answered from the store where it holds the moment, else from the hour fetched into memory and never
/// written. Returns (lot's place, its answer) and whether a fetch found nothing.
fn hour_books(
    store_dir: &Path,
    vendor: &Client,
    ones: &[One],
    coin: &str,
    hour: i64,
    ix: &[usize],
) -> Result<HourBooks> {
    let path = store::path(store_dir, coin, hour)?;
    let kept = path
        .exists()
        .then(|| store::Stored::open(&path))
        .transpose()?;
    let mut fetched = None;
    let (mut asked, mut nothing) = (false, false);
    let mut out = Vec::with_capacity(ix.len());
    for &i in ix {
        let Some(x) = ones.get(i) else { continue };
        let held = kept
            .as_ref()
            .filter(|s| store::covered(&s.cover, x.send - 1));
        let got = match held {
            Some(s) => at_send(s, x)?,
            None => {
                if !asked {
                    asked = true;
                    fetched = match fetch_hour(vendor, coin, hour)? {
                        Fetched::File(raw) => {
                            let bytes = store::encode(&hour::rows(&raw)?, raw.len(), &store::ALL)?;
                            Some(store::Stored::from_bytes(bytes)?)
                        }
                        Fetched::Missing => None,
                    };
                    nothing = fetched.is_none();
                }
                match &fetched {
                    Some(s) => at_send(s, x)?,
                    None => AtSend::default(),
                }
            }
        };
        out.push((i, got));
    }
    Ok((out, asked, nothing))
}

fn fetch_hour(vendor: &Client, coin: &str, hour: i64) -> Result<Fetched> {
    let mut got = vendor.hour(coin, hour);
    for k in 1..3 {
        if got.is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_secs(2 * k));
        got = vendor.hour(coin, hour);
    }
    got
}

/// Fills every lot's `book`. Returns (hours asked of the store or the vendor, hours fetched, hours the vendor has nothing for).
fn read_books(args: &Args, ones: &mut [One]) -> Result<(usize, usize, usize)> {
    let mut by: BTreeMap<(String, i64), Vec<usize>> = BTreeMap::new();
    for (i, x) in ones.iter().enumerate() {
        by.entry((x.lot.coin.clone(), (x.send - 1).div_euclid(HOUR_MS)))
            .or_default()
            .push(i);
    }
    let hours: Vec<((String, i64), Vec<usize>)> = by.into_iter().collect();
    let vendor = Client::from_env()?;
    let n = args.threads.max(1);
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..n)
            .map(|w| {
                let (hours, vendor, ones) = (&hours, &vendor, &*ones);
                scope.spawn(move || -> Result<Vec<HourBooks>> {
                    hours
                        .iter()
                        .skip(w)
                        .step_by(n)
                        .map(|((coin, hour), ix)| {
                            hour_books(&args.store, vendor, ones, coin, *hour, ix)
                        })
                        .collect()
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| {
                j.join()
                    .map_err(|_| anyhow::anyhow!("a book reader failed"))?
            })
            .collect::<Result<Vec<_>>>()
    })?;
    let (mut fetched, mut nothing) = (0, 0);
    for (got, asked, none) in parts.into_iter().flatten() {
        fetched += usize::from(asked);
        nothing += usize::from(none);
        for (i, book) in got {
            if let Some(x) = ones.get_mut(i) {
                x.book = book;
            }
        }
    }
    Ok((hours.len(), fetched, nothing))
}

/// The prints of `[a, b)`: times, prices, $ and the maker flag, `None` when a day from `need` on is missing.
struct Prints {
    t: Vec<i64>,
    p: Vec<i64>,
    q: Vec<i64>,
    usd: Vec<f64>,
    bm: Vec<bool>,
}

fn prints(tape: &mut CoinTape, a: i64, b: i64, need: i64) -> Option<Prints> {
    if b <= a {
        return None;
    }
    let (s, usd, bm) = tape.slice_usd_bm(a, b, need);
    if !s.ok {
        return None;
    }
    #[allow(clippy::cast_possible_truncation)]
    let q = s
        .pe8
        .iter()
        .zip(&usd)
        .map(|(&p, &v)| (v / (f64_from_i64(p) / 1e8) * 1e6).round() as i64)
        .collect();
    Some(Prints {
        t: s.t,
        p: s.pe8,
        q,
        usd,
        bm,
    })
}

/// The sizes of the taker orders of side `dir` (+1 buying) among the prints of `[a, b)`.
fn side_orders(x: &Prints, a: i64, b: i64, dir: f64) -> Vec<i64> {
    let side: Vec<(i64, f64, f64)> =
        x.t.iter()
            .zip(&x.p)
            .zip(x.usd.iter().zip(&x.bm))
            .filter(|((&t, _), (_, &m))| t >= a && t < b && m != (dir > 0.0))
            .map(|((&t, &p), (&usd, _))| (t, usd / (f64_from_i64(p) / 1e8), usd))
            .collect();
    order_sizes(&side)
}

/// The share of the blow's order sizes seen in the coin's blows of the 3 days before, over the same share of the orders of the busiest
/// of the 60 minutes before the blow.
fn hand_and_marks(ctx: &Ctx, tape: &mut CoinTape, x: &One) -> (Value, Value, &'static str) {
    let l = x.lot;
    let t0 = l.t_blow;
    let dir = -f64::from(l.sd);
    let history = ctx.who.get(&l.coin).map_or(&[][..], Vec::as_slice);
    // the send follows the reading of its own millisecond: the extreme can be printed in it
    let Some(now) = prints(tape, t0 - 3_700_000, x.send + 1, t0 - BLOW_MS) else {
        return (Value::default(), Value::default(), "tape_day_missing");
    };
    #[allow(clippy::cast_possible_truncation)]
    let extreme = (l.extreme * 1e8).round() as i64;
    let marks = whoblow::marks(
        &whoblow::Tape {
            t: &now.t,
            p: &now.p,
            q: &now.q,
            bm: &now.bm,
        },
        i64::from(l.sd),
        t0,
        Some(extreme),
    );
    let stranger = stranger_of(history, &marks, t0, x.send);
    if marks.status != "ok" {
        return (stranger, Value::default(), marks.status);
    }
    let current = side_orders(&now, t0, (marks.t_e + 1).min(x.send + 1), dir);
    let end = t0 - BLOW_MS;
    let busy = (0..60)
        .map(|j| side_orders(&now, end - 60_000 * (j + 1), end - 60_000 * j, dir))
        .max_by_key(Vec::len)
        .unwrap_or_default();
    let mut earlier = BTreeSet::new();
    let (mut n, mut seen) = (0usize, marks.t_e);
    for w in history
        .iter()
        .filter(|w| w.t0 >= t0 - HAND_BACK_MS && w.t0 < t0 - STORM_MS && w.t_e < x.send)
    {
        if let Some(p) = prints(tape, w.t0, w.t_e + 1, w.t0) {
            earlier.extend(side_orders(&p, w.t0, w.t_e + 1, -float_of(w.sd)));
            seen = seen.max(w.t_e);
            n += 1;
        }
    }
    let (a, b) = (hand_of(&current, &earlier), hand_of(&busy, &earlier));
    let v = match (a, b) {
        (Some(a), Some(b)) if b > 0.0 && busy.len() >= 10 => Some(a / b),
        _ => None,
    };
    let how = format!(
        "orders={} seen_share={a:?}; busy_minute_orders={} seen_share={b:?}; earlier_blows={n} earlier_sizes={}",
        current.len(),
        busy.len(),
        earlier.len()
    );
    (stranger, value(v, seen.max(end), how), marks.status)
}

fn float_of(x: i64) -> f64 {
    if x > 0 {
        1.0
    } else {
        -1.0
    }
}

fn look(ctx: &Ctx, tape: &mut CoinTape, x: &One) -> Seen {
    let l = x.lot;
    let send = x.send;
    // the blow runs against the lot's side
    let dir = -f64::from(l.sd);
    let snaps = ctx.snaps.get(&l.coin).map_or(&[][..], Vec::as_slice);
    let loading = load_of(snaps, send, dir);
    let crowd = crowd_of(snaps, send, dir);
    let storm = storm_of(&ctx.all, &l.coin, send);
    let (stranger, hand, tape_status) = hand_and_marks(ctx, tape, x);
    let gave = ended_before(ctx.gave.get(&l.coin).map_or(&[][..], Vec::as_slice), send);
    let back = value(
        (gave.len() >= EARLIER_MIN)
            .then(|| median(gave.iter().map(|g| g.share).collect()))
            .flatten(),
        gave.iter().map(|g| g.t + BACK_AFTER_MS).max().unwrap_or(0),
        format!(
            "blows={}; last shares {:?}",
            gave.len(),
            gave.iter()
                .rev()
                .take(5)
                .map(|g| (g.t, (g.share * 1000.0).round() / 1000.0))
                .collect::<Vec<_>>()
        ),
    );

    let heal = {
        let v: Vec<i64> = ctx
            .heals
            .get(&l.coin)
            .map_or(&[][..], Vec::as_slice)
            .iter()
            .filter(|h| h.0 + HEAL_CAP_MS < send)
            .map(|h| h.1)
            .collect();
        let last = ctx
            .heals
            .get(&l.coin)
            .into_iter()
            .flatten()
            .filter(|h| h.0 + HEAL_CAP_MS < send)
            .map(|h| h.0 + HEAL_CAP_MS)
            .max()
            .unwrap_or(0);
        value(
            median(v.iter().map(|&x| f64_from_i64(x)).collect()),
            last,
            format!(
                "blows={}; ms={:?}",
                v.len(),
                v.iter().rev().take(6).collect::<Vec<_>>()
            ),
        )
    };

    let found = x.book.behind;
    let far = found.as_ref().is_some_and(|b| b.far);
    let book_age = found.as_ref().map(|b| b.age);
    let behind = match found {
        Some(b) if !b.far => value(
            Some(b.usd.max(1.0).log10()),
            b.at,
            format!(
                "usd_behind={:.0}; extreme={}; stop={:.8}; book at {} of age {}",
                b.usd, l.extreme, b.stop, b.at, b.age
            ),
        ),
        _ => value(None, 0, String::new()),
    };
    let depth = x.book.depth;

    let age = ctx.ages.get(&l.coin).map(|&on| {
        value(
            Some(f64_from_i64(send - on) / f64_from_i64(DAY_MS)),
            on,
            format!("onboard={on}; send={send}"),
        )
    });
    let mut values = vec![Value::default(); MARKS.len()];
    for (m, v) in [
        (LOAD, loading.load),
        (UNLOAD, loading.unload),
        (BEHIND, behind),
        (RETURN, back),
        (STRANGER, stranger),
        (CROWD, crowd),
        (STORM, storm),
        (HAND, hand),
        (AGE, age.unwrap_or_default()),
        (HEAL, heal),
    ] {
        if let Some(slot) = values.get_mut(m) {
            *slot = v;
        }
    }
    Seen {
        values,
        tape_status,
        with: loading.with,
        alone: loading.alone,
        rise: loading.rise,
        depth,
        far,
        book_age,
    }
}

/// (coin, snapshots, files read, of them stamped early, files that do not tell)
type Part = (String, Vec<Snap>, usize, usize, usize);
/// (snapshots by coin, files read, of them stamped early, files that do not tell)
type Read = (HashMap<String, Vec<Snap>>, usize, usize, usize);
/// (coin, its (blow time, heal ms))
type Healed = (String, Vec<(i64, i64)>);
/// (lot's place and its book), whether the hour was fetched, whether the vendor had nothing
type HourBooks = (Vec<(usize, AtSend)>, bool, bool);

/// The metrics of the coins on the days they are asked, each file's stamp moved to the snapshot's moment; a file that does not tell is not
/// read. Returns (snapshots, files read, files of them stamped early, files not told).
fn read_metrics(args: &Args, need: &BTreeMap<String, (i64, i64)>) -> Result<Read> {
    let file = |dirs: &[PathBuf], coin: &str, day: i64| {
        let name = format!("{coin}-{}.zip", date_str(day));
        dirs.iter().map(|d| d.join(&name)).find(|p| p.is_file())
    };
    let jobs: Vec<(&String, (i64, i64))> = need.iter().map(|(c, &r)| (c, r)).collect();
    let n = args.threads.max(1);
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..n)
            .map(|w| {
                let (jobs, file) = (&jobs, &file);
                scope.spawn(move || -> Result<Vec<Part>> {
                    let mut out = Vec::new();
                    for &(coin, (first, last)) in jobs.iter().skip(w).step_by(n) {
                        let (mut all, mut read, mut early, mut untold) = (Vec::new(), 0, 0, 0);
                        for day in first..=last {
                            let Some(path) = file(&args.metrics, coin, day) else {
                                continue;
                            };
                            let date = date_str(day);
                            let csv = Csv::from_zip(&path, &format!("{coin}-metrics-{date}.csv"))?;
                            let c = csv.columns(&[
                                "create_time",
                                "sum_open_interest",
                                "sum_open_interest_value",
                                "count_long_short_ratio",
                            ])?;
                            let [t, oi, usd, ratio] = c.as_slice() else {
                                anyhow::bail!("four columns");
                            };
                            let mut rows = Vec::with_capacity(t.len());
                            for i in 0..t.len() {
                                let (Some(t), Some(oi), Some(usd), Some(ratio)) =
                                    (t.get(i), oi.get(i), usd.get(i), ratio.get(i))
                                else {
                                    continue;
                                };
                                rows.push(Snap {
                                    t: parse_datetime_ms(t)?,
                                    oi: parse_f64(oi)?,
                                    usd: parse_f64(usd)?,
                                    ratio: parse_f64(ratio)?,
                                });
                            }
                            let marks: Marks = match file(&args.mark_price, coin, day) {
                                Some(p) => {
                                    marks_of(&Csv::from_zip(&p, &format!("{coin}-1m-{date}.csv"))?)?
                                }
                                None => Marks::new(),
                            };
                            let plain: Vec<(i64, f64, f64)> =
                                rows.iter().map(|r| (r.t, r.oi, r.usd)).collect();
                            let Some(lag) = lag_of(&plain, &marks).0 else {
                                untold += 1;
                                continue;
                            };
                            read += 1;
                            early += usize::from(lag != 0);
                            all.extend(rows.into_iter().map(|r| Snap { t: r.t + lag, ..r }));
                        }
                        all.retain(|s| s.oi > 0.0 && s.usd > 0.0);
                        all.sort_by_key(|s| s.t);
                        out.push((coin.clone(), all, read, early, untold));
                    }
                    Ok(out)
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| {
                j.join()
                    .map_err(|_| anyhow::anyhow!("a metrics reader failed"))?
            })
            .collect::<Result<Vec<_>>>()
    })?;
    let mut out = HashMap::new();
    let (mut read, mut early, mut untold) = (0, 0, 0);
    for (coin, snaps, r, e, u) in parts.into_iter().flatten() {
        read += r;
        early += e;
        untold += u;
        out.insert(coin, snaps);
    }
    Ok((out, read, early, untold))
}

fn read_blows(path: &Path) -> Result<HashMap<String, Vec<Blow>>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["sym", "sd", "t_blow"])?;
    let mut out: HashMap<String, Vec<Blow>> = HashMap::new();
    for line in lines {
        let line = line?;
        let [sym, sd, t] = tsv::fields(&line, &at)?;
        out.entry(sym.to_string()).or_default().push(Blow {
            t: tsv::parse(t)?,
            dir: -f64::from(tsv::parse::<i8>(sd)?),
        });
    }
    for v in out.values_mut() {
        v.sort_by_key(|b| b.t);
        v.dedup_by_key(|b| b.t);
    }
    Ok(out)
}

fn read_who(path: &Path) -> Result<HashMap<String, Vec<Who>>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        ["coin", "sd", "t0", "status", "t_e", "one", "orders"],
    )?;
    let mut out: HashMap<String, Vec<Who>> = HashMap::new();
    for line in lines {
        let line = line?;
        let [coin, sd, t0, status, t_e, one, orders] = tsv::fields(&line, &at)?;
        if status != "ok" {
            continue;
        }
        out.entry(coin.to_string()).or_default().push(Who {
            t0: tsv::parse(t0)?,
            sd: tsv::parse(sd)?,
            t_e: tsv::parse(t_e)?,
            one: tsv::parse(one)?,
            orders: tsv::parse(orders)?,
        });
    }
    for v in out.values_mut() {
        v.sort_by_key(|w| w.t0);
    }
    Ok(out)
}

struct Slow {
    coin: String,
    t: i64,
    dir: f64,
    ref_price: f64,
}

/// What every stored blow gave back, by coin and time; also the rows read and the rows the tape could not answer.
fn read_gave(args: &Args) -> Result<(HashMap<String, Vec<Gave>>, usize, usize)> {
    let (head, lines) = tsv::open(&args.slow_blows)?;
    let at = tsv::places(&head, ["sym", "sd", "t_blow_ms", "ref_price"])?;
    let mut list = Vec::new();
    for line in lines {
        let line = line?;
        let [sym, sd, t, ref_price] = tsv::fields(&line, &at)?;
        let t: i64 = tsv::parse(t)?;
        if sym != "LYNUSDT" && t + BACK_AFTER_MS < CLOSED_FROM_MS {
            list.push(Slow {
                coin: sym.to_string(),
                t,
                dir: -f64::from(tsv::parse::<i8>(sd)?),
                ref_price: tsv::parse(ref_price)?,
            });
        }
    }
    let shares: Vec<Option<f64>> = over_tape(
        &args.tape,
        &list,
        |x| &x.coin,
        args.threads,
        |tape, x| {
            let p = prints(tape, x.t, x.t + BACK_AFTER_MS + 1, x.t)?;
            let p: Vec<f64> = p.p.iter().map(|&v| f64_from_i64(v) / 1e8).collect();
            give_back(&p, x.ref_price, x.dir)
        },
    );
    let mut out: HashMap<String, Vec<Gave>> = HashMap::new();
    let mut lost = 0;
    let n = list.len();
    for (x, share) in list.into_iter().zip(shares) {
        match share {
            Some(share) => out.entry(x.coin).or_default().push(Gave { t: x.t, share }),
            None => lost += 1,
        }
    }
    for v in out.values_mut() {
        v.sort_by_key(|g| g.t);
    }
    Ok((out, n, lost))
}

/// The heal time of every blow of a coin whose moments the store holds.
fn heals_of(store: &Path, coin: &str, blows: &[Blow]) -> Result<Vec<(i64, i64)>> {
    let mut moments = Vec::new();
    for b in blows {
        moments.push(b.t - BLOW_MS);
        moments.extend(HEAL_AT.iter().map(|&d| b.t + d));
    }
    let books = books_at(store, coin, &moments)?;
    let step = HEAL_AT.len() + 1;
    let mut out = Vec::new();
    for (b, got) in blows.iter().zip(books.chunks(step)) {
        let side = |k: &super::super::Book| {
            if b.dir > 0.0 {
                k.a[WITHIN_1]
            } else {
                k.b[WITHIN_1]
            }
        };
        let Some(Some(was)) = got.first() else {
            continue;
        };
        // every moment of the minute must be held: a gap would pass for a slow book
        let after: Vec<(i64, f64)> = HEAL_AT
            .iter()
            .zip(got.iter().skip(1))
            .filter_map(|(&d, k)| k.as_ref().map(|k| (d, side(k))))
            .collect();
        if after.len() < HEAL_AT.len() {
            continue;
        }
        if let Some(ms) = heal_of(side(was), &after) {
            out.push((b.t, ms));
        }
    }
    Ok(out)
}

pub fn run(args: &Args) -> Result<()> {
    let (_, days, lots) = load_based(&args.runs, &args.walk, &args.days, CELL)?;
    let lots: Vec<&Lot> = lots.iter().filter(|l| l.cell == CELL).collect();
    ensure!(!lots.is_empty(), "no lot of cell {CELL}");
    let stops = super::backinside::read_stops(&args.runs)?;
    let mut need: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    let mut ones = Vec::new();
    for &l in &lots {
        let send = l.t_order - FLIGHT_MS;
        let r_pct = stops
            .get(&(l.phase, l.coin.clone(), l.sd, l.t_in))
            .copied()
            .with_context(|| format!("no stop for {} at {}", l.coin, l.t_in))?;
        let day = send.div_euclid(DAY_MS);
        let e = need.entry(l.coin.clone()).or_insert((day - 14, day));
        e.0 = e.0.min(day - 14);
        e.1 = e.1.max(day);
        ones.push(One {
            book: AtSend::default(),
            lot: l,
            send,
            r_pct,
        });
    }
    let (hours_asked, hours_fetched, hours_nothing) = read_books(args, &mut ones)?;
    let (snaps, read, early, untold) = read_metrics(args, &need)?;
    let who = read_who(&args.who)?;
    let (gave, slow_read, slow_lost) = read_gave(args)?;
    let blows = read_blows(&args.blows)?;
    let mut all: Vec<(i64, &str)> = blows
        .iter()
        .flat_map(|(c, v)| v.iter().map(move |b| (b.t, c.as_str())))
        .collect();
    all.sort_unstable();
    let ages: HashMap<String, i64> = serde_json::from_str(
        &std::fs::read_to_string(&args.ages)
            .with_context(|| format!("read {}", args.ages.display()))?,
    )?;
    // the previous blows of a coin: the list's and those of its own lots
    let mut of_coin: BTreeMap<String, Vec<Blow>> = BTreeMap::new();
    for coin in need.keys() {
        let mut v = blows.get(coin).cloned().unwrap_or_default();
        v.extend(lots.iter().filter(|l| &l.coin == coin).map(|l| Blow {
            t: l.t_blow,
            dir: -f64::from(l.sd),
        }));
        v.sort_by_key(|b| b.t);
        v.dedup_by(|a, b| a.t - b.t < BLOW_MS && a.dir * b.dir > 0.0);
        of_coin.insert(coin.clone(), v);
    }
    let coins: Vec<(&String, &Vec<Blow>)> = of_coin.iter().collect();
    let n = args.threads.max(1);
    let healed = std::thread::scope(|scope| {
        let running: Vec<_> = (0..n)
            .map(|w| {
                let coins = &coins;
                scope.spawn(move || -> Result<Vec<Healed>> {
                    coins
                        .iter()
                        .skip(w)
                        .step_by(n)
                        .map(|&(c, v)| Ok((c.clone(), heals_of(&args.store, c, v)?)))
                        .collect()
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| {
                j.join()
                    .map_err(|_| anyhow::anyhow!("a book reader failed"))?
            })
            .collect::<Result<Vec<_>>>()
    })?;
    let heals: HashMap<String, Vec<(i64, i64)>> = healed.into_iter().flatten().collect();
    let n_heals: usize = heals.values().map(Vec::len).sum();
    let ctx = Ctx {
        who,
        gave,
        snaps,
        all,
        heals,
        ages,
    };
    let mut seen = over_tape(
        &args.tape,
        &ones,
        |x| &x.lot.coin,
        args.threads,
        |tape, x| look(&ctx, tape, x),
    );
    let mut closed: HashMap<(u32, &str), Vec<(i64, f64)>> = HashMap::new();
    for &l in &lots {
        closed
            .entry((l.phase, l.coin.as_str()))
            .or_default()
            .push((l.t_out, l.r()));
    }
    for (one, s) in ones.iter().zip(&mut seen) {
        let l = one.lot;
        let memory = memory_of(
            closed
                .get(&(l.phase, l.coin.as_str()))
                .map_or(&[][..], Vec::as_slice),
            one.send,
        );
        if let Some(x) = s.values.get_mut(MEMORY) {
            *x = memory;
        }
    }
    let rows: Vec<Row> = ones
        .iter()
        .zip(seen)
        .map(|(one, seen)| {
            let day = one.send.div_euclid(DAY_MS);
            Row {
                lot: one.lot,
                send: one.send,
                fine: step_before(one.lot, &days).is_some_and(|s| s < FINE),
                step: step_before(one.lot, &days),
                day_usd: days.get(&(one.lot.coin.clone(), day - 1)).map(|x| x.0),
                seen,
            }
        })
        .collect();
    std::fs::create_dir_all(&args.out)?;
    let mut t = Table::new("passport-sources.tsv", "row value");
    for (name, x) in [
        ("lots_a_grid", float(rows.len()) / GRIDS),
        ("coins", float(need.len())),
        ("metrics_files_read", float(read)),
        ("metrics_files_stamped_early", float(early)),
        ("metrics_files_that_do_not_tell", float(untold)),
        ("stored_blows_read", float(slow_read)),
        ("stored_blows_without_a_share", float(slow_lost)),
        ("blows_with_a_heal_time", float(n_heals)),
        ("book_hours_of_the_sends", float(hours_asked)),
        ("book_hours_fetched_into_memory", float(hours_fetched)),
        ("book_hours_the_vendor_lacks", float(hours_nothing)),
    ] {
        t.push(&[name.into(), num(x)]);
    }
    let mut status: BTreeMap<&str, usize> = BTreeMap::new();
    for r in &rows {
        *status.entry(r.seen.tape_status).or_default() += 1;
    }
    for (name, n) in status {
        t.push(&[format!("lots_blow_tape_{name}"), num(float(n) / GRIDS)]);
    }
    t.write(&args.out)?;
    tables::write(args, &rows, &ctx)?;
    if args.read_r {
        reading::write(args, &rows)?;
    }
    Ok(())
}

struct Row<'a> {
    lot: &'a Lot,
    send: i64,
    fine: bool,
    step: Option<f64>,
    /// $ traded on the day before
    day_usd: Option<f64>,
    seen: Seen,
}

impl Row<'_> {
    fn v(&self, m: usize) -> Option<f64> {
        self.seen.values.get(m).and_then(|x| x.v)
    }
}
