//! The tape of one coin from the tick store, with the Python rules of `coin_fit.CoinTape.slice` / `levers.CoinTape2.slice2`: days 12.12.2025 – 13.11.2026 only (a day outside is missing and "the day after is never read"),
//! a missing or unreadable day makes the slice incomplete (`ok = false`) when the day ends after `need_a`, no day at all gives an empty slice. The decoder is `xgrid::xcols::read_day_into`, the second reader of a `.tk` file
//! beside the engine's proven `read_day_file` (the port of `ev_tape.read_day_file`): the same files refused, the same prints, buffers reused across days, the notionals only for a tape that was asked for them.

use super::num::f64_from_i64;
use crate::breakout::xgrid::xcols::{date_of_day, read_day_into, Day, DayBuf};
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, Ordering};

pub const DAY_MS: i64 = 86_400_000;
/// 2025-12-12 (`coin_fit.FIRST_DATE`) as an epoch day.
pub const DAY0: i64 = 20_434;
/// 2026-11-13 (`coin_fit.LAST_DATE`) as an epoch day: the day after is never read.
pub const DAY1: i64 = 20_770;
/// The tick store of the research (`coin_fit.ROOT`).
pub const ROOT: &str = "/data/p42-tk599/tick-store";

/// The last readable day of this process: `DAY1`, or later when the month of the pass ends after it (month C, 14.11 - 18.12.2026, TK-1125).
static LAST_DAY: AtomicI64 = AtomicI64::new(DAY1);

/// The last readable day for a pass whose month ends at `month_ms1` (exclusive): `max(DAY1, last day of the month)`, so every month that ends on or before 13.11.2026 (A, B) reads exactly the days it read before.
pub fn last_day_for(month_ms1: i64) -> i64 {
    DAY1.max((month_ms1 - 1).div_euclid(DAY_MS))
}

/// Yesterday (UTC) as an epoch day: the last day a study may open (В-400, the owner's word «по вчера»).
pub fn yesterday() -> i64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.map_or(0, |d| i64::try_from(d.as_secs() / 86_400).unwrap_or(0) - 1)
}

/// The first readable day of this process: `DAY0`, or an earlier one the run names (`--tape-from`, TK-1125's reading of 2025).
static FIRST_DAY: AtomicI64 = AtomicI64::new(DAY0);

/// The first readable day of this process now (an epoch day).
pub fn first_readable_day() -> i64 {
    FIRST_DAY.load(Ordering::Relaxed)
}

/// `--tape-from` with `--owner-word`: once, before any tape is read. A day before `DAY0` lies in days nobody has opened, and the
/// owner's word alone opens them; without `--tape-from` nothing changes.
pub fn open_from(first: Option<chrono::NaiveDate>, word: Option<&str>) -> anyhow::Result<()> {
    let Some(first) = first else {
        return Ok(());
    };
    let day = first
        .signed_duration_since(chrono::NaiveDate::default())
        .num_days();
    if day < DAY0 {
        anyhow::ensure!(
            word.is_some_and(|w| !w.trim().is_empty()),
            "days before 12.12.2025 are opened by the owner's word alone (--owner-word)"
        );
        println!(
            "tape from {first}, the owner's word: {}",
            word.unwrap_or_default()
        );
        FIRST_DAY.fetch_min(day, Ordering::Relaxed);
    }
    Ok(())
}

/// The last readable day of this process now (an epoch day): `DAY1` or the lifted one; the retune driver's tape guard reads it.
pub fn last_readable_day() -> i64 {
    LAST_DAY.load(Ordering::Relaxed)
}

/// Lift the last readable day to the month's end (never lowers it); the entry engine and the cache builder call it once, before any tape is read.
pub fn extend_last_day_to_month(month_ms1: i64) {
    LAST_DAY.fetch_max(last_day_for(month_ms1), Ordering::Relaxed);
}

/// The days of one coin, decoded on demand; the days older than `d - 3` are dropped when a later day is asked (`coin_fit.CoinTape.day`).
pub struct CoinTape {
    root: PathBuf,
    sym: String,
    days: Vec<(i64, Option<Day>)>,
    /// the last readable day of THIS tape (`with_last_day`); `None` = the process-wide `LAST_DAY` (a pass that runs the blocks of different months at once cannot share one global)
    last_day: Option<i64>,
    /// set by the first call that reads the notionals: from then on the days are decoded with `v`
    want_v: bool,
    buf: DayBuf,
    /// the vectors of the dropped days, decoded into again
    spare: Vec<Day>,
}

/// The prints of `[a, b)` (`t` ms, `pe8` price ×1e8) and whether every day of the span from `need_a` on was readable.
pub struct Slice {
    pub t: Vec<i64>,
    pub pe8: Vec<i64>,
    pub ok: bool,
}

impl CoinTape {
    pub fn new(root: impl Into<PathBuf>, sym: &str) -> CoinTape {
        CoinTape {
            root: root.into(),
            sym: sym.to_string(),
            days: Vec::new(),
            last_day: None,
            want_v: false,
            buf: DayBuf::default(),
            spare: Vec::new(),
        }
    }

    /// The tape with its own last readable day (an epoch day) instead of the process-wide one: the retune driver runs the coin jobs of several blocks at once, each block with the last day its month had in the sequential run.
    pub fn with_last_day(root: impl Into<PathBuf>, sym: &str, last_day: i64) -> CoinTape {
        CoinTape {
            last_day: Some(last_day),
            ..CoinTape::new(root, sym)
        }
    }

    fn day(&mut self, d: i64) -> Option<&Day> {
        let last = self
            .last_day
            .unwrap_or_else(|| LAST_DAY.load(Ordering::Relaxed));
        if d < first_readable_day() || d > last {
            return None;
        }
        match self.days.iter().position(|(x, _)| *x == d) {
            None => {
                for (x, old) in &mut self.days {
                    if *x < d - 3 {
                        self.spare.extend(old.take());
                    }
                }
                self.days.retain(|(x, _)| *x >= d - 3);
                let r = self.read(d);
                self.days.push((d, r));
            }
            // a day decoded before the notionals were asked for is decoded again, with them
            Some(i) => {
                let lean = |x: &Day| x.v.len() != x.t.len();
                let day = self.days.get(i).and_then(|(_, r)| r.as_ref());
                if self.want_v && day.is_some_and(lean) {
                    let old = self.days.get_mut(i).and_then(|(_, r)| r.take());
                    self.spare.extend(old);
                    let r = self.read(d);
                    if let Some(e) = self.days.get_mut(i) {
                        e.1 = r;
                    }
                }
            }
        }
        self.days
            .iter()
            .find(|(x, _)| *x == d)
            .and_then(|(_, r)| r.as_ref())
    }

    /// Day `d` of the store, decoded into the vectors of a dropped day when there is one (`None`: no file or a refused one).
    fn read(&mut self, d: i64) -> Option<Day> {
        let date = date_of_day(d);
        let path = self
            .root
            .join(&self.sym)
            .join(format!("{}-{}.tk", self.sym, date));
        let mut day = self.spare.pop().unwrap_or_else(|| Day {
            t: Vec::new(),
            p: Vec::new(),
            v: Vec::new(),
            bm: Vec::new(),
        });
        match read_day_into(&path, d, self.want_v, &mut self.buf, &mut day) {
            Some(()) => Some(day),
            None => {
                self.spare.push(day);
                None
            }
        }
    }

    /// `slice2(a, b, need_a)`: the prints with `a <= t < b` over every day the span touches.
    pub fn slice(&mut self, a: i64, b: i64, need_a: i64) -> Slice {
        self.slice_inner(a, b, need_a, None)
    }

    /// `slice` and the notional of every print (`price x quantity`, $) beside it, for the liquidity labels (В-352): the slice itself is the one of `slice`, bit for bit.
    pub fn slice_usd(&mut self, a: i64, b: i64, need_a: i64) -> (Slice, Vec<f64>) {
        self.want_v = true;
        let mut v = Vec::new();
        let s = self.slice_inner(a, b, need_a, Some(&mut v));
        (s, v)
    }

    /// `slice_usd` and the aggressor flag of every print beside it (`true`: the buyer was the maker, a sell hit the bid), for the fill realism of TK-1125: the slice and the notionals are the ones of `slice_usd`, bit for bit.
    pub fn slice_usd_bm(&mut self, a: i64, b: i64, need_a: i64) -> (Slice, Vec<f64>, Vec<bool>) {
        self.want_v = true;
        let mut v = Vec::new();
        let mut m = Vec::new();
        let s = self.slice_inner_bm(a, b, need_a, Some(&mut v), Some(&mut m));
        (s, v, m)
    }

    fn slice_inner(&mut self, a: i64, b: i64, need_a: i64, usd: Option<&mut Vec<f64>>) -> Slice {
        self.slice_inner_bm(a, b, need_a, usd, None)
    }

    fn slice_inner_bm(
        &mut self,
        a: i64,
        b: i64,
        need_a: i64,
        mut usd: Option<&mut Vec<f64>>,
        mut bm: Option<&mut Vec<bool>>,
    ) -> Slice {
        let mut t = Vec::new();
        let mut pe8 = Vec::new();
        let mut ok = true;
        let mut any = false;
        for d in a.div_euclid(DAY_MS)..=(b - 1).div_euclid(DAY_MS) {
            match self.day(d) {
                None => {
                    if d * DAY_MS + DAY_MS > need_a {
                        ok = false;
                    }
                }
                Some(x) => {
                    any = true;
                    let i = x.t.partition_point(|&v| v < a);
                    let j = x.t.partition_point(|&v| v < b);
                    t.extend_from_slice(x.t.get(i..j).unwrap_or(&[]));
                    pe8.extend_from_slice(x.p.get(i..j).unwrap_or(&[]));
                    if let Some(u) = usd.as_deref_mut() {
                        u.extend_from_slice(x.v.get(i..j).unwrap_or(&[]));
                    }
                    if let Some(m) = bm.as_deref_mut() {
                        m.extend_from_slice(x.bm.get(i..j).unwrap_or(&[]));
                    }
                }
            }
        }
        if !any {
            return Slice {
                t: Vec::new(),
                pe8: Vec::new(),
                ok: false,
            };
        }
        Slice { t, pe8, ok }
    }

    /// The traded notional ($, the sum of `price x quantity`) of the prints with `a <= t < b` over every day the span touches, without keeping the prints, and whether every day of the span from `need_a` on was readable
    /// (the rule of `slice`; no day at all is `false`). An empty span (`b <= a`) is `(0, true)`. The liquidity labels' hold window can span days (В-352).
    pub fn usd(&mut self, a: i64, b: i64, need_a: i64) -> (f64, bool) {
        if b <= a {
            return (0.0, true);
        }
        self.want_v = true;
        let mut sum = 0.0;
        let mut ok = true;
        let mut any = false;
        for d in a.div_euclid(DAY_MS)..=(b - 1).div_euclid(DAY_MS) {
            match self.day(d) {
                None => {
                    if d * DAY_MS + DAY_MS > need_a {
                        ok = false;
                    }
                }
                Some(x) => {
                    any = true;
                    sum += sum_usd(&x.t, &x.v, a, b);
                }
            }
        }
        (sum, ok && any)
    }
}

/// The sum of `v` over the prints with `a <= t < b` (`t` sorted, `v` aligned with it).
pub fn sum_usd(t: &[i64], v: &[f64], a: i64, b: i64) -> f64 {
    let i = t.partition_point(|&x| x < a);
    let j = t.partition_point(|&x| x < b);
    v.get(i..j).map_or(0.0, |s| s.iter().sum())
}

fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// `coin_fit.tick_of`: the gcd of the differences of the distinct prices among the first 200 000 prints of `pe8` (price ×1e8), as a price; `1e-8` when fewer than two distinct prices. The gcd of the differences of the sorted distinct prices is the
/// gcd of the differences of every price from the first one (the same set of multiples), so no sort and no copy: one pass that stops at gcd 1.
pub fn tick_of(pe8: &[i64]) -> f64 {
    let head = pe8.get(..200_000).unwrap_or(pe8);
    let Some(&first) = head.first() else {
        return 1e-8;
    };
    let mut g = 0i64;
    for &x in head {
        g = gcd(g, x - first);
        if g == 1 {
            break;
        }
    }
    f64_from_i64(g.max(1)) / 1e8
}
