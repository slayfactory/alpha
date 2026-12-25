//! The way of one lot after its fill, over the prints alone: the page's one clock (a print reaches us in 4 ms, our order reaches the
//! exchange in 4 ms, the news of our fill comes 4 ms after it) and its orders. No price of a book here: a market way out is a moment.

/// A print to us, our order to the exchange, the news of our fill, ms.
pub const LATENCY: i64 = 4;
/// The limit is sent at the news of the fill and stands this long after it.
pub const LIMIT_FROM: i64 = 2 * LATENCY;
/// Fees, % of the $: market and limit, each way.
pub const TAKER: f64 = 0.035;
pub const MAKER: f64 = 0.014;

/// Why a lot left. The order of the variants is the order of a tie between two market orders of the same ms.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum How {
    Stop,
    /// the limit was already passed when it arrived: a market fill
    Passed,
    Colour,
    Clock,
    /// a live lot filled: the wave lot gives the deposit back
    Cut,
    /// the open block of days, or the last half hour before a delisting, ended it
    End,
    /// the tape of the coin stopped
    Stopped,
    Limit,
}

/// The prints of a coin from the stamp on, in the tape's order.
#[derive(Clone, Copy)]
pub struct Prints<'a> {
    pub t: &'a [i64],
    pub p: &'a [f64],
    pub usd: &'a [f64],
}

impl Prints<'_> {
    fn from(&self, at: i64) -> usize {
        self.t.partition_point(|&v| v < at)
    }

    fn each(&self, from: usize) -> impl Iterator<Item = (usize, i64, f64, f64)> + '_ {
        (from..self.t.len())
            .filter_map(|k| Some((k, *self.t.get(k)?, *self.p.get(k)?, *self.usd.get(k)?)))
    }

    /// The first print from the fill on at the stop line or beyond it: the side `side` of the lot is +1 long, -1 short.
    pub fn touch(&self, side: f64, stop: f64, fill: i64) -> Option<(usize, i64)> {
        self.each(self.from(fill))
            .find(|x| side * (x.2 - stop) <= 0.0)
            .map(|x| (x.0, x.1))
    }

    /// The first print strictly beyond the limit once it stands.
    pub fn through(&self, side: f64, limit: f64, fill: i64) -> Option<(usize, i64)> {
        self.each(self.from(fill + LIMIT_FROM))
            .find(|x| side * (x.2 - limit) > 0.0)
            .map(|x| (x.0, x.1))
    }

    /// The $ printed strictly beyond the limit in `[a, b]`.
    pub fn beyond(&self, side: f64, limit: f64, a: i64, b: i64) -> f64 {
        self.each(self.from(a))
            .take_while(|x| x.1 <= b)
            .filter(|x| side * (x.2 - limit) > 0.0)
            .map(|x| x.3)
            .sum()
    }

    /// Best and worst print of `[a, b]` against the entry, % in the lot's favour (>= 0 and <= 0).
    pub fn excursion(&self, side: f64, entry: f64, a: i64, b: i64) -> (f64, f64) {
        self.each(self.from(a))
            .take_while(|x| x.1 <= b)
            .fold((0.0_f64, 0.0_f64), |(hi, lo), x| {
                let m = side * (x.2 / entry - 1.0) * 100.0;
                (hi.max(m), lo.min(m))
            })
    }
}

/// When the stop's market order arrives: 4 ms after the later of the touch and the news of the fill.
pub fn stop_arrives(touch: i64, fill: i64) -> i64 {
    touch.max(fill + LATENCY) + LATENCY
}

/// The limit's first print, if any: `(print, ms)`.
pub type Through = Option<(usize, i64)>;

/// Everything that can take a lot out: the market orders as their moments of arrival, and the limit's print.
#[derive(Clone, Copy, Default)]
pub struct Exits {
    pub fill: i64,
    /// the stop's touch `(print, ms)`
    pub touch: Option<(usize, i64)>,
    pub limit: Through,
    /// the book says the limit is marketable when it arrives
    pub passed: bool,
    /// the colour's bar closed here
    pub colour: Option<i64>,
    pub clock: Option<i64>,
    /// a live lot filled here
    pub cut: Option<i64>,
    /// the last book of the open block, or before the last half hour of a delisting
    pub end: i64,
    /// the last print of a coin whose tape stops
    pub stopped: Option<i64>,
}

impl Exits {
    /// The market order that reaches the exchange first.
    pub fn market(&self) -> (i64, How) {
        [
            self.touch
                .map(|x| (stop_arrives(x.1, self.fill), How::Stop)),
            self.passed.then(|| (self.fill + LIMIT_FROM, How::Passed)),
            self.colour.map(|e| (e + LATENCY, How::Colour)),
            self.clock.map(|t| (t, How::Clock)),
            // the news of the live fill, then our order
            self.cut.map(|t| (t + 2 * LATENCY, How::Cut)),
            Some((self.end, How::End)),
            self.stopped.map(|t| (t, How::Stopped)),
        ]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or((self.end, How::End))
    }

    /// The way out. A market order may only reduce the lot: a limit passed while it flies has closed the lot. In one ms the tape's
    /// order decides between the stop's touch and the limit's print.
    pub fn out(&self) -> (i64, How) {
        let (at, how) = self.market();
        if self.passed {
            return (at, how);
        }
        match self.limit {
            Some((k, t)) if t <= at && !self.touch.is_some_and(|s| s.1 == t && s.0 < k) => {
                (t, How::Limit)
            }
            _ => (at, how),
        }
    }
}
