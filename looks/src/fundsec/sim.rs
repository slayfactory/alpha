//! One stamp of one coin: the order that waits past the known size of the move, its fill and its exits. Prices are integers of 1e-8;
//! a fill needs a print beyond the price, a market order gets the worst print of the 20 ms after it arrives.

use alpha::wickwalk::num::{f64_from_i64, i64_from_f64};

pub const MAKER: f64 = 0.014;
pub const TAKER: f64 = 0.035;
/// how long after its arrival a market order can still be given a worse print
const WORST_MS: i64 = 20;
/// every exit is over 60 s after the fill at the latest
const CAP_MS: i64 = 60_000;

/// The prints of one coin in time order: ms, price 1e-8, dollars.
#[derive(Default, Clone)]
pub struct Tape {
    pub t: Vec<i64>,
    pub p: Vec<i64>,
    pub v: Vec<f64>,
    /// the taker of the print sold
    pub seller: Vec<bool>,
}

impl Tape {
    pub fn push(&mut self, t: i64, p: i64, v: f64, seller: bool) {
        self.t.push(t);
        self.p.push(p);
        self.v.push(v);
        self.seller.push(seller);
    }

    /// The index of the first print at or after `t`.
    pub fn at_or_after(&self, t: i64) -> usize {
        self.t.partition_point(|&x| x < t)
    }

    /// The last print at or before `t`: (ms, price).
    pub fn last_le(&self, t: i64) -> Option<(i64, i64)> {
        let i = self.t.partition_point(|&x| x <= t).checked_sub(1)?;
        Some((*self.t.get(i)?, *self.p.get(i)?))
    }

    /// (ms, price, dollars) from index `i` on.
    pub fn from(&self, i: usize) -> impl Iterator<Item = (i64, i64, f64)> + '_ {
        let n = self.t.len();
        (i.min(n)..n).filter_map(move |j| Some((*self.t.get(j)?, *self.p.get(j)?, *self.v.get(j)?)))
    }
}

/// `price` on the coin's grid `step`: down for a buy, up for a sale, so the order is never closer to the market than asked.
pub fn round_to(price: f64, step: i64, buy: bool) -> i64 {
    let step = step.max(1);
    let q = price / f64_from_i64(step);
    let n = if buy {
        (q + 1e-9).floor()
    } else {
        (q - 1e-9).ceil()
    };
    i64_from_f64(n).saturating_mul(step)
}

/// The price `k` rates from `reference` on the side that takes the overshoot; `side` +1 buys (the price falls after the stamp), -1 sells.
pub fn limit_price(reference: i64, rate: f64, k: f64, side: i64, step: i64) -> i64 {
    let s = f64_from_i64(side);
    round_to(
        f64_from_i64(reference) * (1.0 - s * k * rate),
        step,
        side > 0,
    )
}

/// What a market order that reaches the exchange at `ta` is given by a holder of `side` who is getting out.
pub fn market_exit(tape: &Tape, ta: i64, side: i64) -> Option<i64> {
    let i = tape.at_or_after(ta);
    let mut worst = tape.p.get(i.checked_sub(1)?).copied()?;
    for (t, p, _) in tape.from(i) {
        if t > ta + WORST_MS {
            break;
        }
        if side * (p - worst) < 0 {
            worst = p;
        }
    }
    Some(worst)
}

/// Which print a market order getting out is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Price {
    /// the worst of the last print and the prints of the 20 ms after it arrives
    Worst,
    /// the same, and never better than the last print that hit the side it needs
    Capped,
    /// the first print that hits the side it needs, at or after it arrives (else as `Capped`)
    First,
}

/// (price, the ms up to which the position is open)
pub fn exit_price(tape: &Tape, ta: i64, side: i64, how: Price) -> Option<(i64, i64)> {
    let mut price = market_exit(tape, ta, side)?;
    if how == Price::Worst {
        return Some((price, ta + WORST_MS));
    }
    let i = tape.at_or_after(ta);
    // a holder of `side` > 0 sells: the prints where the taker sold
    let sells = side > 0;
    if how == Price::First {
        let next = (i..tape.t.len()).find(|&j| tape.seller.get(j) == Some(&sells));
        if let Some(j) = next {
            return Some((*tape.p.get(j)?, *tape.t.get(j)?));
        }
    }
    let last = (0..i).rev().find(|&j| tape.seller.get(j) == Some(&sells));
    if let Some(&p) = last.and_then(|j| tape.p.get(j)) {
        if side * (p - price) < 0 {
            price = p;
        }
    }
    Some((price, ta + WORST_MS))
}

/// What a market order that reaches the exchange at `ta` pays to open `side`.
pub fn market_entry(tape: &Tape, ta: i64, side: i64) -> Option<i64> {
    market_exit(tape, ta, -side)
}

#[derive(Clone, Copy, Debug)]
pub struct Order {
    /// +1 buy, -1 sell
    pub side: i64,
    pub price: i64,
    /// when it reaches the book
    pub arrive: i64,
    /// when the cancel reaches the book
    pub dead: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placed {
    /// the price was already past the limit when the order arrived: post-only refuses it
    Refused,
    NotFilled,
    Filled(i64),
}

/// The first print beyond the order's price while it rests.
pub fn place(tape: &Tape, o: &Order) -> Placed {
    if let Some((_, last)) = tape.last_le(o.arrive) {
        if o.side * (last - o.price) < 0 {
            return Placed::Refused;
        }
    }
    let i = tape.t.partition_point(|&x| x <= o.arrive);
    for (t, p, _) in tape.from(i) {
        if t > o.dead {
            break;
        }
        if o.side * (p - o.price) < 0 {
            return Placed::Filled(t);
        }
    }
    Placed::NotFilled
}

#[derive(Clone, Copy, Debug)]
pub enum Exit {
    /// by market this long after the fill
    After(i64),
    /// by market once no print has bettered the best one since the fill for this long
    Stall(i64),
    /// a resting order at `level` rates from the price before the stamp; `stop` is a share of its distance from the entry
    Take { level: f64, stop: Option<f64> },
    /// by market so long after the fill, with a stop `rates` rates from the entry
    Guarded { ms: i64, rates: f64, price: Price },
}

pub const EXITS: [(&str, Exit); 18] = [
    ("3s", Exit::After(3_000)),
    ("10s", Exit::After(10_000)),
    ("30s", Exit::After(30_000)),
    ("60s", Exit::After(60_000)),
    ("stall0.5s", Exit::Stall(500)),
    ("stall2s", Exit::Stall(2_000)),
    (
        "take1",
        Exit::Take {
            level: 1.0,
            stop: None,
        },
    ),
    (
        "take1+stop1:1",
        Exit::Take {
            level: 1.0,
            stop: Some(1.0),
        },
    ),
    (
        "take1+stop2/3",
        Exit::Take {
            level: 1.0,
            stop: Some(2.0 / 3.0),
        },
    ),
    (
        "take1+stop1/2",
        Exit::Take {
            level: 1.0,
            stop: Some(0.5),
        },
    ),
    (
        "take0.75",
        Exit::Take {
            level: 0.75,
            stop: None,
        },
    ),
    (
        "take0.75+stop1:1",
        Exit::Take {
            level: 0.75,
            stop: Some(1.0),
        },
    ),
    (
        "take0.75+stop2/3",
        Exit::Take {
            level: 0.75,
            stop: Some(2.0 / 3.0),
        },
    ),
    (
        "take0.75+stop1/2",
        Exit::Take {
            level: 0.75,
            stop: Some(0.5),
        },
    ),
    (
        "10s+stop1rate",
        Exit::Guarded {
            ms: 10_000,
            rates: 1.0,
            price: Price::Worst,
        },
    ),
    (
        "10s+stop2rate",
        Exit::Guarded {
            ms: 10_000,
            rates: 2.0,
            price: Price::Worst,
        },
    ),
    (
        "10s+stop1rate,capped",
        Exit::Guarded {
            ms: 10_000,
            rates: 1.0,
            price: Price::Capped,
        },
    ),
    (
        "10s+stop1rate,first",
        Exit::Guarded {
            ms: 10_000,
            rates: 1.0,
            price: Price::First,
        },
    ),
];

/// One position after its fill.
#[derive(Clone, Copy)]
pub struct Position {
    pub side: i64,
    pub entry: i64,
    pub filled: i64,
    /// ms from our order to the book, and from the fill to us
    pub flight: i64,
    /// the price the order was measured from and the rate
    pub reference: i64,
    pub rate: f64,
    pub k: f64,
    pub step: i64,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Closed {
    /// % of the position after fees
    pub net: f64,
    /// furthest for and against while open, %
    pub up: f64,
    pub down: f64,
    /// the stop's distance from the entry, % (0 without a stop)
    pub stop: f64,
    /// the guarded exit went out by its stop
    pub hit: bool,
    /// the ms up to which the position is open
    pub until: i64,
}

fn pct(side: i64, from: i64, to: i64) -> f64 {
    f64_from_i64(side) * (f64_from_i64(to - from) / f64_from_i64(from)) * 100.0
}

fn closed(tape: &Tape, x: &Position, out_ms: i64, price: i64, fee_out: f64, stop: f64) -> Closed {
    let (mut up, mut down) = (0.0_f64, 0.0_f64);
    for (t, p, _) in tape.from(tape.at_or_after(x.filled)) {
        if t > out_ms {
            break;
        }
        let m = pct(x.side, x.entry, p);
        up = up.max(m);
        down = down.min(m);
    }
    let net = pct(x.side, x.entry, price) - MAKER - fee_out;
    Closed {
        net,
        up,
        down,
        stop,
        hit: false,
        until: out_ms,
    }
}

/// Out by market, the order sent at `sent`.
fn by_market(tape: &Tape, x: &Position, sent: i64, stop: f64) -> Option<Closed> {
    let ta = sent + x.flight;
    let price = market_exit(tape, ta, x.side)?;
    Some(closed(tape, x, ta + WORST_MS, price, TAKER, stop))
}

fn stall(tape: &Tape, x: &Position, quiet: i64) -> Option<Closed> {
    let cap = x.filled + CAP_MS;
    let (mut best, mut since) = (x.entry, x.filled);
    for (t, p, _) in tape.from(tape.at_or_after(x.filled)) {
        if t > (since + quiet).min(cap) {
            break;
        }
        if x.side * (p - best) > 0 {
            (best, since) = (p, t);
        }
    }
    let sent = (since + quiet).min(cap).max(x.filled + x.flight);
    by_market(tape, x, sent, 0.0)
}

/// The take's price, `None` when it is not on the profit side of the entry.
fn take_price(x: &Position, level: f64) -> Option<i64> {
    if level >= x.k {
        return None;
    }
    let price = limit_price(x.reference, x.rate, level, x.side, x.step);
    (x.side * (price - x.entry) > 0).then_some(price)
}

fn take(tape: &Tape, x: &Position, level: f64, stop: Option<f64>) -> Option<Closed> {
    let price = take_price(x, level)?;
    let away = pct(x.side, x.entry, price);
    let stop_pct = stop.map_or(0.0, |f| f * away);
    let stop_at = stop.map(|_| {
        round_to(
            f64_from_i64(x.entry) * (1.0 - f64_from_i64(x.side) * stop_pct / 100.0),
            x.step,
            x.side > 0,
        )
    });
    // we learn of the fill one flight after it; the take reaches the book one flight later
    let armed = x.filled + x.flight;
    let rests = armed + x.flight;
    let cap = x.filled + CAP_MS;
    if let (Some(s), Some((_, last))) = (stop_at, tape.last_le(armed)) {
        if x.side * (last - s) <= 0 {
            return by_market(tape, x, armed, stop_pct);
        }
    }
    // a take that would cross when it arrives is refused: out by market at once
    let mut checked = false;
    for (t, p, _) in tape.from(tape.at_or_after(armed)) {
        if t > cap {
            break;
        }
        if !checked && t > rests {
            checked = true;
            if tape
                .last_le(rests)
                .is_some_and(|(_, last)| x.side * (last - price) > 0)
            {
                return by_market(tape, x, rests, stop_pct);
            }
        }
        if t > rests && x.side * (p - price) > 0 {
            return Some(closed(tape, x, t, price, MAKER, stop_pct));
        }
        if stop_at.is_some_and(|s| x.side * (p - s) <= 0) {
            return by_market(tape, x, t, stop_pct);
        }
    }
    by_market(tape, x, cap, stop_pct)
}

fn guarded(tape: &Tape, x: &Position, ms: i64, rates: f64, how: Price) -> Option<Closed> {
    let stop_pct = rates * x.rate * 100.0;
    let stop_at = round_to(
        f64_from_i64(x.entry) * (1.0 - f64_from_i64(x.side) * stop_pct / 100.0),
        x.step,
        x.side > 0,
    );
    let armed = x.filled + x.flight;
    let end = x.filled + ms;
    let past = tape
        .last_le(armed)
        .is_some_and(|(_, last)| x.side * (last - stop_at) <= 0);
    let hit = if past {
        Some(armed)
    } else {
        tape.from(tape.at_or_after(armed))
            .take_while(|p| p.0 < end)
            .find(|p| x.side * (p.1 - stop_at) <= 0)
            .map(|p| p.0)
    };
    // one order out, sent by the stop or by the clock, never both
    let ta = hit.unwrap_or(end) + x.flight;
    let (price, until) = exit_price(tape, ta, x.side, how)?;
    Some(Closed {
        hit: hit.is_some(),
        ..closed(tape, x, until, price, TAKER, stop_pct)
    })
}

/// `None`: the exit does not exist for this order (a take beyond the entry) or the tape ends.
pub fn exit(tape: &Tape, x: &Position, how: Exit) -> Option<Closed> {
    match how {
        Exit::After(ms) => by_market(tape, x, x.filled + ms, 0.0),
        Exit::Stall(ms) => stall(tape, x, ms),
        Exit::Take { level, stop } => take(tape, x, level, stop),
        Exit::Guarded { ms, rates, price } => guarded(tape, x, ms, rates, price),
    }
}
