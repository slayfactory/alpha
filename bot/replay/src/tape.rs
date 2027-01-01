//! The two stores, read by the engine's own readers: the tick store (a coin's day and the day before it) and the book store (spec 11.4).

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use alpha::wickentry::blowlist::grid_step;
use alpha::wickentry::book::store::{self, LevelAsk, Stored};
use alpha::wickwalk::tape::{CoinTape, DAY_MS};
use alpha_bot::main_loop::Depth;
use alpha_bot::sim::{Book, NoBook};
use alpha_bot::types::{left_out, Coin, Print, Px, Qty, Side, Usd};
use anyhow::{ensure, Context, Result};
use sitecount::book::through_tape;

use crate::grid::{self, Grid};
use crate::rows::Tape;

const HOUR_MS: i64 = 3_600_000;
/// A book older than this is none (spec 11.4).
const MAX_AGE_MS: i64 = 2_000;
/// 16A.13: no print on any connection for this long.
const SILENT_MS: i64 = 1_000;
/// Warm-up before midnight: over the 240 minutes of the still rule, which hold the 1 040 s of the MACD.
const WARM_MS: i64 = 261 * 60_000;

/// The first day the study has not seen: opened one at a time, by name, for step (a) alone.
pub const CLOSED_FROM: &str = "2026-12-31";

/// The epoch day of `2026-04-14`. Only days the study has seen are read: 1 February - 30 December 2026. `opened`: the one later
/// day `day.sh` names for its own call (`TK1129_DRY_DAY`), to set the robot's record beside the backtest of the same day.
pub fn day_of(date: &str, opened: Option<&str>) -> Result<i64> {
    let dry = date >= CLOSED_FROM && opened == Some(date);
    ensure!(
        dry || ("2026-02-01"..CLOSED_FROM).contains(&date),
        "{date}: a closed day"
    );
    let d = chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").context("not a date")?;
    let epoch = chrono::NaiveDate::default();
    Ok((d - epoch).num_days())
}

/// The contracts of the tick store, in the order of their names: a coin's index is its place.
pub fn coins(store: &Path) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(store).with_context(|| format!("{}", store.display()))? {
        let e = e?;
        if e.path().is_dir() {
            out.push(e.file_name().to_string_lossy().into_owned());
        }
    }
    out.sort();
    Ok(out)
}

pub struct CoinDay {
    /// From the warm-up before the day's midnight to the day's end.
    pub prints: Vec<Print>,
    /// The price step of the day before (spec 1.1, 1.2), of the day itself where there is none.
    pub step: Px,
    /// The day before has prints (spec 16A.3: without it the bot does not trade).
    pub whole: bool,
    /// The coarsest quantity every print of the two days is a multiple of.
    pub lot: Qty,
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "1e-8 fixed point of a price or a quantity, far inside f64"
)]
pub fn e8(v: f64) -> i64 {
    (v * 1e8).round() as i64
}

#[allow(
    clippy::cast_precision_loss,
    reason = "a price or a quantity in 1e-8, far inside f64"
)]
pub fn real(v: i64) -> f64 {
    v as f64 / 1e8
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// `None`: the coin has no print of that day.
pub fn load(tape: &Path, sym: &str, id: Coin, day: i64) -> Option<CoinDay> {
    let (before, start) = ((day - 1) * DAY_MS, day * DAY_MS);
    let mut source = CoinTape::with_last_day(tape, sym, day);
    let (s, usd, bm) = source.slice_usd_bm(before, start + DAY_MS, start);
    let split = s.t.partition_point(|&t| t < start);
    if split == s.t.len() {
        return None;
    }
    let prior = s.pe8.get(..split).unwrap_or_default();
    let step = if prior.is_empty() {
        grid_step(s.pe8.get(split..).unwrap_or_default())
    } else {
        grid_step(prior)
    };
    let mut lot = 0;
    let mut prints = Vec::new();
    for (n, (((&t_ms, &px), &usd), &bm)) in s.t.iter().zip(&s.pe8).zip(&usd).zip(&bm).enumerate() {
        // The store keeps `price x quantity`; a quantity has at most five decimals.
        let qty = (e8(usd / real(px)) + 500).div_euclid(1_000) * 1_000;
        lot = gcd(lot, qty);
        if t_ms >= start - WARM_MS {
            prints.push(Print {
                coin: id,
                px,
                qty,
                t_ms,
                id: n as u64,
                taker_buy: !bm,
            });
        }
    }
    Some(CoinDay {
        prints,
        step,
        whole: !prior.is_empty(),
        lot,
    })
}

/// The prints of the store as the names of `rows.rs` ask them, a coin's day loaded once.
pub struct StoreTape {
    store: PathBuf,
    days: HashMap<(String, i64), Option<CoinDay>>,
    books: Vec<PathBuf>,
    walks: HashMap<String, Books>,
    /// The coins the program did not hear that day, beside its own names.
    deaf_to: BTreeSet<String>,
    /// day -> the stretches of a second or more with no print of any coin, from the warm-up before it.
    quiet: HashMap<i64, Vec<(i64, i64)>>,
}

impl StoreTape {
    /// `books`: the book stores the replay priced with; none = market exits are held to the prints alone.
    pub fn new(store: &Path, books: Vec<PathBuf>) -> Self {
        StoreTape {
            store: store.to_path_buf(),
            days: HashMap::new(),
            books,
            walks: HashMap::new(),
            deaf_to: BTreeSet::new(),
            quiet: HashMap::new(),
        }
    }

    /// The coins of the living list the program did not hear: no silence is judged by their prints.
    #[must_use]
    pub fn deaf_to(mut self, coins: BTreeSet<String>) -> Self {
        self.deaf_to = coins;
        self
    }

    fn day(&mut self, coin: &str, ms: i64) -> Option<&CoinDay> {
        let day = ms.div_euclid(DAY_MS);
        self.days
            .entry((coin.to_string(), day))
            .or_insert_with(|| load(&self.store, coin, Coin(0), day))
            .as_ref()
    }

    fn times(&mut self, coin: &str, from: i64, to: i64) -> Option<Vec<i64>> {
        let prints = &self.day(coin, to)?.prints;
        let first = prints.partition_point(|p| p.t_ms < from);
        let inside = prints.iter().skip(first).take_while(|p| p.t_ms <= to);
        Some(inside.map(|p| p.t_ms).collect())
    }
}

impl StoreTape {
    /// Every coin of the store the bot listens to, read once a day, a bit a ms: the same claim asked a hundred times reads nothing again.
    fn gaps(&mut self, day: i64) -> Option<&Vec<(i64, i64)>> {
        if !self.quiet.contains_key(&day) {
            let start = day * DAY_MS - WARM_MS;
            let mut heard = vec![0u64; usize::try_from((DAY_MS + WARM_MS) / 64 + 1).ok()?];
            let all = coins(&self.store).ok()?;
            let listened = |c: &String| !left_out(c) && !self.deaf_to.contains(c);
            for coin in all.into_iter().filter(listened) {
                let Some(d) = load(&self.store, &coin, Coin(0), day) else {
                    continue;
                };
                for p in &d.prints {
                    let at = usize::try_from(p.t_ms - start).unwrap_or(0);
                    if let Some(word) = heard.get_mut(at / 64) {
                        *word |= 1 << (at % 64);
                    }
                }
            }
            let mut gaps = Vec::new();
            let mut last = None;
            let mut ms = start;
            for word in heard {
                let mut left = word;
                while left != 0 {
                    let t = ms + i64::from(left.trailing_zeros());
                    if let Some(l) = last.filter(|l| t - l >= SILENT_MS) {
                        gaps.push((l, t));
                    }
                    last = Some(t);
                    left &= left - 1;
                }
                ms += 64;
            }
            self.quiet.insert(day, gaps);
        }
        self.quiet.get(&day)
    }
}

/// Whether the times hold a gap of a silence or more.
fn quiet(times: &mut [i64]) -> bool {
    times.sort_unstable();
    times
        .windows(2)
        .any(|w| matches!(w, [a, b] if b - a >= SILENT_MS))
}

impl Tape for StoreTape {
    /// Read and dropped: every coin of the exchange's file is asked once, and kept days would not fit.
    fn grid(&mut self, coin: &str, ms: i64, tick: Option<i64>) -> Option<Grid> {
        let day = ms.div_euclid(DAY_MS);
        let d = load(&self.store, coin, Coin(0), day)?;
        let own = d.prints.iter().filter(|p| p.t_ms >= day * DAY_MS);
        let prints: Vec<(i64, i64)> = own.map(|p| (p.t_ms, p.px)).collect();
        (!prints.is_empty()).then(|| grid::read(&prints, tick))
    }

    fn range(&mut self, coin: &str, from: i64, to: i64) -> Option<(i64, i64)> {
        let prints = &self.day(coin, to)?.prints;
        let first = prints.partition_point(|p| p.t_ms < from);
        prints
            .iter()
            .skip(first)
            .take_while(|p| p.t_ms <= to)
            .fold(None, |r, p| {
                let (low, high) = r.unwrap_or((p.px, p.px));
                Some((low.min(p.px), high.max(p.px)))
            })
    }

    fn whole_before(&mut self, coin: &str, ms: i64) -> Option<bool> {
        self.day(coin, ms).map(|d| d.whole)
    }

    fn first_from(&mut self, coin: &str, ms: i64) -> Option<i64> {
        let prints = &self.day(coin, ms)?.prints;
        let first = prints.partition_point(|p| p.t_ms < ms);
        prints.get(first).map(|p| p.t_ms)
    }

    fn passed(&mut self, coin: &str, side: Side, px: i64, step: i64, ms: i64) -> Option<bool> {
        let prints = &self.day(coin, ms)?.prints;
        let first = prints.partition_point(|p| p.t_ms < ms);
        let past = px + side.sign() * step;
        Some(
            prints
                .iter()
                .skip(first)
                .take_while(|p| p.t_ms == ms)
                .any(|p| p.taker_buy == (side == Side::Long) && !side.worse(p.px, past)),
        )
    }

    fn silent(&mut self, from: i64, to: i64) -> Option<bool> {
        let (from, to) = (from - SILENT_MS, to);
        let mut heard = Vec::new();
        for coin in ["ZECUSDT", "NEARUSDT", "TAOUSDT"] {
            heard.extend(self.times(coin, from, to)?);
        }
        if !quiet(&mut heard) {
            return Some(false);
        }
        // The three were quiet for a second: every other coin has to be too.
        let gaps = self.gaps(to.div_euclid(DAY_MS))?;
        Some(gaps.iter().any(|&(a, b)| a >= from && b <= to))
    }

    fn run_up(&mut self, coin: &str, ms: i64) -> Vec<(i64, i64, i64)> {
        let Some(day) = self.day(coin, ms) else {
            return Vec::new();
        };
        let to = day.prints.partition_point(|p| p.t_ms < ms);
        let from = day.prints.partition_point(|p| p.t_ms < ms - 1_000);
        let prints = day.prints.iter().enumerate().skip(from.saturating_sub(1));
        prints
            .take((to + 1).saturating_sub(from.saturating_sub(1)))
            .map(|(n, p)| (i64::try_from(n).unwrap_or(0), p.t_ms, p.px))
            .collect()
    }

    fn market(&mut self, coin: &str, side: Side, coins: i64, ms: i64) -> Option<Vec<i64>> {
        if self.books.is_empty() {
            return None;
        }
        // A long is sold to sellers' prints.
        let tape = self
            .day(coin, ms)?
            .prints
            .iter()
            .rev()
            .skip_while(|p| p.t_ms > ms)
            .take_while(|p| p.t_ms == ms)
            .find(|p| p.taker_buy != (side == Side::Long))?
            .px;
        let dirs = &self.books;
        let walk = self
            .walks
            .entry(coin.to_string())
            .or_insert_with(|| Books::new(dirs.clone(), coin));
        let mut prices = vec![tape];
        if let Some(px) = walk.sale(Coin(0), side, coins, ms, tape) {
            // Never better than the print (`sim.rs`).
            prices.push(if side.worse(px, tape) { px } else { tape });
        }
        Some(prices)
    }
}

/// The book the replay prices with; `whole` hears the size of a sent order.
pub trait Walk: Book {
    /// The coins of the side's order at the size of 8.1: what the engine walks the book with.
    fn whole(&mut self, _side: Side, _coins: Qty) {}
}

impl Walk for NoBook {}

/// Where a stop lies farther from the best price than this, the book says nothing (spec 8.3).
const FAR_STOP: f64 = 0.10;

/// One coin's books: the hour files of several stores (each holds the windows its study asked for), the last hour kept.
pub struct Books {
    dirs: Vec<PathBuf>,
    coin: String,
    hour: Option<(i64, Vec<Stored>)>,
    /// Hour files that are there and could not be read or asked.
    pub failed: usize,
    /// Moments no store holds.
    pub absent: usize,
    /// Price every market exit for the whole size of its send, long and short, as the engine does (spec 11.4), not for what is left to sell.
    pub as_engine: bool,
    size: [Qty; 2],
}

impl Books {
    pub fn new(dirs: Vec<PathBuf>, coin: &str) -> Self {
        Books {
            dirs,
            coin: coin.to_string(),
            hour: None,
            failed: 0,
            absent: 0,
            as_engine: false,
            size: [0, 0],
        }
    }

    /// The store whose windows hold the moment.
    fn at(&mut self, ms: i64) -> Option<&Stored> {
        let hour = ms.div_euclid(HOUR_MS);
        if self.hour.as_ref().is_none_or(|h| h.0 != hour) {
            let mut open = Vec::new();
            for dir in &self.dirs {
                let Ok(path) = store::path(dir, &self.coin, hour) else {
                    continue;
                };
                if path.exists() {
                    match Stored::open(&path) {
                        Ok(s) => open.push(s),
                        Err(_) => self.failed += 1,
                    }
                }
            }
            self.hour = Some((hour, open));
        }
        let found = self
            .hour
            .as_ref()
            .and_then(|h| h.1.iter().find(|s| store::covered(&s.cover, ms)));
        if found.is_none() {
            self.absent += 1;
        }
        found
    }
}

impl Walk for Books {
    fn whole(&mut self, side: Side, coins: Qty) {
        if let Some(s) = self.size.get_mut(usize::from(side == Side::Short)) {
            *s = coins;
        }
    }
}

impl Book for Books {
    fn sale(&mut self, _: Coin, side: Side, qty: Qty, at_ms: i64, tape: Px) -> Option<Px> {
        let answer = self.at(at_ms)?.answer(&[at_ms]);
        let Ok(answer) = answer else {
            self.failed += 1;
            return None;
        };
        let book = answer.into_iter().next()?.book?;
        if book.age > MAX_AGE_MS {
            return None;
        }
        let sd = if side == Side::Long { 1 } else { -1 };
        let whole = self.size.get(usize::from(side == Side::Short)).copied();
        let qty = match whole {
            Some(w) if self.as_engine => w.max(qty),
            _ => qty,
        };
        Some(e8(through_tape(
            &book,
            sd,
            real(qty),
            Some(real(tape)),
            0.0,
        )))
    }
}

/// The $ between the blow's extreme and our stop, both included, in the last book stamped before the send (spec 8.3), asked as the engine asks
/// it (`looks/src/riskset/books.rs`).
pub struct StoreDepth(pub Books);

impl StoreDepth {
    fn usd(&mut self, side: Side, extreme: Px, stop: Px, at: i64) -> Option<Usd> {
        let bid = side == Side::Long;
        let stored = self.0.at(at)?;
        let book = stored.answer(&[at]).ok()?.into_iter().next()?.book?;
        let (best, sd) = if bid {
            (book.bid, 1.0)
        } else {
            (book.ask, -1.0)
        };
        let to = |price: f64| {
            let ask = LevelAsk { t: at, price, bid };
            stored.bound_usd(&[ask]).ok()?.into_iter().next()?
        };
        let (near, far) = (to(real(extreme) * (1.0 + sd * 1e-9))?, to(real(stop))?);
        ((real(stop) / best - 1.0).abs() <= FAR_STOP).then(|| e8((far - near).max(0.0)))
    }
}

impl Depth for StoreDepth {
    fn behind(&mut self, _: Coin, side: Side, extreme: Px, stop: Px, sig_ms: i64) -> Option<Usd> {
        self.usd(side, extreme, stop, sig_ms - 1)
    }
}
