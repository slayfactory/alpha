//! TK-1125 entry on a blow (keys `be` / `bw` / `bd` / `bl` / `bo` / `b2` / `bq` / `bb` / `ba`): one resting order at the extreme of a fast move, no ladder. The definition is the reference scan
//! (`kb/task/TK-1125/macd-exit/bank/scripts/react5.py` / `react7.py`; the bounce form `critic-bank/q6.py` on srv), owner «таймер мне совсем не нравится». Everything is read from event times, never a clock.
//!
//! * Blow (side `sd` = +1 buy): the print is `be` % or more below the last print at or before its time - `bw` (sell: above); the first one in `bq` ms of quiet of that coin and side (counted from the last blow, armed or not).
//! * Coin choice: the engine's own selector (the `k` wicks of the arm window and the hour rank `topn`) at the decision second of the blow print; the range gate `rg` and the approach-share gate are rung filters and are not applied.
//! * Delay form (`bb` = 0): the order rests at the extreme of the prints from the reference print to 50 ms before it is live (`bd` ms after the blow), `bo` % beyond it; it is not sent when the last print before it is live is
//!   already beyond the price; it lives `bl` ms from the moment it is live.
//! * Bounce form (`bb` > 0): from the blow on the running extreme `L` is followed; once a print is `bb` % or more back from `L`, the order is live at `L` (+ `bo`) 50 ms after that print; a print beyond `L` before then moves `L`
//!   and asks for a new bounce; it lives `bl` ms from the blow.
//! * Fill: the first print strictly beyond the price while the order is live (never a touch).
//! * Second order (`b2` > 0): `b2` % beyond the first, live 100 ms after the first fill, until the first lot's exit order is sent.
//!
//! Both forms give a list of fills the engine takes like rungs (`engine::gen_blow`): the same exits, stops and ledger rules as a ladder lot, with its own ledger (separate positions from the ladder).

use super::filter::tick_round;

/// The rung number of a blow lot in `Fill::rung` / `fills.tsv`: a ladder rung is below 100 (at most `LN_MAX_GEO`).
pub const BLOW_RUNG: usize = 100;
/// The second order of a blow (`b2`).
pub const BLOW_RUNG2: usize = 101;
/// The order is in the book this long after the last print it reads (the scan's 50 ms).
pub const FLIGHT_MS: i64 = 50;
/// The second order is live this long after the first fill.
pub const SECOND_DELAY_MS: i64 = 100;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlowCfg {
    /// the move that makes a blow, a fraction (`be` / 100); 0 = off
    pub x: f64,
    /// `bw`, ms
    pub win_ms: i64,
    /// `bd`, ms
    pub delay_ms: i64,
    /// `bl`, ms
    pub life_ms: i64,
    /// `bo`, a fraction beyond the extreme
    pub off: f64,
    /// `b2`, a fraction beyond the first order; 0 = no second order
    pub second: f64,
    /// `bq`, ms
    pub quiet_ms: i64,
    /// `bb`, a fraction; 0 = the delay form
    pub bounce: f64,
    /// `ba=1`: the blow entry alone (no ladder)
    pub alone: bool,
}

impl BlowCfg {
    pub const OFF: BlowCfg = BlowCfg {
        x: 0.0,
        win_ms: 1_000,
        delay_ms: 300,
        life_ms: 5_000,
        off: 0.0,
        second: 0.0,
        quiet_ms: 60_000,
        bounce: 0.0,
        alone: false,
    };

    #[must_use]
    pub fn on(&self) -> bool {
        self.x > 0.0
    }
}

/// One filled blow order: the print that filled it, its price and the extreme it was measured from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlowFill {
    pub i: usize,
    pub price: f64,
    pub base: f64,
}

/// The fills of one window's blow orders by side (0 = buy), each in the order of the print. `last` is the quiet time of the coin and side and is carried from window to window.
pub fn blow_fills(
    t: &[i64],
    p: &[f64],
    tick: f64,
    i0: usize,
    i1: usize,
    cfg: &BlowCfg,
    last: &mut [Option<i64>; 2],
    armed: &dyn Fn(i64) -> bool,
    out: &mut [Vec<BlowFill>; 2],
) {
    for (sdi, (list, last)) in out.iter_mut().zip(last.iter_mut()).enumerate() {
        list.clear();
        let sd = if sdi == 0 { 1.0 } else { -1.0 };
        let mut j = 0usize;
        for i in i0..i1.min(t.len()).min(p.len()) {
            let (Some(&ti), Some(&pi)) = (t.get(i), p.get(i)) else {
                break;
            };
            let edge = ti.saturating_sub(cfg.win_ms);
            while t.get(j + 1).is_some_and(|&x| x <= edge) {
                j += 1;
            }
            let (Some(&tj), Some(&pj)) = (t.get(j), p.get(j)) else {
                break;
            };
            if tj > edge || sd * (pi / pj - 1.0) > -cfg.x {
                continue;
            }
            if last.is_some_and(|l| ti.saturating_sub(l) <= cfg.quiet_ms) {
                continue;
            }
            *last = Some(ti);
            if !armed(ti) {
                continue;
            }
            let hit = if cfg.bounce > 0.0 {
                bounce_fill(t, p, tick, i, j, sd, cfg)
            } else {
                delay_fill(t, p, tick, i, j, sd, cfg)
            };
            if let Some(f) = hit {
                list.push(f);
            }
        }
        list.sort_by_key(|f| f.i);
    }
}

/// The order price for an extreme `ext`: `bo` beyond it, on the tick away from the market.
fn order_price(ext: f64, sd: f64, tick: f64, off: f64) -> f64 {
    if off > 0.0 {
        tick_round(ext * (1.0 - sd * off), -sd, tick)
    } else {
        ext
    }
}

/// `sd * (price - x) > half a tick`: the print `x` is strictly beyond the order price.
#[inline]
fn beyond(price: f64, x: f64, sd: f64, tick: f64) -> bool {
    sd * (price - x) > 0.5 * tick
}

/// The first print from `from` on, at or before `until`, strictly beyond `price`.
fn strict_fill(
    t: &[i64],
    p: &[f64],
    from: usize,
    until: i64,
    price: f64,
    sd: f64,
    tick: f64,
) -> Option<usize> {
    let (ts, ps) = (t.get(from..)?, p.get(from..)?);
    ts.iter()
        .zip(ps)
        .take_while(|(&tk, _)| tk <= until)
        .position(|(_, &pk)| beyond(price, pk, sd, tick))
        .map(|k| from + k)
}

fn delay_fill(
    t: &[i64],
    p: &[f64],
    tick: f64,
    i: usize,
    j: usize,
    sd: f64,
    cfg: &BlowCfg,
) -> Option<BlowFill> {
    let ti = *t.get(i)?;
    let live = ti.saturating_add(cfg.delay_ms);
    let seen = ti.max(live.saturating_sub(FLIGHT_MS));
    let mut ext = *p.get(j)?;
    for (k, (&tk, &pk)) in t.iter().zip(p).enumerate().skip(j) {
        if k > i && tk > seen {
            break;
        }
        if sd * (pk - ext) < 0.0 {
            ext = pk;
        }
    }
    let price = order_price(ext, sd, tick, cfg.off);
    let ja = t.partition_point(|&x| x < live);
    if ja
        .checked_sub(1)
        .and_then(|k| p.get(k))
        .is_some_and(|&x| beyond(price, x, sd, tick))
    {
        return None;
    }
    let k = strict_fill(t, p, ja, live.saturating_add(cfg.life_ms), price, sd, tick)?;
    Some(BlowFill {
        i: k,
        price,
        base: ext,
    })
}

fn bounce_fill(
    t: &[i64],
    p: &[f64],
    tick: f64,
    i: usize,
    j: usize,
    sd: f64,
    cfg: &BlowCfg,
) -> Option<BlowFill> {
    let until = t.get(i)?.saturating_add(cfg.life_ms);
    let mut ext = *p.get(j)?;
    let mut bounce: Option<i64> = None;
    for (k, (&tk, &pk)) in t.iter().zip(p).enumerate().skip(j) {
        if tk > until {
            break;
        }
        let live = bounce.is_some_and(|b| k > i && tk >= b.saturating_add(FLIGHT_MS));
        if live {
            let price = order_price(ext, sd, tick, cfg.off);
            if beyond(price, pk, sd, tick) {
                return Some(BlowFill {
                    i: k,
                    price,
                    base: ext,
                });
            }
        } else if beyond(ext, pk, sd, tick) {
            (ext, bounce) = (pk, None);
        } else if k >= i && bounce.is_none() && sd * (pk / ext - 1.0) >= cfg.bounce {
            bounce = Some(tk);
        }
    }
    None
}

/// The second order of a blow lot filled at print `first` at `price`: `b2` beyond it, live 100 ms later; `None` when the price is already beyond it then or no print goes through it (the caller drops a fill after the first lot's exit order).
#[must_use]
pub fn second_fill(
    t: &[i64],
    p: &[f64],
    tick: f64,
    first: usize,
    price: f64,
    sd: f64,
    cfg: &BlowCfg,
) -> Option<BlowFill> {
    let live = t.get(first)?.saturating_add(SECOND_DELAY_MS);
    let level = tick_round(price * (1.0 - sd * cfg.second), -sd, tick);
    let ja = t.partition_point(|&x| x < live);
    if ja
        .checked_sub(1)
        .and_then(|k| p.get(k))
        .is_some_and(|&x| beyond(level, x, sd, tick))
    {
        return None;
    }
    let k = strict_fill(t, p, ja, i64::MAX, level, sd, tick)?;
    Some(BlowFill {
        i: k,
        price: level,
        base: price,
    })
}
