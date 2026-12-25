//! TK-1127 / H-578: one contract's last half hour as a pair. Entry by market, two reduce-only limits x over and under the running
//! settlement price F (known part of the average + the rest at the current index), moved once a minute, the rest settled.

pub const SEC: i64 = 1_000;
pub const MIN: i64 = 60 * SEC;
pub const DAY: i64 = 24 * 60 * MIN;
/// shares of a notional: taker (entry, market close, the settled rest) and maker (a filled limit)
pub const TAKER: f64 = 0.000_35;
pub const MAKER: f64 = 0.000_14;
/// a rest under this share of a leg is a closed leg
const DUST: f64 = 1e-9;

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

/// The order of one variant. The exchange documents one side per order: a buy not above `mark x up`, a sell not under
/// `mark x down` (the contract's own `PERCENT_PRICE`).
#[derive(Clone, Copy)]
pub struct Cfg {
    pub x: f64,
    pub down: f64,
    pub up: f64,
    /// an order past the bound is rejected; else it is moved onto the bound
    pub reject: bool,
    /// minutes before the end the limits start
    pub start_min: i64,
    pub leg_usd: f64,
    pub long: bool,
    pub short: bool,
    /// once one leg is filled in full, the other's limit stands this far off F
    pub lone: Option<f64>,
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
    /// seconds the entry's buy and sell prints came after the moment asked (0: within its second)
    pub late_buy: i64,
    pub late_sell: i64,
    /// of the pnl: what the limits stood off F at their fills, $
    pub dist: f64,
    /// of the pnl: the entry's two prices, the fees and the funding, $; the rest is F running while one leg is alone
    pub costs: f64,
    /// orders of an open leg that the bound moved or rejected
    pub on_bound: u32,
}

/// The worst print of one side in the second from `at`; none there - the first later print of that side, with its delay in
/// whole seconds.
pub fn market(prints: &[Print], at: i64, buy: bool) -> Option<(f64, i64)> {
    let from = prints.partition_point(|p| p.t < at);
    let mut side = prints.get(from..)?.iter().filter(|p| p.bm != buy);
    let first = side.next()?;
    if first.t >= at + SEC {
        return Some((first.p, (first.t - at) / SEC));
    }
    let worst = side.take_while(|p| p.t < at + SEC).fold(first.p, |w, p| {
        if buy {
            w.max(p.p)
        } else {
            w.min(p.p)
        }
    });
    Some((worst, 0))
}

pub fn closed(bars: &[Bar], at: i64) -> Option<f64> {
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

/// The price the order stands at (none: no mark yet, or rejected) and whether the bound touched it. `sell` closes the long,
/// else it buys the short back.
fn placed(cfg: &Cfg, mark: Option<f64>, price: f64, sell: bool) -> (Option<f64>, bool) {
    let Some(mark) = mark else {
        return (None, false);
    };
    let edge = mark * if sell { cfg.down } else { cfg.up };
    let past = if sell { price < edge } else { price > edge };
    match (past, cfg.reject) {
        (false, _) => (Some(price), false),
        (true, true) => (None, true),
        (true, false) => (Some(edge), true),
    }
}

/// The two closing orders of the minute that starts at `a`, against F, for the legs still open.
struct Minute {
    f: f64,
    up: Option<f64>,
    dn: Option<f64>,
}

fn minute(d: &Data, cfg: &Cfg, c: &Clock, a: i64, open: (f64, f64), o: &mut Out) -> Option<Minute> {
    let f = running(&d.index, a, c)?;
    let mark = closed(&d.mark, a);
    let both = cfg.long && cfg.short;
    let lone = |other_closed: bool| cfg.lone.filter(|_| both && other_closed).unwrap_or(cfg.x);
    let mut order = |on: bool, open: f64, x: f64, sell: bool| {
        let sign = if sell { 1.0 } else { -1.0 };
        let (price, touched) = placed(cfg, mark, f * (1.0 + sign * x), sell);
        if on && open > 0.0 && touched {
            o.on_bound += 1;
        }
        price.filter(|_| on)
    };
    let up = order(cfg.long, open.0, lone(open.1 <= 0.0), true);
    let dn = order(cfg.short, open.1, lone(open.0 <= 0.0), false);
    Some(Minute { f, up, dn })
}

/// The entry: both legs' prices and delays. A sell print above the buy print is no gift: both are booked at the middle.
fn entry(d: &Data, at: i64) -> Option<((f64, f64), (i64, i64))> {
    let buy = market(&d.prints, at, true)?;
    let sell = market(&d.prints, at, false)?;
    let prices = if sell.0 > buy.0 {
        let m = f64::midpoint(buy.0, sell.0);
        (m, m)
    } else {
        (buy.0, sell.0)
    };
    Some((prices, (buy.1, sell.1)))
}

/// One minute of the limits as the run saw it: prints of the whole minute, the orders, the open shares after it.
pub struct Tape {
    pub k: i64,
    pub f: f64,
    pub index: f64,
    pub up: Option<f64>,
    pub dn: Option<f64>,
    pub low: Option<f64>,
    pub high: Option<f64>,
    pub last: Option<f64>,
    pub beyond_up: f64,
    pub beyond_dn: f64,
    pub open_long: f64,
    pub open_short: f64,
}

fn tape_of(d: &Data, a: i64, k: i64, m: &Minute) -> Tape {
    let from = d.prints.partition_point(|p| p.t < a);
    let seen = || {
        d.prints
            .iter()
            .skip(from)
            .take_while(move |p| p.t < a + MIN)
    };
    Tape {
        k,
        f: m.f,
        index: closed(&d.index, a).unwrap_or(m.f),
        up: m.up,
        dn: m.dn,
        low: seen().map(|p| p.p).reduce(f64::min),
        high: seen().map(|p| p.p).reduce(f64::max),
        last: seen().last().map(|p| p.p),
        beyond_up: 0.0,
        beyond_dn: 0.0,
        open_long: 0.0,
        open_short: 0.0,
    }
}

/// The pair (or one leg) of `cfg` over `c`; none: no entry print or no market print to close on.
pub fn run(d: &Data, cfg: &Cfg, c: &Clock, close: Close) -> Option<Out> {
    run_taped(d, cfg, c, close, &mut Vec::new())
}

/// `run`, with each minute of the limits written to `tape`.
pub fn run_taped(
    d: &Data,
    cfg: &Cfg,
    c: &Clock,
    close: Close,
    tape: &mut Vec<Tape>,
) -> Option<Out> {
    let ((el, es), (late_buy, late_sell)) = entry(d, c.entry)?;
    let qty = cfg.leg_usd / f64::midpoint(el, es);
    let (ql, qs) = (
        if cfg.long { qty } else { 0.0 },
        if cfg.short { qty } else { 0.0 },
    );
    let mut o = Out {
        entry_long: el,
        entry_short: es,
        late_buy,
        late_sell,
        ..Out::default()
    };
    let (mut open_l, mut open_s) = (ql, qs);
    let mut fills: Vec<Fill> = Vec::new();
    for k in (1..=cfg.start_min).rev() {
        let a = c.end - k * MIN;
        let Some(m) = minute(d, cfg, c, a, (open_l, open_s), &mut o) else {
            continue;
        };
        let before = (o.up_beyond, o.dn_beyond);
        let from = d.prints.partition_point(|p| p.t < a + SEC);
        for p in d.prints.iter().skip(from).take_while(|p| p.t < a + MIN) {
            if let Some(up) = m.up.filter(|up| p.p > *up) {
                o.up_beyond += p.p * p.q;
                if open_l > 0.0 {
                    let q = open_l.min(p.q);
                    open_l = if open_l - q < qty * DUST {
                        0.0
                    } else {
                        open_l - q
                    };
                    o.dist += q * (up - m.f);
                    o.up_min.get_or_insert(k);
                    fills.push(Fill {
                        t: p.t,
                        up: true,
                        q,
                        price: up,
                    });
                }
            }
            if let Some(dn) = m.dn.filter(|dn| p.p < *dn) {
                o.dn_beyond += p.p * p.q;
                if open_s > 0.0 {
                    let q = open_s.min(p.q);
                    open_s = if open_s - q < qty * DUST {
                        0.0
                    } else {
                        open_s - q
                    };
                    o.dist += q * (m.f - dn);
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
        tape.push(Tape {
            beyond_up: o.up_beyond - before.0,
            beyond_dn: o.dn_beyond - before.1,
            open_long: if ql > 0.0 { open_l / ql } else { 0.0 },
            open_short: if qs > 0.0 { open_s / qs } else { 0.0 },
            ..tape_of(d, a, k, &m)
        });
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
    o.costs = ql.min(qs) * (es - el) - fees + o.funding;
    o.up_frac = if ql > 0.0 { (ql - open_l) / ql } else { 0.0 };
    o.dn_frac = if qs > 0.0 { (qs - open_s) / qs } else { 0.0 };
    risk(d, c, &fills, (ql, qs), (el, es), &mut o);
    Some(o)
}

/// The loss to cover and the run against a lone leg, by the mark's minutes.
fn risk(d: &Data, c: &Clock, fills: &[Fill], q: (f64, f64), e: (f64, f64), o: &mut Out) {
    let (qty, el, es) = (q.0.max(q.1), e.0, e.1);
    let from = d.mark.partition_point(|b| b.t + MIN <= c.entry);
    for b in d.mark.iter().skip(from).take_while(|b| b.t < c.end) {
        let (l, s, r) = state(fills, b.t + MIN, q.0, q.1, el, es);
        for price in [b.l, b.h] {
            o.need = o.need.max(-(r + l * (price - el) + s * (es - price)));
        }
        if l - s > qty * 0.01 {
            o.against = o.against.max((el - b.l) / el * 100.0);
        } else if s - l > qty * 0.01 {
            o.against = o.against.max((b.h - es) / es * 100.0);
        }
    }
}

/// No pair: the same two limits as opening orders laid at the entry moment (before the ban), where they stay - after the ban
/// nothing new may be placed; each fill is held to the settlement.
pub fn laid(d: &Data, cfg: &Cfg, c: &Clock, settle: f64) -> Option<Out> {
    let f = running(&d.index, c.entry, c)?;
    let mark = closed(&d.mark, c.entry);
    let qty = cfg.leg_usd / f;
    let mut o = Out::default();
    let (up, up_touched) = placed(cfg, mark, f * (1.0 + cfg.x), true);
    let (dn, dn_touched) = placed(cfg, mark, f * (1.0 - cfg.x), false);
    o.on_bound = u32::from(up_touched) + u32::from(dn_touched);
    let (mut open_up, mut open_dn) = (qty, qty);
    let from = d.prints.partition_point(|p| p.t < c.entry + SEC);
    for p in d.prints.iter().skip(from).take_while(|p| p.t < c.end) {
        // `side`: -1 the sell filled (a short is held), +1 the buy filled (a long)
        let mut hold = |open: &mut f64, limit: f64, side: f64| {
            let q = open.min(p.q);
            *open = if *open - q < qty * DUST {
                0.0
            } else {
                *open - q
            };
            let held: f64 = d
                .funding
                .iter()
                .filter(|x| x.0 > p.t && x.0 < c.end)
                .map(|&(_, rate, m)| -side * q * m * rate)
                .sum();
            o.funding += held;
            o.pnl += side * q * (settle - limit) - q * limit * MAKER - q * settle * TAKER + held;
        };
        if let Some(up) = up.filter(|up| p.p > *up && open_up > 0.0) {
            hold(&mut open_up, up, -1.0);
        }
        if let Some(dn) = dn.filter(|dn| p.p < *dn && open_dn > 0.0) {
            hold(&mut open_dn, dn, 1.0);
        }
    }
    o.up_frac = (qty - open_up) / qty;
    o.dn_frac = (qty - open_dn) / qty;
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
