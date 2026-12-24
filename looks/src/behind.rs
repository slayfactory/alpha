//! TK-1125 / H-540 (PS-1550): does the money standing between a blow's extreme and our stop know that the stick still flies
//! (`alpha-look behind`; owner «надо как то придумать чтобы не втыкаться посередине палки если она еще летит», «возможно это работает
//! алгос и нужно что то поискать в стакане»). Step 1 reads no R: the outcome is «the blow went on to 5 % within 1 s after our send».
//!
//! Object: the stored lots of the 3 % cell (1701) with the blow at the send under 5 %, filled within 24 ms of the blow (20 ms and the
//! 4 ms flight), LYNUSDT out. The mark is the one of PS-1529: log10 of the $ between the extreme and the stop in the last book before the
//! send; a stop past 10 % of the best price has no mark. A book hour the store lacks is fetched into memory and never written.

mod money;

use alpha::wickentry::book::fetch::{Client, Fetched};
use alpha::wickentry::book::store::{self, LevelAsk, Stored};
use alpha::wickentry::book::{hour, tsv};
use alpha::wickentry::tape::CoinTape;
use anyhow::{anyhow, ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const SMALL: u32 = 1701;
const BIG: u32 = 1700;
const GRIDS: f64 = 4.0;
const FLIGHT_MS: i64 = 4;
/// Filled within 20 ms after the 4 ms flight.
const QUICK_MS: i64 = 24;
const ON_MS: i64 = 1_000;
const DAY_MS: i64 = 86_400_000;
const HOUR_MS: i64 = 3_600_000;
/// 1 October 2026
const FIRST_DAY: i64 = 20_727;
/// The last day the tape is read.
const LAST_DAY: i64 = 20_805;
const DROPPED: &str = "LYNUSDT";
const FAR_STOP: f64 = 0.10;
/// The place of the 2 % band in a book's `b` / `a`.
const WITHIN_2: usize = 8;
const DRAWS: usize = 4_000;
const PLACEBO: usize = 1_000;
const BAR: f64 = 16.0;
const WIDE_STEP: f64 = 0.0001;

pub struct Args {
    pub runs: Vec<PathBuf>,
    pub walk: PathBuf,
    /// the walk with the mended exits of cells 1700 and 1701 (step 2)
    pub mended: PathBuf,
    pub days: PathBuf,
    pub wide: PathBuf,
    pub ages: PathBuf,
    pub store: PathBuf,
    pub tape: PathBuf,
    pub out: PathBuf,
    pub threads: usize,
}

fn f(x: i64) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let y = x as f64;
    y
}

fn n(x: usize) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let y = x as f64;
    y
}

/// The day of a moment as the study counts days: from 20:00 UTC.
pub(crate) fn study_day(t: i64) -> i64 {
    (t + 4 * HOUR_MS).div_euclid(DAY_MS)
}

#[derive(Clone, Debug)]
pub(crate) struct Order {
    pub(crate) cell: u32,
    pub(crate) phase: u32,
    pub(crate) coin: String,
    pub(crate) sd: i8,
    t_blow: i64,
    t_order: i64,
    pub(crate) t_gone: i64,
    pub(crate) filled: bool,
    pub(crate) price: f64,
    pub(crate) reference: f64,
    pub(crate) extreme: f64,
    pub(crate) blow: f64,
}

impl Order {
    /// the send of a lot's order: its arrival less the flight
    pub(crate) fn send(&self) -> i64 {
        self.t_order - FLIGHT_MS
    }
}

pub(crate) fn read_orders(runs: &[PathBuf]) -> Result<Vec<Order>> {
    let mut out = Vec::new();
    for dir in runs {
        let (head, lines) = tsv::open(&dir.join("blow-orders.tsv"))?;
        let at = tsv::places(
            &head,
            [
                "cell",
                "phase",
                "coin",
                "sd",
                "t_blow_ms",
                "t_order_ms",
                "t_gone_ms",
                "gone",
                "price",
                "ref_price",
                "extreme",
                "blow_pct",
            ],
        )?;
        for line in lines {
            let line = line?;
            let [cell, phase, coin, sd, t_blow, t_order, t_gone, gone, price, reference, extreme, blow] =
                tsv::fields(&line, &at)?;
            let cell: u32 = tsv::parse(cell)?;
            let t_order: i64 = tsv::parse(t_order)?;
            // an order not sent still marks that the blow went on to 5 %
            if !(cell == SMALL || cell == BIG) || coin == DROPPED {
                continue;
            }
            out.push(Order {
                cell,
                phase: tsv::parse(phase)?,
                coin: coin.into(),
                sd: tsv::parse(sd)?,
                t_blow: tsv::parse(t_blow)?,
                t_order,
                t_gone: tsv::parse(t_gone)?,
                filled: gone == "filled",
                price: tsv::parse(price)?,
                reference: tsv::parse(reference)?,
                extreme: tsv::parse(extreme)?,
                blow: tsv::parse::<f64>(blow)?.abs(),
            });
        }
    }
    Ok(out)
}

pub(crate) type Key = (u32, String, i8, i64);

/// (grid, coin, side, fill) -> stop width %, of one cell.
pub(crate) fn read_stops(runs: &[PathBuf], cell_of: u32) -> Result<HashMap<Key, f64>> {
    let mut out = HashMap::new();
    for dir in runs {
        let (head, lines) = tsv::open(&dir.join("rr-lots.tsv"))?;
        let at = tsv::places(&head, ["cell", "phase", "coin", "sd", "t_in_ms", "r_pct"])?;
        for line in lines {
            let line = line?;
            let [cell, phase, coin, sd, t_in, r_pct] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(cell)? == cell_of {
                out.insert(
                    (
                        tsv::parse(phase)?,
                        coin.into(),
                        tsv::parse(sd)?,
                        tsv::parse(t_in)?,
                    ),
                    tsv::parse(r_pct)?,
                );
            }
        }
    }
    Ok(out)
}

/// A filled lot of the walk: its entry price.
fn read_entries(walk: &Path) -> Result<Vec<(u32, Key, f64)>> {
    let (head, lines) = tsv::open(walk)?;
    let at = tsv::places(&head, ["cell", "phase", "coin", "sd", "t_in_ms", "p_in"])?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [cell, phase, coin, sd, t_in, p_in] = tsv::fields(&line, &at)?;
        let cell: u32 = tsv::parse(cell)?;
        if cell == SMALL && coin != DROPPED {
            out.push((
                cell,
                (
                    tsv::parse(phase)?,
                    coin.into(),
                    tsv::parse(sd)?,
                    tsv::parse(t_in)?,
                ),
                tsv::parse(p_in)?,
            ));
        }
    }
    Ok(out)
}

/// (coin, day) -> ($ of the day, price step).
fn read_days(path: &Path) -> Result<HashMap<(String, i64), (f64, f64)>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["sym", "day", "usd", "step_e8"])?;
    let mut out = HashMap::new();
    for line in lines {
        let line = line?;
        let [sym, day, usd, step] = tsv::fields(&line, &at)?;
        out.insert(
            (sym.to_string(), tsv::parse(day)?),
            (tsv::parse(usd)?, tsv::parse::<f64>(step)? / 1e8),
        );
    }
    Ok(out)
}

#[derive(Clone, Debug)]
struct Lot {
    phase: u32,
    coin: String,
    sd: i8,
    send: i64,
    t_blow: i64,
    t_in: i64,
    p_in: f64,
    reference: f64,
    extreme: f64,
    blow: f64,
    r_pct: f64,
    went: bool,
    fine: bool,
    step_pct: f64,
    day_usd: f64,
    /// other coins of the wide blow list in the 60 s before the send
    storm: f64,
    age_days: f64,
    book: Book,
}

#[derive(Clone, Copy, Debug, Default)]
struct Book {
    /// log10 of the $ between the extreme and the stop; `None` without a book or past the book's 10 %
    behind: Option<f64>,
    usd: f64,
    to_extreme: f64,
    to_stop: f64,
    depth: Option<f64>,
    far: bool,
    have: bool,
    at: i64,
    age: i64,
    best: f64,
    stop: f64,
}

impl Lot {
    fn side(&self) -> usize {
        usize::from(self.sd > 0)
    }
    /// The blow at the send: 3 - 3.5, 3.5 - 4, 4 - 5 %.
    fn class(&self) -> usize {
        usize::from(self.blow >= 3.5) + usize::from(self.blow >= 4.0)
    }
}

fn at_send(stored: &Stored, l: &Lot) -> Result<Book> {
    let at = l.send - 1;
    let stop = l.p_in * (1.0 - f64::from(l.sd) * l.r_pct / 100.0);
    let mut out = Book {
        stop,
        at,
        ..Book::default()
    };
    let Some(book) = stored.answer(&[at])?.first().and_then(|a| a.book) else {
        return Ok(out);
    };
    // a short's stop lies over its entry and buys from the asks; a long's under it and sells into the bids
    let bid = l.sd > 0;
    out.have = true;
    out.age = book.age;
    out.best = if bid { book.bid } else { book.ask };
    out.depth = Some(if bid {
        book.b[WITHIN_2]
    } else {
        book.a[WITHIN_2]
    });
    out.far = (stop / out.best - 1.0).abs() > FAR_STOP;
    let inside = l.extreme * (1.0 + f64::from(l.sd) * 1e-9);
    let ask = |price: f64| LevelAsk { t: at, price, bid };
    let a = stored.bound_usd(&[ask(inside)])?;
    let b = stored.bound_usd(&[ask(stop)])?;
    if let (Some(Some(to_e)), Some(Some(to_s))) = (a.first().copied(), b.first().copied()) {
        out.to_extreme = to_e;
        out.to_stop = to_s;
        out.usd = (to_s - to_e).max(0.0);
        if !out.far {
            out.behind = Some(out.usd.max(1.0).log10());
        }
    }
    Ok(out)
}

pub(crate) fn fetch_hour(vendor: &Client, coin: &str, hour: i64) -> Result<Fetched> {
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

/// What the books cost: coin-hours asked, taken from the store, fetched, absent at the vendor, and the bytes fetched.
#[derive(Clone, Copy, Debug, Default)]
struct Cost {
    hours: usize,
    stored: usize,
    fetched: usize,
    absent: usize,
    bytes: usize,
}

fn read_books(a: &Args, lots: &mut [Lot]) -> Result<Cost> {
    let mut by: BTreeMap<(String, i64), Vec<usize>> = BTreeMap::new();
    for (i, l) in lots.iter().enumerate() {
        by.entry((l.coin.clone(), (l.send - 1).div_euclid(HOUR_MS)))
            .or_default()
            .push(i);
    }
    let hours: Vec<((String, i64), Vec<usize>)> = by.into_iter().collect();
    let vendor = Client::from_env()?;
    let threads = a.threads.max(1);
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let (hours, vendor, lots) = (&hours, &vendor, &*lots);
                scope.spawn(move || -> Result<(Vec<(usize, Book)>, Cost)> {
                    let (mut got, mut cost) = (Vec::new(), Cost::default());
                    for ((coin, hour_no), ix) in hours.iter().skip(w).step_by(threads) {
                        cost.hours += 1;
                        let path = store::path(&a.store, coin, *hour_no)?;
                        let kept = path.exists().then(|| Stored::open(&path)).transpose()?;
                        let holds = |s: &&Stored| {
                            ix.iter().all(|&i| {
                                lots.get(i)
                                    .is_some_and(|l| store::covered(&s.cover, l.send - 1))
                            })
                        };
                        let fresh;
                        let stored = if let Some(s) = kept.as_ref().filter(holds) {
                            cost.stored += 1;
                            s
                        } else {
                            match fetch_hour(vendor, coin, *hour_no)? {
                                Fetched::File(raw) => {
                                    cost.fetched += 1;
                                    cost.bytes += raw.len();
                                    let bytes =
                                        store::encode(&hour::rows(&raw)?, raw.len(), &store::ALL)?;
                                    fresh = Stored::from_bytes(bytes)?;
                                    &fresh
                                }
                                Fetched::Missing => {
                                    cost.absent += 1;
                                    continue;
                                }
                            }
                        };
                        for &i in ix {
                            if let Some(l) = lots.get(i) {
                                got.push((i, at_send(stored, l)?));
                            }
                        }
                    }
                    Ok((got, cost))
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow!("a book reader failed"))?)
            .collect::<Result<Vec<_>>>()
    })?;
    let mut total = Cost::default();
    for (got, c) in parts {
        total.hours += c.hours;
        total.stored += c.stored;
        total.fetched += c.fetched;
        total.absent += c.absent;
        total.bytes += c.bytes;
        for (i, book) in got {
            if let Some(l) = lots.get_mut(i) {
                l.book = book;
            }
        }
    }
    Ok(total)
}

/// Mid-ranks in (0, 1) inside each side.
fn rank_in_side(lots: &[&Lot], x: &[f64]) -> Vec<f64> {
    let mut out = vec![0.5; lots.len()];
    for side in 0..2 {
        let own: Vec<usize> = (0..lots.len())
            .filter(|&i| lots.get(i).is_some_and(|l| l.side() == side))
            .collect();
        let mut s: Vec<f64> = own.iter().filter_map(|&i| x.get(i).copied()).collect();
        s.sort_by(f64::total_cmp);
        for &i in &own {
            let Some(&v) = x.get(i) else { continue };
            let under = s.partition_point(|y| y.total_cmp(&v).is_lt());
            let upto = s.partition_point(|y| y.total_cmp(&v).is_le());
            if let Some(o) = out.get_mut(i) {
                *o = n(under + upto) / 2.0 / n(s.len());
            }
        }
    }
    out
}

/// The coefficients of `y` on three columns with each cell's own level taken out, `w` = how often each cluster is drawn.
/// `rows` = (cluster, cell, x, y). A column with no spread has no coefficient (NaN).
fn coefs(rows: &[(usize, usize, [f64; 3], f64)], w: &[f64]) -> [f64; 3] {
    let size = rows.iter().map(|r| r.1 + 1).max().unwrap_or(0);
    let mut cells = vec![[0.0f64; 5]; size];
    for &(c, cell, x, y) in rows {
        let k = w.get(c).copied().unwrap_or(0.0);
        if let Some(s) = cells.get_mut(cell) {
            for (a, v) in s.iter_mut().zip([1.0, x[0], x[1], x[2], y]) {
                *a += k * v;
            }
        }
    }
    let mut m = [[0.0f64; 4]; 3];
    for &(c, cell, x, y) in rows {
        let k = w.get(c).copied().unwrap_or(0.0);
        let Some(s) = cells.get(cell).filter(|s| k != 0.0 && s[0] > 0.0) else {
            continue;
        };
        let d = [
            x[0] - s[1] / s[0],
            x[1] - s[2] / s[0],
            x[2] - s[3] / s[0],
            y - s[4] / s[0],
        ];
        for (i, row) in m.iter_mut().enumerate() {
            for (j, a) in row.iter_mut().enumerate() {
                *a += k * d.get(i).copied().unwrap_or(0.0) * d.get(j).copied().unwrap_or(0.0);
            }
        }
    }
    // Gauss: a column with no spread stands out of the fit
    for p in 0..3 {
        let pivot = m.get(p).and_then(|r| r.get(p)).copied().unwrap_or(0.0);
        if pivot.abs() < 1e-12 {
            continue;
        }
        let base = m.get(p).copied().unwrap_or([0.0; 4]);
        for (i, row) in m.iter_mut().enumerate() {
            if i != p {
                let k = row.get(p).copied().unwrap_or(0.0) / pivot;
                for (a, b) in row.iter_mut().zip(base) {
                    *a -= k * b;
                }
            }
        }
    }
    std::array::from_fn(|p| {
        let row = m.get(p).copied().unwrap_or([0.0; 4]);
        let pivot = row.get(p).copied().unwrap_or(0.0);
        if pivot.abs() < 1e-12 {
            f64::NAN
        } else {
            row[3] / pivot
        }
    })
}

/// The share of the lower third of the mark less that of the upper, the third column held: `x` = [lower, upper, held].
fn difference(rows: &[(usize, usize, [f64; 3], f64)], w: &[f64]) -> f64 {
    let c = coefs(rows, w);
    c[0] - c[1]
}

fn next_random(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

pub(crate) fn below(state: &mut u64, k: usize) -> usize {
    let k = u64::try_from(k.max(1)).unwrap_or(1);
    usize::try_from(next_random(state) % k).unwrap_or(0)
}

/// The mark dealt among the coins of the same day and side: every coin of a group gets the values of another, in turn.
fn dealt(lots: &[&Lot], x: &[f64], state: &mut u64) -> Vec<f64> {
    let mut groups: BTreeMap<(i64, usize), BTreeMap<&str, Vec<usize>>> = BTreeMap::new();
    for (i, l) in lots.iter().enumerate() {
        groups
            .entry((study_day(l.send), l.side()))
            .or_default()
            .entry(&l.coin)
            .or_default()
            .push(i);
    }
    let mut out = x.to_vec();
    for coins in groups.values() {
        let own: Vec<&Vec<usize>> = coins.values().collect();
        let mut from: Vec<usize> = (0..own.len()).collect();
        for i in (1..from.len()).rev() {
            from.swap(i, below(state, i + 1));
        }
        for (to, &donor) in own.iter().zip(&from) {
            let Some(values) = own.get(donor) else {
                continue;
            };
            for (k, &i) in to.iter().enumerate() {
                let value = values.get(k % values.len().max(1)).and_then(|&j| x.get(j));
                if let (Some(slot), Some(&v)) = (out.get_mut(i), value) {
                    *slot = v;
                }
            }
        }
    }
    out
}

fn clusters(lots: &[&Lot], blocks: bool) -> (Vec<usize>, usize) {
    let mut seen: BTreeMap<(&str, i64), usize> = BTreeMap::new();
    let ids = lots
        .iter()
        .map(|l| {
            let day = study_day(l.t_in);
            let key = if blocks {
                ("", (day - FIRST_DAY).div_euclid(3))
            } else {
                (l.coin.as_str(), day)
            };
            let next = seen.len();
            *seen.entry(key).or_insert(next)
        })
        .collect();
    (ids, seen.len())
}

/// The regression rows of a mark: thirds inside each side, the depth's rank held when `hold`.
fn design(
    lots: &[&Lot],
    ids: &[usize],
    x: &[f64],
    hold: bool,
) -> Vec<(usize, usize, [f64; 3], f64)> {
    let rank = rank_in_side(lots, x);
    let depth = rank_in_side(
        lots,
        &lots
            .iter()
            .map(|l| l.book.depth.unwrap_or(0.0))
            .collect::<Vec<_>>(),
    );
    lots.iter()
        .enumerate()
        .map(|(i, l)| {
            let r = rank.get(i).copied().unwrap_or(0.5);
            let z = if hold {
                depth.get(i).copied().unwrap_or(0.5)
            } else {
                0.0
            };
            (
                ids.get(i).copied().unwrap_or(0),
                l.side() * 3 + l.class(),
                [
                    f64::from(u8::from(r <= 1.0 / 3.0)),
                    f64::from(u8::from(r > 2.0 / 3.0)),
                    z,
                ],
                f64::from(u8::from(l.went)),
            )
        })
        .collect()
}

#[derive(Clone, Copy, Debug)]
struct Read {
    lots: f64,
    /// shares that went on in the plain thirds, %
    low: f64,
    mid: f64,
    high: f64,
    /// lower less upper, held, points
    held: f64,
    placebo: f64,
    less: f64,
    lo: f64,
    hi: f64,
    by: &'static str,
    p: f64,
}

/// One mark on one set of lots. `value` = `None` leaves the lot out of the mark.
fn read_mark(lots: &[&Lot], value: impl Fn(&Lot) -> Option<f64>, hold: bool) -> Option<Read> {
    let v: Vec<&Lot> = lots
        .iter()
        .copied()
        .filter(|l| value(l).is_some())
        .collect();
    if v.len() < 24 {
        return None;
    }
    let x: Vec<f64> = v.iter().filter_map(|l| value(l)).collect();
    let rank = rank_in_side(&v, &x);
    // ties can leave a third empty: the mark then has no thirds to compare
    if !rank.iter().any(|&r| r <= 1.0 / 3.0) || !rank.iter().any(|&r| r > 2.0 / 3.0) {
        return None;
    }
    let share = |a: f64, b: f64| {
        let g: Vec<&&Lot> = v
            .iter()
            .zip(&rank)
            .filter(|(_, &r)| r > a && r <= b)
            .map(|(l, _)| l)
            .collect();
        100.0 * n(g.iter().filter(|l| l.went).count()) / n(g.len())
    };
    let (blocks, days) = (clusters(&v, true), clusters(&v, false));
    let ones = vec![1.0; blocks.1];
    let base = design(&v, &blocks.0, &x, hold);
    let held = 100.0 * difference(&base, &ones);
    let mut state = 1125u64;
    let deals: Vec<f64> = (0..PLACEBO)
        .map(|_| {
            let y = dealt(&v, &x, &mut state);
            100.0 * difference(&design(&v, &blocks.0, &y, hold), &ones)
        })
        .filter(|e| e.is_finite())
        .collect();
    let placebo = deals.iter().sum::<f64>() / n(deals.len());
    let less = held - placebo;
    let far = deals
        .iter()
        .filter(|&&e| (e - placebo).abs() >= less.abs())
        .count();
    let p = n(far + 1) / n(deals.len() + 1);
    let mut band = (f64::NAN, f64::NAN, "-");
    for (name, (ids, k)) in [("3day_blocks", &blocks), ("coin_days", &days)] {
        let rows = design(&v, ids, &x, hold);
        let mut state = 1u64;
        let mut got: Vec<f64> = (0..DRAWS)
            .map(|_| {
                let mut w = vec![0.0; *k];
                for _ in 0..*k {
                    let j = below(&mut state, *k);
                    if let Some(s) = w.get_mut(j) {
                        *s += 1.0;
                    }
                }
                100.0 * difference(&rows, &w) - placebo
            })
            .filter(|e| e.is_finite())
            .collect();
        got.sort_by(f64::total_cmp);
        let at = |q: usize| {
            got.get(got.len().saturating_sub(1) * q / 1000)
                .copied()
                .unwrap_or(f64::NAN)
        };
        let (lo, hi) = (at(25), at(975));
        if band.0.is_nan() || hi - lo > band.1 - band.0 {
            band = (lo, hi, name);
        }
    }
    Some(Read {
        lots: n(v.len()) / GRIDS,
        low: share(0.0, 1.0 / 3.0),
        mid: share(1.0 / 3.0, 2.0 / 3.0),
        high: share(2.0 / 3.0, 1.0),
        held,
        placebo,
        less,
        lo: band.0,
        hi: band.1,
        by: band.2,
        p,
    })
}

const STEP1_HEAD: &str = "row\tset\tlots\twent_low_pct\twent_mid_pct\twent_high_pct\tlow_less_high_held\tplacebo_mean\tless_placebo\tband_low\tband_high\tband_by\tplacebo_p\n";

fn row(out: &mut String, name: &str, set: &str, r: Option<Read>) {
    let Some(r) = r else {
        let _ = writeln!(out, "{name}\t{set}\t-");
        return;
    };
    let _ = writeln!(
        out,
        "{name}\t{set}\t{:.2}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{}\t{:.4}",
        r.lots, r.low, r.mid, r.high, r.held, r.placebo, r.less, r.lo, r.hi, r.by, r.p
    );
}

type Set<'a> = (&'static str, Box<dyn Fn(&Lot) -> bool + 'a>);

fn sets<'a>() -> Vec<Set<'a>> {
    let month = |a: i64, b: i64| {
        move |l: &Lot| {
            let d = study_day(l.t_in) - FIRST_DAY;
            d >= a && d < b
        }
    };
    vec![
        ("every", Box::new(|_| true)),
        ("fine", Box::new(|l| l.fine)),
        ("rough", Box::new(|l| !l.fine)),
        ("long", Box::new(|l| l.sd > 0)),
        ("short", Box::new(|l| l.sd < 0)),
        ("october", Box::new(month(0, 31))),
        ("november", Box::new(month(31, 61))),
        ("december", Box::new(month(61, 92))),
        (
            "book_after_the_3pct_print",
            Box::new(|l| l.book.at - l.book.age >= l.t_blow),
        ),
    ]
}

/// Step 1 and the rows beside it.
fn step1(lots: &[Lot]) -> String {
    let all: Vec<&Lot> = lots.iter().collect();
    let behind = |l: &Lot| l.book.behind;
    let mut out = String::from(STEP1_HEAD);
    for (name, keep) in sets() {
        let v: Vec<&Lot> = all.iter().copied().filter(|l| keep(l)).collect();
        row(&mut out, "behind", name, read_mark(&v, behind, true));
    }
    row(
        &mut out,
        "behind_depth_not_held",
        "every",
        read_mark(&all, behind, false),
    );
    row(
        &mut out,
        "depth_alone",
        "every",
        read_mark(&all, |l| l.book.depth, false),
    );
    row(
        &mut out,
        "storm",
        "every",
        read_mark(&all, |l| Some(l.storm), false),
    );
    row(
        &mut out,
        "age",
        "every",
        read_mark(&all, |l| Some(l.age_days), false),
    );
    out
}

fn mid_ranks(x: &[f64]) -> Vec<f64> {
    let mut s = x.to_vec();
    s.sort_by(f64::total_cmp);
    x.iter()
        .map(|v| {
            let under = s.partition_point(|y| y.total_cmp(v).is_lt());
            let upto = s.partition_point(|y| y.total_cmp(v).is_le());
            n(under + upto) / 2.0
        })
        .collect()
}

fn rank_corr(a: &[f64], b: &[f64]) -> f64 {
    let (a, b) = (mid_ranks(a), mid_ranks(b));
    let mean = |v: &[f64]| v.iter().sum::<f64>() / n(v.len());
    let (ma, mb) = (mean(&a), mean(&b));
    let (mut s, mut x, mut y) = (0.0, 0.0, 0.0);
    for (p, q) in a.iter().zip(&b) {
        s += (p - ma) * (q - mb);
        x += (p - ma) * (p - ma);
        y += (q - mb) * (q - mb);
    }
    s / (x * y).sqrt()
}

fn quartiles(mut v: Vec<f64>) -> [f64; 4] {
    v.sort_by(f64::total_cmp);
    let at = |q: usize| {
        v.get(v.len().saturating_sub(1) * q / 100)
            .copied()
            .unwrap_or(f64::NAN)
    };
    [at(25), at(50), at(75), at(90)]
}

/// What is known without the outcome or R.
fn blind(lots: &[Lot], cost: &Cost) -> String {
    let mut out = String::from("set\twhat\tvalue\n");
    for (set, fine_only) in [("every", false), ("fine", true)] {
        let v: Vec<&Lot> = lots.iter().filter(|l| !fine_only || l.fine).collect();
        let mut put = |what: &str, x: f64| {
            let _ = writeln!(out, "{set}\t{what}\t{x:.3}");
        };
        let count = |k: &dyn Fn(&&&Lot) -> bool| n(v.iter().filter(|l| k(l)).count()) / GRIDS;
        put("lots_a_grid", n(v.len()) / GRIDS);
        put("with_a_book", count(&|l| l.book.have));
        put("stop_past_10pct", count(&|l| l.book.far));
        put("with_the_mark", count(&|l| l.book.behind.is_some()));
        put(
            "coins",
            n(v.iter().map(|l| &l.coin).collect::<BTreeSet<_>>().len()),
        );
        put(
            "coin_days",
            n(v.iter()
                .map(|l| (&l.coin, study_day(l.t_in)))
                .collect::<BTreeSet<_>>()
                .len()),
        );
        put(
            "days",
            n(v.iter()
                .map(|l| study_day(l.t_in))
                .collect::<BTreeSet<_>>()
                .len()),
        );
        let have: Vec<&&Lot> = v.iter().filter(|l| l.book.have).collect();
        let ages = quartiles(have.iter().map(|l| f(l.book.age)).collect());
        for (q, a) in ["25", "50", "75", "90"].into_iter().zip(ages) {
            put(&format!("book_age_ms_q{q}"), a);
        }
        let before = have
            .iter()
            .filter(|l| l.book.at - l.book.age < l.t_blow)
            .count();
        put(
            "book_stamped_before_the_first_3pct_print_pct",
            100.0 * n(before) / n(have.len()),
        );
        let marked: Vec<&&Lot> = v.iter().filter(|l| l.book.behind.is_some()).collect();
        let x: Vec<f64> = marked.iter().filter_map(|l| l.book.behind).collect();
        let col = |g: &dyn Fn(&Lot) -> f64| marked.iter().map(|l| g(l)).collect::<Vec<_>>();
        put(
            "rank_corr_depth2",
            rank_corr(&x, &col(&|l| l.book.depth.unwrap_or(0.0))),
        );
        put("rank_corr_step_pct", rank_corr(&x, &col(&|l| l.step_pct)));
        put("rank_corr_day_usd", rank_corr(&x, &col(&|l| l.day_usd)));
        put("rank_corr_stop_width", rank_corr(&x, &col(&|l| l.r_pct)));
        put("rank_corr_blow", rank_corr(&x, &col(&|l| l.blow)));
    }
    for (what, x) in [
        ("coin_hours", n(cost.hours)),
        ("from_the_store", n(cost.stored)),
        ("fetched_into_memory", n(cost.fetched)),
        ("absent_at_the_vendor", n(cost.absent)),
        ("fetched_mb", n(cost.bytes) / 1e6),
    ] {
        let _ = writeln!(out, "books\t{what}\t{x:.1}");
    }
    out
}

/// The counts the page starts from, and the outcome's share by group.
fn object(lots: &[Lot]) -> String {
    let mut out = String::from("set\tgroup\tlots\twent_on\tdid_not\twent_on_pct\n");
    type Group = (&'static str, fn(&Lot) -> bool);
    let groups: [Group; 7] = [
        ("all", |_| true),
        ("with_the_mark", |l| l.book.behind.is_some()),
        ("no_book", |l| !l.book.have),
        ("stop_past_10pct", |l| l.book.have && l.book.far),
        ("blow_3_to_3.5", |l| l.class() == 0),
        ("blow_3.5_to_4", |l| l.class() == 1),
        ("blow_4_to_5", |l| l.class() == 2),
    ];
    for (set, fine_only) in [("every", false), ("fine", true)] {
        for (name, keep) in groups {
            let v: Vec<&Lot> = lots
                .iter()
                .filter(|l| (!fine_only || l.fine) && keep(l))
                .collect();
            let on = v.iter().filter(|l| l.went).count();
            let _ = writeln!(
                out,
                "{set}\t{name}\t{:.2}\t{:.2}\t{:.2}\t{:.1}",
                n(v.len()) / GRIDS,
                n(on) / GRIDS,
                n(v.len() - on) / GRIDS,
                100.0 * n(on) / n(v.len())
            );
        }
    }
    out
}

/// Five lots from raw prints and the book: both outcomes, different coins.
fn by_hand(tape: &Path, lots: &[Lot]) -> String {
    let marked: Vec<&Lot> = lots.iter().filter(|l| l.book.behind.is_some()).collect();
    let mut seen = BTreeSet::new();
    let mut chosen = Vec::new();
    for (k, went) in [true, false, true, false, true].into_iter().enumerate() {
        let start = marked.len() * k / 5;
        if let Some(l) = marked
            .iter()
            .skip(start)
            .find(|l| l.went == went && seen.insert(l.coin.clone()))
        {
            chosen.push(*l);
        }
    }
    let mut out = String::new();
    for l in chosen {
        let dir = -f64::from(l.sd);
        let mut t = CoinTape::with_last_day(tape, &l.coin, LAST_DAY);
        let a = l.t_blow - 1_000;
        let s = t.slice(a, l.send + ON_MS + 1, a);
        let prints: Vec<(i64, f64)> =
            s.t.iter()
                .zip(&s.pe8)
                .map(|(&t, &p)| (t, f(p) / 1e8))
                .collect();
        let move_pct = |p: f64| 100.0 * dir * (p - l.reference) / l.reference;
        let extreme = prints
            .iter()
            .filter(|x| x.0 >= l.t_blow - 999 && x.0 <= l.send)
            .map(|x| dir * x.1)
            .fold(f64::NEG_INFINITY, f64::max)
            * dir;
        let five = prints
            .iter()
            .find(|x| x.0 >= l.t_blow && move_pct(x.1) >= 5.0 - 1e-9);
        let _ = writeln!(
            out,
            "## {} sd={} grid={} send={} blow_at_send={:.3} %\nreference {} | extreme: orders table {} , furthest print up to the send {extreme} ({:.3} %) | first print at 5 %: {} | went on {}\nbook at send-1, age {} ms (stamped {} ms from the first 3 % print): best {} stop {:.8}\n$ from the best to the extreme {:.0}, to the stop {:.0}, between {:.0} (log10 {:.3}); $ within 2 % {:.0}",
            l.coin,
            l.sd,
            l.phase,
            l.send,
            l.blow,
            l.reference,
            l.extreme,
            move_pct(extreme),
            five.map_or_else(|| "none within 1 s".to_string(), |x| format!("{} ms after the send at {}", x.0 - l.send, x.1)),
            l.went,
            l.book.age,
            l.book.at - l.book.age - l.t_blow,
            l.book.best,
            l.book.stop,
            l.book.to_extreme,
            l.book.to_stop,
            l.book.usd,
            l.book.behind.unwrap_or(f64::NAN),
            l.book.depth.unwrap_or(f64::NAN),
        );
        out.push_str("ms from the send: low high\n");
        let near: Vec<&(i64, f64)> = prints
            .iter()
            .filter(|x| x.0 >= l.send - 12 && x.0 <= l.send + 12)
            .collect();
        for c in near.chunk_by(|a, b| a.0 == b.0) {
            let lo = c.iter().map(|x| x.1).fold(f64::INFINITY, f64::min);
            let hi = c.iter().map(|x| x.1).fold(f64::NEG_INFINITY, f64::max);
            if let Some(first) = c.first() {
                let _ = writeln!(out, "  {:>4} {lo} {hi}", first.0 - l.send);
            }
        }
    }
    out
}

fn build(a: &Args) -> Result<Vec<Lot>> {
    let orders = read_orders(&a.runs)?;
    let stops = read_stops(&a.runs, SMALL)?;
    let days = read_days(&a.days)?;
    let filled: HashMap<(u32, u32, &str, i8, i64), &Order> = orders
        .iter()
        .filter(|o| o.filled)
        .map(|o| ((o.cell, o.phase, o.coin.as_str(), o.sd, o.t_gone), o))
        .collect();
    let mut five: HashMap<(u32, &str, i8), Vec<i64>> = HashMap::new();
    for o in orders.iter().filter(|o| o.cell == BIG) {
        five.entry((o.phase, o.coin.as_str(), o.sd))
            .or_default()
            .push(o.t_blow);
    }
    let (head, lines) = tsv::open(&a.wide)?;
    let at = tsv::places(&head, ["sym", "t_blow"])?;
    let mut blows = Vec::new();
    for line in lines {
        let line = line?;
        let [sym, t] = tsv::fields(&line, &at)?;
        blows.push((tsv::parse::<i64>(t)?, sym.to_string()));
    }
    blows.sort();
    let ages: HashMap<String, i64> = serde_like(&a.ages)?;
    let mut out = Vec::new();
    for (cell, key, p_in) in read_entries(&a.walk)? {
        let (phase, coin, sd, t_in) = &key;
        let Some(o) = filled.get(&(cell, *phase, coin.as_str(), *sd, *t_in)) else {
            continue;
        };
        if *t_in > o.t_blow + QUICK_MS || o.blow >= 5.0 {
            continue;
        }
        let send = o.t_order - FLIGHT_MS;
        let r_pct = *stops
            .get(&key)
            .with_context(|| format!("no stop for {coin} at {t_in}"))?;
        let day = o.t_order.div_euclid(DAY_MS);
        let before = days.get(&(coin.clone(), day - 1));
        let from = blows.partition_point(|b| b.0 < send - 60_000);
        let others: BTreeSet<&str> = blows
            .iter()
            .skip(from)
            .take_while(|b| b.0 < send)
            .filter(|b| b.1 != *coin)
            .map(|b| b.1.as_str())
            .collect();
        out.push(Lot {
            phase: *phase,
            coin: coin.clone(),
            sd: *sd,
            send,
            t_blow: o.t_blow,
            t_in: *t_in,
            p_in,
            reference: o.reference,
            extreme: o.extreme,
            blow: o.blow,
            r_pct,
            went: five
                .get(&(*phase, coin.as_str(), *sd))
                .is_some_and(|t| t.iter().any(|&t| t >= send && t <= o.t_order + ON_MS)),
            fine: before.is_some_and(|d| d.1 / o.price < WIDE_STEP),
            step_pct: before.map_or(f64::NAN, |d| 100.0 * d.1 / o.price),
            day_usd: before.map_or(f64::NAN, |d| d.0),
            storm: n(others.len()),
            age_days: ages
                .get(coin)
                .map_or(f64::NAN, |&t| f(send - t) / f(DAY_MS)),
            book: Book::default(),
        });
    }
    ensure!(!out.is_empty(), "no lot of the object");
    out.sort_by(|a, b| (a.t_in, &a.coin, a.phase).cmp(&(b.t_in, &b.coin, b.phase)));
    Ok(out)
}

/// The flat `{"COIN": ms, ..}` of the listing times.
fn serde_like(path: &Path) -> Result<HashMap<String, i64>> {
    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    text.trim()
        .trim_start_matches('{')
        .trim_end_matches('}')
        .split(',')
        .map(|pair| {
            let (k, v) = pair
                .split_once(':')
                .with_context(|| format!("no colon in {pair}"))?;
            Ok((
                k.trim().trim_matches('"').to_string(),
                v.trim().parse().with_context(|| format!("not ms: {v}"))?,
            ))
        })
        .collect()
}

/// Writes the tables; returns the lots a grid and step 1's difference with its band.
pub fn run(a: &Args) -> Result<String> {
    let mut lots = build(a)?;
    let cost = read_books(a, &mut lots)?;
    std::fs::create_dir_all(&a.out)?;
    let save = |name: &str, text: String| std::fs::write(a.out.join(name), text);
    save("object.tsv", object(&lots))?;
    save("blind.tsv", blind(&lots, &cost))?;
    let steps = step1(&lots);
    let main = steps.lines().nth(1).unwrap_or_default().to_string();
    save("step1.tsv", steps)?;
    save("hand.txt", by_hand(&a.tape, &lots))?;
    let money = money::run(a, &lots)?;
    let mut per = String::from("coin\tsd\tgrid\tsend\tt_blow\tblow\tfine\twent\tbook\tfar\tbook_age\tusd_behind\tbehind\tdepth2\n");
    for l in &lots {
        let _ = writeln!(
            per,
            "{}\t{}\t{}\t{}\t{}\t{:.3}\t{}\t{}\t{}\t{}\t{}\t{:.0}\t{}\t{:.0}",
            l.coin,
            l.sd,
            l.phase,
            l.send,
            l.t_blow,
            l.blow,
            u8::from(l.fine),
            u8::from(l.went),
            u8::from(l.book.have),
            u8::from(l.book.far),
            l.book.age,
            l.book.usd,
            l.book
                .behind
                .map_or_else(|| "-".to_string(), |x| format!("{x:.4}")),
            l.book.depth.unwrap_or(f64::NAN),
        );
    }
    save("lots.tsv", per)?;
    Ok(format!(
        "{:.2} lots a grid; bar {BAR} points; step 1: {main}\n{money}",
        n(lots.len()) / GRIDS
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_difference_takes_each_cell_s_level_out() {
        // two cells at different levels; in each the lower third goes on, the upper does not
        let rows = [
            (0, 0, [1.0, 0.0, 0.0], 1.0),
            (0, 0, [0.0, 0.0, 0.0], 0.5),
            (0, 0, [0.0, 1.0, 0.0], 0.0),
            (0, 3, [1.0, 0.0, 0.0], 0.6),
            (0, 3, [0.0, 0.0, 0.0], 0.3),
            (0, 3, [0.0, 1.0, 0.0], 0.0),
        ];
        assert!((difference(&rows, &[1.0]) - 0.8).abs() < 1e-12);
    }

    #[test]
    fn the_listing_times_are_read() {
        let dir = std::env::temp_dir().join(format!("behind-ages-{}", std::process::id()));
        std::fs::write(&dir, "{\"A\": 5, \"B\": 7}").ok();
        let got = serde_like(&dir).unwrap_or_default();
        std::fs::remove_file(&dir).ok();
        assert_eq!((got.get("A"), got.get("B")), (Some(&5), Some(&7)));
    }
}
