//! One way into one row's lot and everything that can take it out: the size at the send, the fill, the stop line beyond the furthest
//! print, the limit at one risk, and the colour.

use super::super::day::Day;
use super::way::{Exits, How, Prints, LATENCY, LIMIT_FROM, MAKER, TAKER};
use alpha::wickentry::book::walk::price;
use alpha::wickentry::book::Book;

/// Ways in after the stamp; `MAIN` is the one that carries the word.
pub const DELAYS: [i64; 4] = [250, 300, 350, 500];
pub const MAIN: usize = 2;
/// The stop beyond the furthest print, in pushes.
pub const KS: [f64; 3] = [0.5, 1.0, 2.0];
/// The deposit's $ in one limit, and what a stop may cost.
pub const FULL: f64 = 500.0;
pub const COST: f64 = 5.0;
/// Out at this after the stamp (the stairs' first steps).
pub const TEN: i64 = 10_000;

/// Where a lot's prices come from: the books of its three moments, or the prints.
#[derive(Clone, Copy)]
pub enum Pricer<'a> {
    Book {
        send: &'a Book,
        fill: &'a Book,
        stands: &'a Book,
    },
    Prints(&'a Day),
}

/// The book's side a market order of ours takes: `buy` walks the asks (-1), a sale the bids (+1).
pub fn book_side(buy: bool) -> i8 {
    if buy {
        -1
    } else {
        1
    }
}

pub fn top(b: &Book, buy: bool) -> f64 {
    if buy {
        b.ask
    } else {
        b.bid
    }
}

/// The mean price of `usd` $ by a market order in this book.
pub fn book_in(b: &Book, buy: bool, usd: f64) -> f64 {
    price(b, book_side(buy), usd / top(b, buy))
}

impl Pricer<'_> {
    /// Our side's best price at the send.
    fn best(&self, buy: bool, send: i64) -> f64 {
        match self {
            Pricer::Book { send: b, .. } => top(b, buy),
            Pricer::Prints(d) => d.last(send),
        }
    }

    fn fill(&self, buy: bool, at: i64, usd: f64) -> Option<f64> {
        match self {
            Pricer::Book { fill, .. } => Some(book_in(fill, buy, usd)),
            Pricer::Prints(d) => d.vwap(at, buy, usd).map(|x| x.0),
        }
    }

    /// Whether a limit at `limit` is marketable when it arrives: the other side of the book is at it or better.
    fn passed(&self, side: f64, limit: f64, at: i64) -> bool {
        let x = match self {
            // a long's limit sells to the bids, a short's buys from the asks
            Pricer::Book { stands, .. } => top(stands, side < 0.0),
            Pricer::Prints(d) => d.last(at),
        };
        side * (x - limit) >= 0.0
    }
}

/// What is known of a row before any size: the same for every stop and size.
pub struct Ground<'a> {
    pub day: &'a Day,
    /// the last price before the stamp, and the row's way
    pub r: f64,
    pub w: f64,
    pub send: i64,
    pub fill: i64,
    /// the furthest print from the stamp to the send, in the row's way
    pub far: f64,
    pub colour: Option<i64>,
    pub end: i64,
    pub stopped: Option<i64>,
}

/// The further of two prices in the way `w`.
pub fn further(w: f64, a: f64, b: f64) -> f64 {
    if w > 0.0 {
        a.max(b)
    } else {
        a.min(b)
    }
}

/// The furthest print of `[s, send]` in the way `w`; the price before the stamp when nothing was printed.
pub fn furthest(day: &Day, s: i64, send: i64, w: f64, r: f64) -> f64 {
    let (lo, hi) = day.range(s, send + 1);
    let x = if w > 0.0 { hi } else { lo };
    if x.is_finite() {
        x
    } else {
        r
    }
}

/// The stop line `k` pushes beyond the furthest print, the push from the price before the stamp.
pub fn stop_line(r: f64, far: f64, k: f64) -> f64 {
    far + k * (far - r)
}

/// The size of a lot: `FULL`, less when the way from our best price to the stop line, plus 0.07 %, would cost over `COST`.
pub fn size(best: f64, stop: f64) -> f64 {
    let cost = ((stop - best) / best).abs() * 100.0 + 2.0 * TAKER;
    FULL.min(COST / (cost / 100.0))
}

/// The limit's distance from the entry: the gain after fees equals the loss at the stop after fees, %.
pub fn one_risk(risk: f64) -> f64 {
    risk + 2.0 * TAKER + TAKER + MAKER
}

#[derive(Clone)]
pub struct Trade {
    pub usd: f64,
    pub entry: f64,
    pub risk: f64,
    pub limit: f64,
    /// the ways out with the limit at one risk, and with the limit at the price before the stamp
    pub ex: Exits,
    pub back: Exits,
    /// less than our size printed beyond the limit in its ms, and the share filled by the time the market order arrives
    pub thin: bool,
    pub part: f64,
    /// each moment a way out may be: the best and the worst print from the fill to it, and the first print of our side from it on
    pub run: Vec<(i64, f64, f64, f64)>,
}

impl Ground<'_> {
    pub fn side(&self) -> f64 {
        -self.w
    }

    pub fn buy(&self) -> bool {
        self.w < 0.0
    }

    fn prints(&self) -> Prints<'_> {
        Prints {
            t: &self.day.t,
            p: &self.day.p,
            usd: &self.day.usd,
        }
    }

    /// The lot with a stop `k` pushes out, of `FULL` $ or sized by what the stop would cost.
    pub fn trade(&self, pricer: Pricer<'_>, k: f64, sized: bool) -> Option<Trade> {
        let (side, buy) = (self.side(), self.buy());
        let usd = if sized {
            let best = pricer.best(buy, self.send);
            size(best, stop_line(self.r, further(self.w, self.far, best), k))
        } else {
            FULL
        };
        let entry = pricer.fill(buy, self.fill, usd)?;
        if !(entry.is_finite() && usd > 0.0) {
            return None;
        }
        let stop = stop_line(self.r, further(self.w, self.far, entry), k);
        let risk = self.w * (stop - entry) / entry * 100.0;
        let limit = entry * (1.0 + side * one_risk(risk) / 100.0);
        let prints = self.prints();
        let base = Exits {
            fill: self.fill,
            touch: prints.touch(side, stop, self.fill),
            colour: self.colour,
            end: self.end,
            stopped: self.stopped,
            ..Exits::default()
        };
        let with = |at: f64| Exits {
            limit: prints.through(side, at, self.fill),
            passed: pricer.passed(side, at, self.fill + LIMIT_FROM),
            ..base
        };
        let (ex, back) = (with(limit), with(self.r));
        let coins = usd / entry;
        let (mut thin, mut part) = (false, 1.0);
        if let (false, Some((_, t))) = (ex.passed, ex.limit) {
            let want = coins * limit;
            thin = prints.beyond(side, limit, t, t) < want;
            let (at, _) = ex.market();
            part = (prints.beyond(side, limit, t, at.max(t)) / want).min(1.0);
        }
        let mut moments = vec![
            base.touch.map(|x| super::way::stop_arrives(x.1, self.fill)),
            self.colour.map(|e| e + LATENCY),
            Some(self.fill + LIMIT_FROM),
            Some(self.end),
            self.stopped,
            ex.limit.map(|x| x.1),
            back.limit.map(|x| x.1),
        ];
        moments.sort_unstable();
        moments.dedup();
        let run = moments
            .into_iter()
            .flatten()
            .map(|m| {
                let (hi, lo) = prints.excursion(side, entry, self.fill, m);
                let out = self.day.first(m, side < 0.0);
                let out = if out.is_finite() {
                    out
                } else {
                    self.day.last(m)
                };
                (m, hi, lo, out)
            })
            .collect();
        Some(Trade {
            usd,
            entry,
            risk,
            limit,
            ex,
            back,
            thin,
            part,
            run,
        })
    }
}

/// The way out a row of the tables reads.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Out {
    /// the limit at one risk, standing until the colour breaks
    O1,
    /// the colour alone
    O2,
    /// the limit at the price before the stamp instead
    Back,
    /// the stop, else out at this moment (the stairs)
    Ten(i64),
    /// O1 and O2 with a plain clock in the colour's place
    ClockO1(i64),
    ClockO2(i64),
}

impl Trade {
    pub fn plan(&self, out: Out) -> Exits {
        let bare = |e: Exits| Exits {
            limit: None,
            passed: false,
            ..e
        };
        let clocked = |e: Exits, at: i64| Exits {
            colour: None,
            clock: Some(at),
            ..e
        };
        match out {
            Out::O1 => self.ex,
            Out::O2 => bare(self.ex),
            Out::Back => self.back,
            Out::Ten(at) => clocked(bare(self.ex), at),
            Out::ClockO1(at) => clocked(self.ex, at),
            Out::ClockO2(at) => clocked(bare(self.ex), at),
        }
    }

    /// The first print of our side from `at` on: a market way out as the live rule prices it.
    pub fn first_print(&self, at: i64) -> f64 {
        self.run
            .iter()
            .find(|x| x.0 == at)
            .map_or(f64::NAN, |x| x.3)
    }

    /// The price a maker exit of this way out has.
    pub fn maker_price(&self, out: Out, r: f64) -> f64 {
        if out == Out::Back {
            r
        } else {
            self.limit
        }
    }

    pub fn excursion(&self, at: i64) -> (f64, f64) {
        self.run
            .iter()
            .find(|x| x.0 == at)
            .map_or((f64::NAN, f64::NAN), |x| (x.1, x.2))
    }
}

/// A lot's return after fees, % of the entry: in at market, out at `exit`, a maker fill or a market one.
pub fn ret(side: f64, entry: f64, exit: f64, how: How) -> f64 {
    let fee = if how == How::Limit { MAKER } else { TAKER };
    side * (exit / entry - 1.0) * 100.0 - TAKER - fee
}
