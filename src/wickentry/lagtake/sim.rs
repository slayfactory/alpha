//! The trade of PS-1522 on two print series. Pure: no file, no clock. Times are ms of the exchanges (trade time), lateness in ms.
//!
//! A decision uses only what the robot holds then: a print of an exchange is known at `trade time + that exchange's way + its lateness`.
//! dir = +1 a rise (we buy on Bybit), -1 a fall (we sell). Binance prices are the reference; a Bybit price times `st` (the standing
//! difference) is in Binance's units.

use crate::wickentry::bybit::price::exit_at;
use std::collections::BTreeSet;

pub const HOUR_MS: i64 = 3_600_000;
pub const DAY_MS: i64 = 86_400_000;
/// 1 December 2026 00:00 UTC: nothing at or after this ms is read (December is closed).
pub const DEC_1: i64 = 20_788 * DAY_MS;

// The 5 ms of the page in named parts (the owner: «для того чтобы считать межбирж нужно учитывать задержки фидов на гео»).
/// Binance's print until our server has it (feed + place) beyond the calm: 0; the measured lateness of a print is added on top.
pub const BN_FEED_MS: i64 = 0;
/// Our program.
pub const OUR_MS: i64 = 4;
/// The way of the order to Bybit.
pub const ORDER_WAY_MS: i64 = 1;
/// Bybit's print until our server has it.
pub const BY_FEED_MS: i64 = 1;

pub const MOVE: f64 = 0.025;
pub const REF_AGO_MS: i64 = 1_000;
pub const TAKE_USD: f64 = 500.0;
pub const FILL_MS: i64 = 5;
pub const QUOTE_MS: i64 = 1_000;
const STALE_AFTER_MS: i64 = 6;
const STALE_GAP: f64 = 0.003;
/// An entry in the last 5 minutes of an hour also reads the next hour.
pub const TAIL_MS: i64 = 300_000;
pub const STANDING_MS: i64 = 600_000;
const STANDING_MIN: usize = 300;
/// A Bybit price older than this is no price for the standing difference.
const STANDING_OLD_MS: i64 = 900_000;
const CALM_FROM_MS: i64 = 300_000;
const CALM_TO_MS: i64 = 5_000;
const CALM_MIN: usize = 5;
const BURST_MS: i64 = 60_000;
const EPS: f64 = 1e-12;

/// One exchange's prints in time order. `lag` = receive time less trade time at the vendor, ms (NaN = unknown).
#[derive(Clone, Debug, Default)]
pub struct Prints {
    pub t: Vec<i64>,
    pub p: Vec<f64>,
    /// the taker sold
    pub sell: Vec<bool>,
    pub usd: Vec<f64>,
    pub lag: Vec<f64>,
}

impl Prints {
    pub fn push(&mut self, t: i64, p: f64, sell: bool, usd: f64, lag: f64) {
        self.t.push(t);
        self.p.push(p);
        self.sell.push(sell);
        self.usd.push(usd);
        self.lag.push(lag);
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.t.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.t.is_empty()
    }

    /// How many prints stand at or before `at`.
    #[must_use]
    pub fn upto(&self, at: i64) -> usize {
        self.t.partition_point(|&t| t <= at)
    }

    /// The last print at or before index `i` of the takers `sell`.
    fn last_of(&self, i: usize, sell: bool) -> Option<usize> {
        (0..=i).rev().find(|&k| self.sell[k] == sell)
    }
}

/// One cell.
#[derive(Clone, Copy, Debug)]
pub struct Cfg {
    pub name: &'static str,
    /// the gap that must be there to be locked, and the limit's distance from Binance's price (a fraction)
    pub gap: f64,
    /// the old row: the gap by the last prints of either side (the limit stays 0.5 %)
    pub by_last: bool,
    /// the measured lateness of each print is added to its way
    pub measured: bool,
    pub our_ms: i64,
    pub way_ms: i64,
    pub by_feed_ms: i64,
    /// the prints of the arrival's own ms can fill us
    pub own_ms: bool,
    /// the share of every printed size we could have had (RPI)
    pub cut: f64,
    /// the critic's probe: no quote rule, an unfilled order is followed as if held
    pub critic: bool,
}

const PAGE: Cfg = Cfg {
    name: "flat",
    gap: 0.005,
    by_last: false,
    measured: false,
    our_ms: OUR_MS,
    way_ms: ORDER_WAY_MS,
    by_feed_ms: BY_FEED_MS,
    own_ms: false,
    cut: 1.0,
    critic: false,
};

/// The cell that goes on (Amendment 1), the page's flat cell and its four neighbours, the curves and the rows.
#[must_use]
pub fn cells() -> Vec<Cfg> {
    let m = Cfg {
        name: "measured",
        measured: true,
        ..PAGE
    };
    // a flat arrival at `ms`: the program 2 ms at 3, else the order's way is longer (what the trigger knows does not change)
    let at = |name, ms: i64| {
        let our_ms = if ms < 5 { ms - ORDER_WAY_MS } else { OUR_MS };
        Cfg {
            name,
            our_ms,
            way_ms: ms - our_ms,
            ..PAGE
        }
    };
    vec![
        m,
        PAGE,
        Cfg {
            name: "gap0.1",
            gap: 0.001,
            ..PAGE
        },
        Cfg {
            name: "gap1",
            gap: 0.01,
            ..PAGE
        },
        at("arr3", 3),
        at("arr9", 9),
        at("arr7", 7),
        at("arr12", 12),
        at("arr20", 20),
        at("arr35", 35),
        Cfg {
            name: "bybit3",
            by_feed_ms: 3,
            ..PAGE
        },
        Cfg {
            name: "bybit5",
            by_feed_ms: 5,
            ..PAGE
        },
        Cfg {
            name: "own_ms",
            own_ms: true,
            ..m
        },
        Cfg {
            name: "rpi",
            cut: 0.65,
            ..m
        },
        Cfg {
            name: "lastgap",
            gap: 0.01,
            by_last: true,
            ..m
        },
        Cfg {
            name: "critic",
            critic: true,
            ..PAGE
        },
    ]
}

/// The lateness of one trigger's prints: the receive lag less the calm median of the same file.
#[derive(Clone, Copy, Debug, Default)]
pub struct Late {
    pub bn_base: Option<f64>,
    pub by_base: Option<f64>,
    /// the trigger print's own lateness (what a print of ours without a lag takes)
    pub bn_trig: f64,
    /// the class medians used where a base is missing
    pub bn_fall: f64,
    pub by_fall: f64,
}

impl Late {
    #[must_use]
    pub fn bn(&self, lag: f64) -> f64 {
        match self.bn_base {
            Some(m) if lag.is_finite() => (lag - m).max(0.0),
            Some(_) => self.bn_trig,
            None => self.bn_fall,
        }
    }

    #[must_use]
    pub fn by(&self, lag: f64) -> f64 {
        match self.by_base {
            Some(m) if lag.is_finite() => (lag - m).max(0.0),
            _ => self.by_fall,
        }
    }
}

/// The median receive lag of the calm five minutes before `at` (300 to 5 s); `None` under five prints.
#[must_use]
pub fn calm_median(p: &Prints, at: i64) -> Option<f64> {
    let a = p.t.partition_point(|&t| t < at - CALM_FROM_MS);
    let b = p.t.partition_point(|&t| t < at - CALM_TO_MS);
    let v: Vec<f64> = p.lag[a..b.max(a)]
        .iter()
        .copied()
        .filter(|x| x.is_finite())
        .collect();
    if v.len() < CALM_MIN {
        return None;
    }
    median(v)
}

#[must_use]
pub fn median(mut v: Vec<f64>) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(f64::total_cmp);
    let m = v.len() / 2;
    Some(if v.len() % 2 == 1 {
        v[m]
    } else {
        f64::midpoint(v[m - 1], v[m])
    })
}

/// The median over the 10 minutes ending at `t_ref` of Binance over Bybit (1 ms old), one sample a second.
#[must_use]
pub fn standing(bn: &Prints, by: &Prints, t_ref: i64) -> Option<f64> {
    let v: Vec<f64> = (0..=STANDING_MS / 1_000)
        .filter_map(|k| {
            let s = t_ref - STANDING_MS + k * 1_000;
            let (i, j) = (bn.upto(s), by.upto(s - BY_FEED_MS));
            (i > 0 && j > 0 && s - by.t[j - 1] < STANDING_OLD_MS).then(|| bn.p[i - 1] / by.p[j - 1])
        })
        .collect();
    if v.len() < STANDING_MIN {
        return None;
    }
    median(v)
}

/// One trigger candidate: a Binance print 2.5 % from the last print at least 1 s earlier.
#[derive(Clone, Copy, Debug)]
pub struct Trig {
    pub i: usize,
    pub dir: f64,
    pub st: f64,
    pub late: Late,
}

#[derive(Clone, Copy, Debug)]
pub struct Order {
    /// Binance's price of the gap (the side of the one who leaves)
    pub le: f64,
    /// Bybit's price of the gap (the side of the one who enters), Bybit's units
    pub en: f64,
    pub gap: f64,
    pub arrive: i64,
}

/// The order of the trigger, if a gap of the cell's size can be locked with what is known at the decision.
#[must_use]
pub fn order(c: &Cfg, bn: &Prints, by: &Prints, tr: &Trig) -> Option<Order> {
    let t = bn.t[tr.i];
    let lat = if c.measured {
        tr.late.bn(bn.lag[tr.i])
    } else {
        0.0
    };
    let known = (t + BN_FEED_MS) as f64 + lat;
    let enter_sell = tr.dir < 0.0;
    let feed = c.by_feed_ms as f64;
    let j = (0..by.upto((known - feed).floor() as i64))
        .rev()
        .find(|&j| {
            (c.by_last || by.sell[j] == enter_sell) && {
                let l = if c.measured {
                    tr.late.by(by.lag[j])
                } else {
                    0.0
                };
                by.t[j] as f64 + feed + l <= known + EPS
            }
        })?;
    let en = by.p[j];
    let le = if c.by_last {
        bn.p[tr.i]
    } else {
        bn.p[bn.last_of(tr.i, !enter_sell)?]
    };
    let gap = tr.dir * (le / (en * tr.st) - 1.0);
    if gap < c.gap - EPS {
        return None;
    }
    Some(Order {
        le,
        en,
        gap,
        arrive: (known + (c.our_ms + c.way_ms) as f64).floor() as i64,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// takers printed at the limit or better within 5 ms of the arrival
    Window,
    /// none in 5 ms, the next one within 1 s stood at the limit or better
    Quote,
    /// the next taker of our side got a worse price: no trade
    Worse,
    /// no taker of our side within 1 s: no trade
    Silent,
    /// the critic's probe only: unfilled, followed as if held at Bybit's last price
    Hyp,
}

impl Kind {
    #[must_use]
    pub fn filled(self) -> bool {
        matches!(self, Kind::Window | Kind::Quote)
    }

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Kind::Window => "window",
            Kind::Quote => "quote",
            Kind::Worse => "worse",
            Kind::Silent => "silent",
            Kind::Hyp => "hyp",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Fill {
    pub kind: Kind,
    pub usd: f64,
    /// Bybit's units
    pub px: f64,
}

/// The IOC at its arrival.
#[must_use]
pub fn fill(c: &Cfg, by: &Prints, tr: &Trig, o: &Order) -> Fill {
    let dir = tr.dir;
    let limit_gap = if c.by_last { PAGE.gap } else { c.gap };
    let lim = o.le * (1.0 - dir * limit_gap);
    let want = dir < 0.0;
    let ok = |k: usize| dir * (lim - by.p[k] * tr.st) >= -EPS * lim;
    let from = by.upto(o.arrive - i64::from(c.own_ms));
    let (mut got, mut coins) = (0.0, 0.0);
    for k in from..by.upto(o.arrive + FILL_MS) {
        if by.sell[k] == want && ok(k) && got < TAKE_USD {
            let x = (by.usd[k] * c.cut).min(TAKE_USD - got);
            got += x;
            coins += x / by.p[k];
        }
    }
    if got > 0.0 {
        return Fill {
            kind: Kind::Window,
            usd: got,
            px: got / coins,
        };
    }
    if c.critic {
        let j = by.upto(o.arrive);
        return Fill {
            kind: Kind::Hyp,
            usd: 0.0,
            px: if j > 0 { by.p[j - 1] } else { o.en },
        };
    }
    let next = (from..by.upto(o.arrive + QUOTE_MS)).find(|&k| by.sell[k] == want);
    let none = |kind| Fill {
        kind,
        usd: 0.0,
        px: f64::NAN,
    };
    match next {
        Some(k) if ok(k) => Fill {
            kind: Kind::Quote,
            usd: (by.usd[k] * c.cut).min(TAKE_USD),
            px: by.p[k],
        },
        Some(_) => none(Kind::Worse),
        None => none(Kind::Silent),
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Leave {
    /// a Bybit reached Binance, b Binance back at our entry, c the stop, o neither until the end
    pub how: char,
    /// the ms of the print (as known) that called the exit
    pub call: i64,
    /// the arrival of the exit order
    pub x: i64,
    /// by PS-1513's rule; NaN = no print of our side within 1 s either way
    pub px: f64,
    /// the price the call was made on, for a price-less exit
    pub model: f64,
    /// Bybit's move our way from the entry at the call
    pub follow: f64,
    /// Binance's return from the trigger's price at the call
    pub back: f64,
    /// Bybit's best and worst move from the entry while we held
    pub mfe: f64,
    pub mae: f64,
    /// an exit (a) that is 0.3 % behind again 6 ms later
    pub stale: bool,
}

type Last = Option<(i64, f64)>;

/// What one print tells the one who holds.
#[derive(Clone, Copy)]
struct Told {
    known: f64,
    t: i64,
    bybit: bool,
    p: f64,
}

/// The end of the file that closes what nothing else closes.
#[must_use]
pub fn end_of(arrive: i64, have: &BTreeSet<i64>) -> i64 {
    let h = arrive.div_euclid(HOUR_MS);
    let mut end = (h + 1) * HOUR_MS;
    if arrive - h * HOUR_MS >= HOUR_MS - TAIL_MS && have.contains(&(h + 1)) {
        end += HOUR_MS;
    }
    end.min(DEC_1)
}

/// The exit by state: no clock. `o.le` and `px` give the three lines; only prints made after our arrival count.
#[must_use]
pub fn leave(c: &Cfg, bn: &Prints, by: &Prints, tr: &Trig, o: &Order, px: f64, end: i64) -> Leave {
    let (dir, st) = (tr.dir, tr.st);
    let arrive = o.arrive;
    // a long leaves by selling
    let leave_sell = dir > 0.0;
    let eb = px * st;
    let gap_e = dir * (o.le / eb - 1.0);
    let mut out = Leave {
        how: 'o',
        call: end,
        x: arrive,
        px: f64::NAN,
        model: px,
        follow: 0.0,
        back: 0.0,
        mfe: 0.0,
        mae: 0.0,
        stale: false,
    };
    let lat_by = |k: usize| {
        if c.measured {
            tr.late.by(by.lag[k])
        } else {
            0.0
        }
    };
    let lat_bn = |k: usize| {
        if c.measured {
            tr.late.bn(bn.lag[k])
        } else {
            0.0
        }
    };
    let mut wide = 2_000;
    loop {
        let upto = (arrive + wide).min(end - 1);
        let mut told: Vec<Told> = Vec::new();
        for k in by.upto(arrive)..by.upto(upto) {
            if by.sell[k] == leave_sell {
                told.push(Told {
                    known: (by.t[k] + c.by_feed_ms) as f64 + lat_by(k),
                    t: by.t[k],
                    bybit: true,
                    p: by.p[k],
                });
            }
        }
        for k in bn.upto(arrive)..bn.upto(upto) {
            if bn.sell[k] == leave_sell {
                told.push(Told {
                    known: (bn.t[k] + BN_FEED_MS) as f64 + lat_bn(k),
                    t: bn.t[k],
                    bybit: false,
                    p: bn.p[k],
                });
            }
        }
        told.sort_by(|a, b| a.known.total_cmp(&b.known));
        // the newest print of each exchange the holder has: (trade ms, price)
        let (mut yb, mut bb): (Last, Last) = (None, None);
        let (mut mfe, mut mae) = (0.0_f64, 0.0_f64);
        let mut n = 0;
        while n < told.len() {
            let ms = told[n].known.floor() as i64;
            // past the window that was read, a later print of one exchange may be missing: read a wider one
            if ms > arrive + wide && upto < end - 1 {
                break;
            }
            while n < told.len() && told[n].known.floor() as i64 == ms {
                let x = told[n];
                let held = if x.bybit { &mut yb } else { &mut bb };
                // a print that comes late does not undo a newer one
                if held.is_none_or(|h| x.t >= h.0) {
                    *held = Some((x.t, x.p));
                }
                n += 1;
            }
            if let Some((_, y)) = yb {
                let m = dir * (y * st / eb - 1.0);
                mfe = mfe.max(m);
                mae = mae.min(m);
            }
            let b = bb.is_some_and(|(_, p)| dir * (p / eb - 1.0) <= EPS);
            let a = match (bb, yb) {
                (Some((_, p)), Some((_, y))) => dir * (p / (y * st) - 1.0) <= EPS,
                _ => false,
            };
            let stop = yb.is_some_and(|(_, y)| dir * (y * st / eb - 1.0) <= -gap_e + EPS);
            if !(a || b || stop) {
                continue;
            }
            out.how = if b {
                'b'
            } else if a {
                'a'
            } else {
                'c'
            };
            out.call = ms;
            out.x = ms + c.our_ms + c.way_ms;
            out.model = yb.map_or_else(
                || {
                    (0..by.upto(ms))
                        .rev()
                        .find(|&k| by.sell[k] == leave_sell)
                        .map_or(px, |k| by.p[k])
                },
                |x| x.1,
            );
            out.follow = yb.map_or(0.0, |(_, y)| dir * (y * st / eb - 1.0));
            out.back = bb.map_or(0.0, |(_, p)| dir * (o.le / p - 1.0));
            (out.mfe, out.mae) = (mfe, mae);
            let sd = if dir > 0.0 { 1 } else { -1 };
            out.px = exit_at(&by.t, &by.p, &by.sell, sd, out.x)
                .own
                .unwrap_or(f64::NAN);
            if out.how == 'a' {
                let after = ms + STALE_AFTER_MS;
                let last = |p: &Prints| {
                    (p.upto(arrive)..p.upto(after))
                        .rev()
                        .find(|&k| p.sell[k] == leave_sell)
                        .map(|k| p.p[k])
                };
                if let (Some(z), Some(y)) = (last(bn), last(by)) {
                    out.stale = dir * (z / (y * st) - 1.0) >= STALE_GAP;
                }
            }
            return out;
        }
        if upto >= end - 1 {
            (out.mfe, out.mae) = (mfe, mae);
            out.follow = yb.map_or(0.0, |(_, y)| dir * (y * st / eb - 1.0));
            out.back = bb.map_or(0.0, |(_, p)| dir * (o.le / p - 1.0));
            // closed at the last print of the file: our side's, else any, else the price paid
            let (a, z) = (by.upto(arrive), by.upto(end - 1));
            let last = (a..z)
                .rev()
                .find(|&k| by.sell[k] == leave_sell)
                .or_else(|| (a..z).next_back())
                .or_else(|| z.checked_sub(1));
            if let Some(k) = last {
                out.px = by.p[k];
                out.x = by.t[k].max(arrive);
                out.model = by.p[k];
            } else {
                out.px = px;
            }
            return out;
        }
        wide *= 10;
    }
}

/// What the same trigger earns as a taker on Binance itself: the first print of our side after the arrival, out by the same rule.
#[must_use]
pub fn on_binance(bn: &Prints, dir: f64, arrive: i64, x: i64) -> (f64, f64) {
    let want = dir < 0.0;
    let entry = (bn.upto(arrive)..bn.upto(arrive + QUOTE_MS))
        .find(|&k| bn.sell[k] == want)
        .map_or(f64::NAN, |k| bn.p[k]);
    let sd = if dir > 0.0 { 1 } else { -1 };
    let out = exit_at(&bn.t, &bn.p, &bn.sell, sd, x)
        .own
        .unwrap_or(f64::NAN);
    (entry, out)
}

/// One order and what became of it.
#[derive(Clone, Debug)]
pub struct Rec {
    pub cell: usize,
    pub t: i64,
    pub dir: f64,
    /// the move of the trigger print from its reference
    pub mv: f64,
    pub o: Order,
    pub st: f64,
    pub fill: Fill,
    /// `None` = no trade
    pub leave: Option<Leave>,
    /// ms since the order before it of the same coin and side
    pub since: i64,
    /// Bybit made half of the gap within 1 s of the arrival (hindsight, a count)
    pub came: bool,
    pub bn_in: f64,
    pub bn_out: f64,
    /// the lateness of the trigger print, Binance, and of Bybit about it (NaN = no measure)
    pub lat_bn: f64,
    pub lat_by: f64,
    /// Binance prints in the last 24 ms
    pub p24: usize,
    /// the lateness added to the arrival (0 in a flat cell)
    pub used: f64,
}

/// What one burst (the first move print after 60 s quiet, coin and side) says of the feeds.
#[derive(Clone, Copy, Debug)]
pub struct Burst {
    pub t: i64,
    pub dir: f64,
    pub p24: usize,
    pub lat_bn: f64,
    pub lat_by: f64,
}

/// The class of prints in 24 ms: under 100, 100 - 1 000, over.
#[must_use]
pub fn class(p24: usize) -> usize {
    match p24 {
        0..=99 => 0,
        100..=999 => 1,
        _ => 2,
    }
}

/// What one cell carries for one coin from day to day: one order a coin and side.
#[derive(Clone, Copy, Debug)]
pub struct State {
    /// no order at or before this ms (the trade is on)
    busy: [i64; 2],
    /// unfilled: no order until the print has stood under 2.5 % from its reference, at or after this ms
    wait: [Option<i64>; 2],
    last: [i64; 2],
}

impl Default for State {
    fn default() -> Self {
        State {
            busy: [i64::MIN; 2],
            wait: [None; 2],
            last: [i64::MIN / 2; 2],
        }
    }
}

impl State {
    /// A day without a move: the print stood under 2.5 %.
    pub fn quiet(&mut self) {
        self.wait = [None; 2];
    }
}

/// One coin's day.
#[derive(Default)]
pub struct Day {
    pub from: i64,
    pub to: i64,
    /// Binance, the tick store, with the vendor's lag of each print
    pub bn: Prints,
    /// Binance as the vendor received it (for the calm lag and the prints in 24 ms)
    pub vbn: Prints,
    pub by: Prints,
    /// the Bybit hours the vendor has
    pub have: BTreeSet<i64>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Fall {
    pub bn: [f64; 3],
    pub by: [f64; 3],
}

#[derive(Default)]
pub struct DayOut {
    pub recs: Vec<Rec>,
    pub bursts: Vec<Burst>,
    /// bursts without the Bybit hour / without a standing difference
    pub no_hour: usize,
    pub no_standing: usize,
    /// bursts whose lateness took a class median
    pub fallen: usize,
    /// a measured cell needed a class median and none was given: the coin is run again
    pub need_fall: bool,
}

/// The calm medians of Binance's and Bybit's receive lag.
type Base = (Option<f64>, Option<f64>);

/// The index of the reference print of each print: the last one at least 1 s earlier.
#[must_use]
pub fn refs(bn: &Prints) -> Vec<Option<usize>> {
    let mut j = 0;
    (0..bn.len())
        .map(|i| {
            while j < bn.len() && bn.t[j] <= bn.t[i] - REF_AGO_MS {
                j += 1;
            }
            j.checked_sub(1)
        })
        .collect()
}

/// The move of print `i` from its reference.
#[must_use]
pub fn move_of(bn: &Prints, r: usize, i: usize) -> f64 {
    bn.p[i] / bn.p[r] - 1.0
}

fn prints_24(d: &Day, i: usize) -> usize {
    let t = d.bn.t[i];
    let v = d.vbn.upto(t) - d.vbn.upto(t - 24);
    if v > 0 {
        v
    } else {
        d.bn.upto(t) - d.bn.upto(t - 24)
    }
}

/// The trigger print's Binance lateness and Bybit's about it, where the files can tell.
fn measured_at(d: &Day, i: usize, base: Base) -> (f64, f64) {
    let t = d.bn.t[i];
    let bn = match base.0 {
        Some(m) if d.bn.lag[i].is_finite() => (d.bn.lag[i] - m).max(0.0),
        _ => f64::NAN,
    };
    let by = base.1.map_or(f64::NAN, |m| {
        let (a, z) = (d.by.upto(t - 6), d.by.upto(t + 29));
        let near: Vec<f64> = d.by.lag[a..z].to_vec();
        let lag = median(near).or_else(|| d.by.upto(t).checked_sub(1).map(|k| d.by.lag[k]));
        lag.map_or(f64::NAN, |l| (l - m).max(0.0))
    });
    (bn, by)
}

/// Every order of one coin's day in every cell.
#[must_use]
pub fn run_day(cells: &[Cfg], states: &mut [State], d: &Day, fall: Option<&Fall>) -> DayOut {
    let mut out = DayOut::default();
    let rf = refs(&d.bn);
    let mut burst_at = [i64::MIN / 2; 2];
    // the standing difference of one reference print
    let mut held: (usize, Option<f64>) = (usize::MAX, None);
    // the calm medians of both files, as of the whole second
    let mut calm: (i64, Base) = (i64::MIN, (None, None));
    for i in 0..d.bn.len() {
        let t = d.bn.t[i];
        if t < d.from || t >= d.to {
            continue;
        }
        let Some(r) = rf[i] else { continue };
        let mv = move_of(&d.bn, r, i);
        for (s, side) in [-1.0, 1.0].into_iter().enumerate() {
            if side * mv < MOVE - EPS {
                for st in states.iter_mut() {
                    if st.wait[s].is_some_and(|a| t >= a) {
                        st.wait[s] = None;
                    }
                }
            }
        }
        if mv.abs() < MOVE - EPS {
            continue;
        }
        let dir = mv.signum();
        let s = usize::from(dir > 0.0);
        let first = t - burst_at[s] > BURST_MS;
        burst_at[s] = t;
        if !d.have.contains(&t.div_euclid(HOUR_MS)) {
            out.no_hour += usize::from(first);
            continue;
        }
        let free: Vec<usize> = (0..cells.len())
            .filter(|&c| t > states[c].busy[s] && states[c].wait[s].is_none())
            .collect();
        if free.is_empty() && !first {
            continue;
        }
        if held.0 != r {
            held = (r, standing(&d.bn, &d.by, d.bn.t[r]));
        }
        let Some(st) = held.1 else {
            out.no_standing += usize::from(first);
            continue;
        };
        let p24 = prints_24(d, i);
        // taken as of the whole second: the window ends 5 s before, so within a second it is the same five minutes
        let sec = t.div_euclid(1_000) * 1_000;
        if calm.0 != sec {
            calm = (sec, (calm_median(&d.vbn, sec), calm_median(&d.by, sec)));
        }
        let base = calm.1;
        let (lat_bn, lat_by) = measured_at(d, i, base);
        let missing = base.0.is_none() || base.1.is_none() || !d.bn.lag[i].is_finite();
        if first {
            out.bursts.push(Burst {
                t,
                dir,
                p24,
                lat_bn,
                lat_by,
            });
            out.fallen += usize::from(missing);
        }
        let k = class(p24);
        let bn_base = base.0.filter(|_| d.bn.lag[i].is_finite());
        let late = Late {
            bn_base,
            by_base: base.1,
            bn_trig: if lat_bn.is_finite() {
                lat_bn
            } else {
                fall.map_or(0.0, |f| f.bn[k])
            },
            bn_fall: fall.map_or(0.0, |f| f.bn[k]),
            by_fall: fall.map_or(0.0, |f| f.by[k]),
        };
        let tr = Trig { i, dir, st, late };
        for c in free {
            let cell = &cells[c];
            if cell.measured && missing && fall.is_none() {
                out.need_fall = true;
            }
            let Some(o) = order(cell, &d.bn, &d.by, &tr) else {
                continue;
            };
            let f = fill(cell, &d.by, &tr, &o);
            let held_on = f.kind.filled() || f.kind == Kind::Hyp;
            let l = held_on.then(|| {
                let end = end_of(o.arrive, &d.have);
                leave(cell, &d.bn, &d.by, &tr, &o, f.px, end)
            });
            let since = t - states[c].last[s];
            states[c].last[s] = t;
            match l {
                // the critic's probe counts from the call of the exit
                Some(l) if cell.critic => states[c].busy[s] = l.call + 5,
                Some(l) => states[c].busy[s] = l.x,
                None => states[c].wait[s] = Some(o.arrive),
            }
            let came = (d.by.upto(o.arrive)..d.by.upto(o.arrive + QUOTE_MS))
                .any(|k| dir * (d.by.p[k] / o.en - 1.0) >= o.gap / 2.0);
            let (bn_in, bn_out) = l.map_or((f64::NAN, f64::NAN), |l| {
                on_binance(&d.bn, dir, o.arrive, l.x)
            });
            out.recs.push(Rec {
                cell: c,
                t,
                dir,
                mv,
                o,
                st,
                fill: f,
                leave: l,
                since,
                came,
                bn_in,
                bn_out,
                lat_bn,
                lat_by,
                p24,
                used: if cell.measured {
                    late.bn(d.bn.lag[i])
                } else {
                    0.0
                },
            });
        }
    }
    out
}
