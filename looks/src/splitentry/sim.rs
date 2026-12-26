//! One send against the prints: the places of the parts, their sizes, the fill, the stop and the way out (`split-entry.md`).

/// Fees of a stopped or timed position: maker in, taker out.
pub const FEE: f64 = 0.000_49;
/// $ a fully filled and stopped entry costs, and the most all parts together may be.
pub const RISK: f64 = 5.0;
pub const CAP: f64 = 500.0;
/// The life of an entry order from its arrival, the stand-in way out.
const LIFE: i64 = 5_000;
const CLOCK: i64 = 10_000;

#[derive(Clone, Copy, Debug)]
pub struct Print {
    pub t: i64,
    pub p: f64,
    /// price x1e8, for the mark
    pub p8: i64,
    /// the buyer is the maker: a sale hit the bid
    pub bm: bool,
}

/// One limit: its price and how many of the equal parts stand on it, then its $.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub price: f64,
    pub n: u8,
    pub usd: f64,
}

/// The entry of one send: its direction (+1 we buy), the extreme, the stop distance (a share), the price step.
#[derive(Clone, Copy)]
pub struct Send {
    pub sd: f64,
    pub ts: i64,
    pub e: f64,
    pub d: f64,
    pub step: f64,
    /// ms of an order to the exchange, and of the stop's news and order
    pub flight: i64,
}

impl Send {
    /// Live's stop price, the common one of a ladder.
    pub fn stop(&self) -> f64 {
        self.e * (1.0 - self.sd * self.d)
    }

    /// Live's size.
    pub fn live_usd(&self) -> f64 {
        (RISK / (self.d + FEE)).min(CAP)
    }
}

/// The places of `n` equal parts: `d * k / n` beyond the extreme, on the price step (a tie to the side of the extreme); two on one
/// step are one order, one at or beyond the common stop is not sent. Also: were any two merged, how many were not sent.
pub fn places(s: &Send, n: u8) -> (Vec<Part>, bool, u8) {
    let mut out: Vec<Part> = Vec::new();
    let (mut merged, mut beyond) = (false, 0);
    for k in 0..n {
        let price = if k == 0 {
            s.e
        } else {
            let steps = s.e * s.d * f64::from(k) / f64::from(n) / s.step;
            s.e - s.sd * (steps - 0.5 - 1e-9).ceil() * s.step
        };
        if s.sd * (price - s.stop()) <= s.step * 1e-6 {
            beyond += 1;
            continue;
        }
        match out.last_mut() {
            Some(last) if (last.price - price).abs() < s.step * 0.5 => {
                last.n += 1;
                merged = true;
            }
            _ => out.push(Part {
                price,
                n: 1,
                usd: 0.0,
            }),
        }
    }
    (out, merged, beyond)
}

/// The stop of a ladder.
#[derive(Clone, Copy, PartialEq)]
pub enum Stops {
    /// one price for all parts: live's own
    Common,
    /// live's distance from each part's own price
    Own,
}

impl Stops {
    fn price(self, s: &Send, part: f64) -> f64 {
        match self {
            Stops::Common => s.stop(),
            Stops::Own => part * (1.0 - s.sd * s.d),
        }
    }
}

/// The loss a $ of a part makes if stopped at its stop price, fees in.
fn loss_share(s: &Send, stops: Stops, price: f64) -> f64 {
    s.sd * (price - stops.price(s, price)) / price + FEE
}

/// Equal parts: all filled and stopped cost `RISK` (and no more than `CAP` together), or live's size split.
pub fn size(s: &Send, stops: Stops, parts: &mut [Part], live_total: bool) {
    let n: f64 = parts.iter().map(|p| f64::from(p.n)).sum();
    if n <= 0.0 {
        return;
    }
    let unit = if live_total {
        s.live_usd() / n
    } else {
        let loss: f64 = parts
            .iter()
            .map(|p| f64::from(p.n) * loss_share(s, stops, p.price))
            .sum();
        (RISK / loss).min(CAP / n)
    };
    for p in parts {
        p.usd = unit * f64::from(p.n);
    }
}

/// A position.
#[derive(Clone, Copy, Debug)]
pub struct Res {
    pub pnl: f64,
    /// equal parts filled
    pub parts: u8,
    /// all the parts sent were filled
    pub all: bool,
    /// ms from the first fill to the print that fired the first stop
    pub stop_ms: Option<i64>,
    /// the planned loss of what filled
    pub risk: f64,
    /// $ of what filled, the first fill and the last way out
    pub usd: f64,
    pub t_fill: i64,
    pub t_out: i64,
}

#[derive(Clone, Copy, Debug)]
pub enum Got {
    NoFill,
    /// filled, but the day holds no print to close on: left out, as in `deeper-limit.md`
    NoExit,
    Pos(Res),
}

impl Got {
    pub fn res(&self) -> Option<&Res> {
        match self {
            Got::Pos(r) => Some(r),
            _ => None,
        }
    }
}

/// The index of the print that fills a limit at `price`: none if the last print at the arrival is already beyond it (post-only).
pub fn fill(x: &[Print], s: &Send, price: f64) -> Option<usize> {
    let there = s.ts + s.flight;
    let ia = x.partition_point(|p| p.t <= there);
    let beyond = |p: &Print| s.sd * (p.p - price) < -1e-12;
    if ia.checked_sub(1).and_then(|i| x.get(i)).is_some_and(beyond) {
        return None;
    }
    let sale = s.sd > 0.0;
    x.iter()
        .enumerate()
        .skip(ia)
        .take_while(|(_, p)| p.t <= there + LIFE)
        .find(|(_, p)| beyond(p) && p.bm == sale)
        .map(|(i, _)| i)
}

/// The first print from `from` on that reaches the stop, inside the clock of the position.
fn hit(x: &[Print], s: &Send, from: usize, until: i64, stop: f64) -> Option<i64> {
    x.iter()
        .skip(from)
        .take_while(|p| p.t <= until)
        .find(|p| s.sd * (p.p - stop) <= 0.0)
        .map(|p| p.t)
}

/// A market order arriving at `go`: the worst print of our side in the first ms that has one.
fn market(x: &[Print], s: &Send, go: i64) -> Option<f64> {
    let side = s.sd > 0.0;
    let from = x.partition_point(|p| p.t < go);
    let first = x.iter().skip(from).find(|p| p.bm == side)?;
    x.iter()
        .skip(from)
        .skip_while(|p| p.t < first.t)
        .take_while(|p| p.t == first.t)
        .filter(|p| p.bm == side)
        .map(|p| p.p)
        .reduce(|a, b| if s.sd * (b - a) < 0.0 { b } else { a })
}

/// The position of a ladder: one clock from the first fill; a common stop closes all, an own stop its part.
pub fn play(x: &[Print], s: &Send, stops: Stops, parts: &[Part]) -> Got {
    let filled: Vec<(usize, Part)> = parts
        .iter()
        .filter_map(|p| fill(x, s, p.price).map(|i| (i, *p)))
        .collect();
    let Some(&i0) = filled.iter().map(|(i, _)| i).min() else {
        return Got::NoFill;
    };
    let Some(tf) = x.get(i0).map(|p| p.t) else {
        return Got::NoFill;
    };
    let until = tf + CLOCK;
    let timed = tf + CLOCK + s.flight;
    let go_of = |hit: Option<i64>, filled_at: i64| {
        hit.map_or(timed, |t| t.max(filled_at + s.flight) + s.flight)
    };
    let common_hit = hit(x, s, i0, until, s.stop());
    let (mut pnl, mut risk, mut n, mut stop_ms) = (0.0, 0.0, 0, None::<i64>);
    let mut held = 0;
    let (mut usd, mut t_out) = (0.0, tf);
    for &(i, part) in &filled {
        let Some(at) = x.get(i).map(|p| p.t) else {
            continue;
        };
        let (stopped, go) = match stops {
            Stops::Common => {
                let go = go_of(common_hit, tf);
                // the stop's market order is there before this part is filled: the cancel went with it
                if at >= go {
                    continue;
                }
                (common_hit, go)
            }
            Stops::Own => {
                let own = hit(x, s, i, until, stops.price(s, part.price));
                (own, go_of(own, at))
            }
        };
        let Some(px) = market(x, s, go) else {
            return Got::NoExit;
        };
        pnl += part.usd * (s.sd * (px / part.price - 1.0) - FEE);
        risk += part.usd * loss_share(s, stops, part.price);
        usd += part.usd;
        t_out = t_out.max(go);
        n += part.n;
        held += 1;
        stop_ms = match (stop_ms, stopped) {
            (Some(a), Some(b)) => Some(a.min(b - tf)),
            (a, b) => a.or(b.map(|t| t - tf)),
        };
    }
    Got::Pos(Res {
        pnl,
        parts: n,
        all: held == parts.len(),
        stop_ms,
        risk,
        usd,
        t_fill: tf,
        t_out,
    })
}
