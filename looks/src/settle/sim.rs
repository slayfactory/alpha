//! TK-1127 / H-578: one contract's last half hour as a pair. Entry by market, two reduce-only limits x over and under the running
//! settlement price F (known part of the average + the rest at the current index), moved once a minute, the rest settled.

pub const SEC: i64 = 1_000;
pub const MIN: i64 = 60 * SEC;
pub const DAY: i64 = 24 * 60 * MIN;
/// shares of a notional: taker (entry, market close, the settled rest) and maker (a filled limit)
pub const TAKER: f64 = 0.000_35;
pub const MAKER: f64 = 0.000_14;

#[derive(Clone, Copy)]
pub struct Print {
    pub t: i64,
    pub p: f64,
    pub q: f64,
    /// the buyer was the maker: a sell hit the bid
    pub bm: bool,
}

#[derive(Clone, Copy)]
pub struct Bar {
    pub t: i64,
    pub o: f64,
    pub h: f64,
    pub l: f64,
    pub c: f64,
}

/// One contract's loaded days, each series sorted by time; funding: (time, rate, mark).
#[derive(Default)]
pub struct Data {
    pub prints: Vec<Print>,
    pub index: Vec<Bar>,
    pub mark: Vec<Bar>,
    pub funding: Vec<(i64, f64, f64)>,
}

/// What the bound does to a limit. The exchange documents one side per order: a buy not above `mark x (1 + b)`, a sell not under
/// `mark x (1 - b)`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    /// a limit further than the bound from the mark on either side is not placed (the protocol's first rule)
    Both,
    /// only the documented side; an order past it is rejected
    OneSided,
    /// only the documented side; an order past it is moved onto the bound
    Clamp,
}

#[derive(Clone, Copy)]
pub struct Cfg {
    pub x: f64,
    /// a limit further than this from the last closed minute of the mark cannot be placed
    pub bound: Option<f64>,
    pub filter: Filter,
    /// minutes before the end the limits start
    pub start_min: i64,
    pub leg_usd: f64,
    pub long: bool,
    pub short: bool,
}

#[derive(Clone, Copy)]
pub struct Clock {
    pub entry: i64,
    /// the settlement moment (or the placebo's end)
    pub end: i64,
    /// minutes of the settlement average
    pub window: i64,
}

#[derive(Clone, Copy)]
pub enum Close {
    /// the rest is settled at this price
    At(f64),
    /// the rest goes by market at the end, the worst own-side print
    Market,
}

#[derive(Default, Clone, Copy)]
pub struct Out {
    pub pnl: f64,
    pub funding: f64,
    pub entry_long: f64,
    pub entry_short: f64,
    pub up_frac: f64,
    pub dn_frac: f64,
    /// minutes before the end of the first fill
    pub up_min: Option<i64>,
    pub dn_min: Option<i64>,
    /// dollars printed strictly beyond the limit while it stood
    pub up_beyond: f64,
    pub dn_beyond: f64,
    /// the largest loss to be covered at the mark's minute extremes, $
    pub need: f64,
    /// the furthest the mark went against the side left open alone, %
    pub against: f64,
    /// an entry print later than the second asked
    pub late: bool,
}

/// The worst print of one side in the second from `at`; none there - the first later print of that side (flagged).
pub fn market(prints: &[Print], at: i64, buy: bool) -> Option<(f64, bool)> {
    let from = prints.partition_point(|p| p.t < at);
    let mut side = prints.get(from..)?.iter().filter(|p| p.bm != buy);
    let first = side.next()?;
    if first.t >= at + SEC {
        return Some((first.p, true));
    }
    let worst = side.take_while(|p| p.t < at + SEC).fold(first.p, |w, p| {
        if buy {
            w.max(p.p)
        } else {
            w.min(p.p)
        }
    });
    Some((worst, false))
}

fn closed(bars: &[Bar], at: i64) -> Option<f64> {
    let k = bars.partition_point(|b| b.t + MIN <= at);
    bars.get(k.checked_sub(1)?).map(|b| b.c)
}

/// The mean of the index's minutes `(open + close) / 2` in `[a, b)`.
pub fn mean_index(bars: &[Bar], a: i64, b: i64) -> Option<f64> {
    let (sum, n) = bars
        .iter()
        .skip(bars.partition_point(|x| x.t < a))
        .take_while(|x| x.t < b)
        .fold((0.0, 0.0), |(s, n), x| {
            (s + f64::midpoint(x.o, x.c), n + 1.0)
        });
    (n > 0.0).then(|| sum / n)
}

/// F at the minute `at`: the closed minutes of the average, the rest at the last closed index.
pub fn running(bars: &[Bar], at: i64, c: &Clock) -> Option<f64> {
    let open = c.end - c.window * MIN;
    let gone = ((at - open) / MIN).clamp(0, c.window);
    let now = closed(bars, at)?;
    let known = mean_index(bars, open, at).unwrap_or(now);
    let w = alpha::wickwalk::num::f64_from_i64(gone) / alpha::wickwalk::num::f64_from_i64(c.window);
    Some(known * w + now * (1.0 - w))
}

/// The price carrying the most quantity from the moment on: the exchange's own block.
pub fn block_price(prints: &[Print], end: i64) -> Option<f64> {
    let mut by: std::collections::BTreeMap<u64, f64> = std::collections::BTreeMap::new();
    for p in prints.iter().skip(prints.partition_point(|p| p.t < end)) {
        *by.entry(p.p.to_bits()).or_default() += p.q;
    }
    by.into_iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(bits, _)| f64::from_bits(bits))
}

struct Fill {
    t: i64,
    up: bool,
    q: f64,
    price: f64,
}

/// Long and short coins open and the money realised by the fills before `t`.
fn state(fills: &[Fill], t: i64, long: f64, short: f64, el: f64, es: f64) -> (f64, f64, f64) {
    fills
        .iter()
        .take_while(|f| f.t < t)
        .fold((long, short, 0.0), |(l, s, r), f| {
            if f.up {
                (l - f.q, s, r + f.q * (f.price - el))
            } else {
                (l, s - f.q, r + f.q * (es - f.price))
            }
        })
}

/// The price the order stands at, or none: `sell` closes the long, else it buys the short back.
fn placed(cfg: &Cfg, mark: Option<f64>, price: f64, sell: bool) -> Option<f64> {
    let Some(b) = cfg.bound else {
        return Some(price);
    };
    let (floor, cap) = mark.map(|m| (m * (1.0 - b), m * (1.0 + b)))?;
    let kept = if sell { price >= floor } else { price <= cap };
    match cfg.filter {
        Filter::Both => (floor..=cap).contains(&price).then_some(price),
        Filter::OneSided => kept.then_some(price),
        Filter::Clamp => Some(if sell {
            price.max(floor)
        } else {
            price.min(cap)
        }),
    }
}

/// The pair (or one leg) of `cfg` over `c`; none: no entry print or no market print to close on.
pub fn run(d: &Data, cfg: &Cfg, c: &Clock, close: Close) -> Option<Out> {
    let buy = market(&d.prints, c.entry, true)?;
    let sell = market(&d.prints, c.entry, false)?;
    let (el, es) = (buy.0, sell.0);
    let qty = cfg.leg_usd / f64::midpoint(el, es);
    let (ql, qs) = (
        if cfg.long { qty } else { 0.0 },
        if cfg.short { qty } else { 0.0 },
    );
    let mut o = Out {
        entry_long: el,
        entry_short: es,
        late: (cfg.long && buy.1) || (cfg.short && sell.1),
        ..Out::default()
    };
    let (mut open_l, mut open_s) = (ql, qs);
    let mut fills: Vec<Fill> = Vec::new();
    for k in (1..=cfg.start_min).rev() {
        let a = c.end - k * MIN;
        let Some(f) = running(&d.index, a, c) else {
            continue;
        };
        let mark = closed(&d.mark, a);
        let up = cfg
            .long
            .then(|| placed(cfg, mark, f * (1.0 + cfg.x), true))
            .flatten();
        let dn = cfg
            .short
            .then(|| placed(cfg, mark, f * (1.0 - cfg.x), false))
            .flatten();
        let from = d.prints.partition_point(|p| p.t < a + SEC);
        for p in d.prints.iter().skip(from).take_while(|p| p.t < a + MIN) {
            if let Some(up) = up.filter(|up| p.p > *up) {
                o.up_beyond += p.p * p.q;
                if open_l > 0.0 {
                    let q = open_l.min(p.q);
                    open_l -= q;
                    o.up_min.get_or_insert(k);
                    fills.push(Fill {
                        t: p.t,
                        up: true,
                        q,
                        price: up,
                    });
                }
            }
            if let Some(dn) = dn.filter(|dn| p.p < *dn) {
                o.dn_beyond += p.p * p.q;
                if open_s > 0.0 {
                    let q = open_s.min(p.q);
                    open_s -= q;
                    o.dn_min.get_or_insert(k);
                    fills.push(Fill {
                        t: p.t,
                        up: false,
                        q,
                        price: dn,
                    });
                }
            }
        }
    }
    let (rest_long, rest_short) = match close {
        Close::At(s) => (s, s),
        Close::Market => (
            market(&d.prints, c.end, false)?.0,
            market(&d.prints, c.end, true)?.0,
        ),
    };
    let filled: f64 = fills.iter().map(|f| f.q * f.price).sum();
    let gross: f64 = state(&fills, i64::MAX, ql, qs, el, es).2
        + open_l * (rest_long - el)
        + open_s * (es - rest_short);
    let fees = (ql * el + qs * es) * TAKER
        + filled * MAKER
        + (open_l * rest_long + open_s * rest_short) * TAKER;
    for &(t, rate, m) in &d.funding {
        if t > c.entry && t < c.end {
            let (l, s, _) = state(&fills, t, ql, qs, el, es);
            o.funding -= (l - s) * m * rate;
        }
    }
    o.pnl = gross - fees + o.funding;
    o.up_frac = if ql > 0.0 { (ql - open_l) / ql } else { 0.0 };
    o.dn_frac = if qs > 0.0 { (qs - open_s) / qs } else { 0.0 };
    let from = d.mark.partition_point(|b| b.t + MIN <= c.entry);
    for b in d.mark.iter().skip(from).take_while(|b| b.t < c.end) {
        let (l, s, r) = state(&fills, b.t + MIN, ql, qs, el, es);
        for price in [b.l, b.h] {
            o.need = o.need.max(-(r + l * (price - el) + s * (es - price)));
        }
        if l - s > qty * 0.01 {
            o.against = o.against.max((el - b.l) / el * 100.0);
        } else if s - l > qty * 0.01 {
            o.against = o.against.max((b.h - es) / es * 100.0);
        }
    }
    Some(o)
}

/// The second form: at the entry moment the last price stands `d` off F - take the side towards F and hold to the settlement.
/// (distance, the dollars won or none when it is under `min_d`).
pub fn toward(
    d: &Data,
    c: &Clock,
    min_d: f64,
    leg_usd: f64,
    settle: f64,
) -> Option<(f64, Option<f64>)> {
    let last = d
        .prints
        .get(
            d.prints
                .partition_point(|p| p.t <= c.entry)
                .checked_sub(1)?,
        )?
        .p;
    let off = last / running(&d.index, c.entry, c)? - 1.0;
    if off.abs() < min_d {
        return Some((off, None));
    }
    let long = off < 0.0;
    let price = market(&d.prints, c.entry, long)?.0;
    let q = leg_usd / price;
    let sign = if long { 1.0 } else { -1.0 };
    let funding: f64 = d
        .funding
        .iter()
        .filter(|f| f.0 > c.entry && f.0 < c.end)
        .map(|&(_, rate, m)| -sign * q * m * rate)
        .sum();
    let pnl = sign * q * (settle - price) - q * (price + settle) * TAKER + funding;
    Some((off, Some(pnl)))
}
