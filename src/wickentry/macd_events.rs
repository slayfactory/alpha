//! TK-1125, decision card В-370: the MACD exit on EVENT bars (protocol `kb/task/TK-1125/macd-exit/event-bars-prereg.md`, note `kb/task/TK-1125/event-bars.md`; owner «а ты пробовал ивент дривен приколы?» ·
//! «что то около лопеса де прадо»). Only the bar changes: the histogram, rule P and the orders are those of `macd.rs`.
//!
//! Keys: `ck` the clock (`t` trades, `d` dollars, `f` the absolute signed taker $ since the bar opened, `p` the price `x` % away from the bar's open), `cs` the size (`t` / `d` / `f`: `k` times the coin's own mean
//! per 250 ms of the calibration hour; `p`: `x` in %). Without them the bars are the time bars of `macd.rs`.
//!
//! * A bar closes at the print that reaches the size; the next one opens with the next print. A silence closes nothing and no bar is filled: a bar exists only through its prints.
//! * Prints of one millisecond are read one by one in the tape's order: each may close a bar, and all such bars end at that millisecond.
//! * The calibration hour is `[anchor - 61 min, anchor - 1 min)`; `anchor` = the blow of the position's first order (a ladder: the position's first fill).
//! * The bars of a lot are built forward from the first print at or after `anchor - HIST_MS`; the decision of a bar is taken at its closing print, and the signal's order fills at the first print from then plus its delay.
//! * Warm-up: `macd::EVENT_WARM_MULT` x the slow period in bars closed before the fill's bar (the time bars keep their 40 x); a lot with fewer keeps its stop only (`Shape::kind` = `KIND_COLD`).

use std::collections::HashMap;
use std::sync::Arc;

use anyhow::{anyhow, bail, Result};

use crate::wickwalk::num::f64_from_i64;
use crate::wickwalk::tape::CoinTape;

/// The history a lot's event bars are built over before its anchor: 72 h.
pub const HIST_MS: i64 = 72 * 3_600_000;
/// The calibration hour ends this long before the anchor.
pub const CALIB_GAP_MS: i64 = 60_000;
pub const CALIB_MS: i64 = 3_600_000;
/// The unit the size is counted in: the mean per 250 ms.
const UNIT_MS: i64 = 250;
/// The buckets of the calibration hour.
const UNITS: i64 = CALIB_MS / UNIT_MS;
/// The first seconds after the fill whose bars are counted.
const AFTER_MS: i64 = 5_000;
const DAY_MS: i64 = 86_400_000;

/// What closes a bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Clock {
    /// the time bars of `macd.rs` (no key)
    Time,
    Trades,
    Dollars,
    Flow,
    Price,
}

/// The keys `ck` / `cs`: the clock and its size (`k`, or `x` % for the price clock).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EvCfg {
    pub clock: Clock,
    pub size: f64,
}

impl EvCfg {
    pub const OFF: EvCfg = EvCfg {
        clock: Clock::Time,
        size: 0.0,
    };

    /// A clock or a size was given (the pair is checked by `check`).
    #[must_use]
    pub fn on(&self) -> bool {
        self.clock != Clock::Time || self.size != 0.0
    }

    /// Takes the key `ck` / `cs`; `false` = not one of ours.
    pub fn set(&mut self, k: &str, v: &str) -> Result<bool> {
        match k {
            "ck" => {
                self.clock = match v {
                    "t" => Clock::Trades,
                    "d" => Clock::Dollars,
                    "f" => Clock::Flow,
                    "p" => Clock::Price,
                    _ => bail!("extras ck: the clock of the MACD's bars, t trades, d dollars, f signed flow, p price (no key = time)"),
                }
            }
            "cs" => {
                self.size = v
                    .parse::<f64>()
                    .ok()
                    .filter(|x| x.is_finite() && *x > 0.0)
                    .ok_or_else(|| {
                        anyhow!("extras cs: the size of an event bar, above 0 (ck=p: % of the price; else times the coin's mean per 250 ms)")
                    })?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// The keys as they are written (`;ck=d;cs=12`), for the name of a cell's base.
    #[must_use]
    pub fn keys(&self) -> String {
        let c = match self.clock {
            Clock::Time => return String::new(),
            Clock::Trades => "t",
            Clock::Dollars => "d",
            Clock::Flow => "f",
            Clock::Price => "p",
        };
        format!(";ck={c};cs={}", self.size)
    }

    /// The pair alone: both keys or none, and a price step below 100 %.
    pub fn check(&self) -> Result<()> {
        if self.on() && (self.clock == Clock::Time || self.size <= 0.0) {
            bail!("extras ck / cs: give both or none");
        }
        if self.clock == Clock::Price && self.size >= 100.0 {
            bail!("extras ck=p cs: a step of the price below 100 %");
        }
        Ok(())
    }
}

/// The time from the fill to the exit during which the last print stood against the lot (side `sd`, entry `p_in`), ms; `ie` = the fill print. A print holds until the next one, the last until the exit.
#[must_use]
pub fn loss_ms(t: &[i64], p: &[f64], ie: usize, sd: f64, p_in: f64, t_in: i64, t_out: i64) -> i64 {
    let tail = t.get(ie..).unwrap_or_default();
    let next = tail.iter().skip(1).copied().chain(std::iter::once(t_out));
    let mut sum = 0;
    for ((&tk, &pk), tn) in tail.iter().zip(p.get(ie..).unwrap_or_default()).zip(next) {
        let from = tk.max(t_in);
        if from >= t_out {
            break;
        }
        if sd * (pk - p_in) < 0.0 {
            sum += (tn.min(t_out) - from).max(0);
        }
    }
    sum
}

/// The prints of one coin from `HIST_MS` before a window on, rolled forward from window to window.
#[derive(Clone, Default)]
pub struct EventHist {
    pub t: Vec<i64>,
    pub p: Vec<f64>,
    pub v: Vec<f64>,
    /// the buyer was the maker: a seller's print
    pub bm: Vec<bool>,
    /// the span held, `[start, end)`
    pub(crate) start: i64,
    pub(crate) end: i64,
}

impl EventHist {
    /// Holds `[a, b)` at least: reads the new tail alone, and drops what is more than a day older than `a`.
    pub fn advance(&mut self, tape: &mut CoinTape, a: i64, b: i64) {
        if a < self.start || a > self.end {
            self.t.clear();
            self.p.clear();
            self.v.clear();
            self.bm.clear();
            (self.start, self.end) = (a, a);
        }
        if a - self.start > DAY_MS {
            let cut = self.t.partition_point(|&x| x < a);
            self.t.drain(..cut);
            self.p.drain(..cut);
            self.v.drain(..cut);
            self.bm.drain(..cut);
            self.start = a;
        }
        if b > self.end {
            let (s, v, bm) = tape.slice_usd_bm(self.end, b, self.end);
            self.t.extend_from_slice(&s.t);
            self.p.extend(s.pe8.iter().map(|&x| f64_from_i64(x) / 1e8));
            self.v.extend_from_slice(&v);
            self.bm.extend_from_slice(&bm);
            self.end = b;
        }
    }
}

/// The size of a bar of the lot anchored at `anchor`: `k` times the mean per 250 ms of the calibration hour (`Trades` prints, `Dollars` $, `Flow` the absolute signed $ of a 250-ms bucket, an empty bucket counting 0),
/// or the price step `x / 100`. `None` when the hour holds nothing.
#[must_use]
pub fn bar_size(h: &EventHist, anchor: i64, cfg: EvCfg) -> Option<f64> {
    if cfg.clock == Clock::Price {
        return Some(cfg.size / 100.0);
    }
    let from = anchor - CALIB_GAP_MS - CALIB_MS;
    let i = h.t.partition_point(|&x| x < from);
    let j = h.t.partition_point(|&x| x < anchor - CALIB_GAP_MS);
    let total = match cfg.clock {
        Clock::Trades => f64_from_i64(i64::try_from(j.saturating_sub(i)).ok()?),
        Clock::Dollars => h.v.get(i..j)?.iter().sum(),
        Clock::Flow => {
            let (mut total, mut net, mut cur) = (0.0f64, 0.0f64, 0i64);
            for ((&t, &usd), &sell) in
                h.t.get(i..j)?
                    .iter()
                    .zip(h.v.get(i..j)?)
                    .zip(h.bm.get(i..j)?)
            {
                let b = (t - from).div_euclid(UNIT_MS);
                if b != cur {
                    total += net.abs();
                    (net, cur) = (0.0, b);
                }
                net += if sell { -usd } else { usd };
            }
            total + net.abs()
        }
        Clock::Time | Clock::Price => return None,
    };
    let size = cfg.size * total / f64_from_i64(UNITS);
    (size > 0.0).then_some(size)
}

/// The closing prints of the bars built over the prints `from .. to`: every bar that reaches `size` (`Price`: a fraction of the bar's first price). The bar still open at `to` is not one.
#[must_use]
pub fn bar_closes(h: &EventHist, from: usize, to: usize, clock: Clock, size: f64) -> Vec<u32> {
    let to = to
        .min(h.t.len())
        .min(h.p.len())
        .min(h.v.len())
        .min(h.bm.len());
    let mut out = Vec::new();
    let (mut n, mut usd, mut net, mut open) = (0i64, 0.0f64, 0.0f64, 0.0f64);
    let (Some(p), Some(v), Some(bm)) = (h.p.get(from..to), h.v.get(from..to), h.bm.get(from..to))
    else {
        return out;
    };
    let Ok(first) = u32::try_from(from) else {
        return out;
    };
    for (((&x, &u), &sell), j) in p.iter().zip(v).zip(bm).zip(first..) {
        if n == 0 {
            open = x;
        }
        n += 1;
        usd += u;
        net += if sell { -u } else { u };
        let hit = match clock {
            Clock::Trades => f64_from_i64(n) >= size,
            Clock::Dollars => usd >= size,
            Clock::Flow => net.abs() >= size,
            // the relative tolerance of a step that is exactly `size` in decimals
            Clock::Price => (x - open).abs() >= open * size * (1.0 - 1e-9),
            Clock::Time => false,
        };
        if hit {
            out.push(j);
            (n, usd, net) = (0, 0.0, 0.0);
        }
    }
    out
}

/// What the event bars of one lot were (`Shape::COLS_EVENT`); `set` false = a lot of time bars.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EvState {
    pub set: bool,
    /// bars closed before the fill's bar
    pub warm: u32,
    /// bars closed in the 5 s after the fill, and in the last minute of the calibration hour
    pub bars5: u32,
    pub calm: u32,
}

/// `(anchor, clock, size bits)`: the bars of the lots that share it are built once.
type BarsKey = (i64, Clock, u64);

/// The event bars of one window's tape: the history, where the window's first print stands in it, the lots' anchors and the bars built.
pub struct EventMemo {
    pub(crate) hist: Arc<EventHist>,
    pub(crate) off: usize,
    /// by the lot's fill print in the window's tape (the engine sets it before it walks a lot; without one the fill's time)
    anchors: HashMap<usize, i64>,
    bars: HashMap<BarsKey, Arc<Vec<u32>>>,
    /// of the last lot asked
    pub(crate) last: EvState,
}

impl EventMemo {
    #[must_use]
    pub fn new(hist: Arc<EventHist>, off: usize) -> EventMemo {
        EventMemo {
            hist,
            off,
            anchors: HashMap::new(),
            bars: HashMap::new(),
            last: EvState::default(),
        }
    }

    pub fn set_anchor(&mut self, ie: usize, anchor: i64) {
        self.anchors.insert(ie, anchor);
    }

    /// The bars of the lot filled at print `ie` of the window's tape `t`: the index of the fill's bar and the closing prints (indices of the history). `None` = a lot without the history of `need` bars.
    pub(crate) fn lot(
        &mut self,
        t: &[i64],
        ie: usize,
        cfg: EvCfg,
        need: i64,
    ) -> Option<(i64, Arc<Vec<u32>>)> {
        self.last = EvState {
            set: true,
            ..EvState::default()
        };
        let te = *t.get(ie)?;
        let fill = self.off + ie;
        if self.hist.t.get(fill) != Some(&te) {
            return None;
        }
        let anchor = self.anchors.get(&ie).copied().unwrap_or(te);
        let size = bar_size(&self.hist, anchor, cfg)?;
        let (hist, off) = (&self.hist, self.off);
        let closes = self
            .bars
            .entry((anchor, cfg.clock, size.to_bits()))
            .or_insert_with(|| {
                let from = hist.t.partition_point(|&x| x < anchor - HIST_MS);
                Arc::new(bar_closes(hist, from, off + t.len(), cfg.clock, size))
            })
            .clone();
        let at = |j: u32| usize::try_from(j).ok().and_then(|j| hist.t.get(j)).copied();
        let before = |x: i64| closes.partition_point(|&j| at(j).is_some_and(|v| v < x));
        let b0 = closes.partition_point(|&j| usize::try_from(j).is_ok_and(|j| j < fill));
        self.last.warm = u32::try_from(b0).unwrap_or(u32::MAX);
        self.last.bars5 =
            u32::try_from(before(te + AFTER_MS + 1) - before(te + 1)).unwrap_or(u32::MAX);
        self.last.calm =
            u32::try_from(before(anchor - CALIB_GAP_MS) - before(anchor - 2 * CALIB_GAP_MS))
                .unwrap_or(u32::MAX);
        let b0 = i64::try_from(b0).ok()?;
        (b0 >= need).then_some((b0, closes))
    }
}
