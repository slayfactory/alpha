//! The marks of one event from two print series (PS-1500 as corrected by PS-1502 and PS-1517), and the rule's cancel. Pure: no file, no clock.
//!
//! Terms: `t_ref` = the Binance reference print of the blow, `ref_price` its price, `extreme` the far price, `t_e` the print that made it, `t_send` = T, the ms at
//! whose end the order is sent. `blow` = |extreme / ref_price - 1|, known at the send; `dir` = +1 for a rise, -1 for a fall. A move is counted from a base price
//! at `t_ref` on the blow's side and is 0 where nothing went that way. Prices of Bybit are already in Binance's units.

/// Ages of Bybit's price at our robot, ms: none, the way from Bybit to Binance (PS-1517), and the row beside.
pub const AGE: i64 = 40;
pub const AGE_BESIDE: i64 = 70;
/// Our own way to the exchange: a cancel stands at Binance this long after the robot knows.
pub const OURS: i64 = 4;
/// The standing difference of the two exchanges is read over the 10 minutes ending at `ref`, one sample a second.
pub const STANDING_MS: i64 = 600_000;
const STANDING_STEP: i64 = 1_000;
/// How far after the send the half of the blow is looked for when `first` is told.
pub const FIRST_AFTER: i64 = 1_000;
/// The `own` row of the owner's 90 %: Bybit's move on the blow's side, 40 ms old, under this.
pub const OWN_UNDER: f64 = 0.025;

/// One exchange's prints in time order (the order inside a ms is the tape's).
#[derive(Clone, Debug, Default)]
pub struct Series {
    pub t: Vec<i64>,
    pub p: Vec<f64>,
}

impl Series {
    #[must_use]
    pub fn new(prints: impl IntoIterator<Item = (i64, f64)>) -> Series {
        let mut s = Series::default();
        for (t, p) in prints {
            s.t.push(t);
            s.p.push(p);
        }
        s
    }

    /// The prints with `from <= t <= to` alone: a price older than the window it was read in is not the last price.
    #[must_use]
    pub fn window(&self, from: i64, to: i64) -> Series {
        Series::new(self.span(from - 1, to))
    }

    /// The last print at or before `at`.
    #[must_use]
    pub fn last_at(&self, at: i64) -> Option<(i64, f64)> {
        let i = self.t.partition_point(|&t| t <= at).checked_sub(1)?;
        Some((*self.t.get(i)?, *self.p.get(i)?))
    }

    /// The prints with `after < t <= to`.
    fn span(&self, after: i64, to: i64) -> impl Iterator<Item = (i64, f64)> + '_ {
        let a = self.t.partition_point(|&t| t <= after);
        let b = self.t.partition_point(|&t| t <= to).max(a);
        self.t
            .get(a..b)
            .unwrap_or(&[])
            .iter()
            .copied()
            .zip(self.p.get(a..b).unwrap_or(&[]).iter().copied())
    }

    /// The largest move from `base` on the side `dir` over `(after, to]`, 0 where nothing went that way.
    #[must_use]
    pub fn move_to(&self, base: f64, dir: f64, after: i64, to: i64) -> f64 {
        self.span(after, to)
            .fold(0.0, |m, (_, p)| m.max(dir * (p / base - 1.0)))
    }

    /// The first print of `(after, to]` that has moved at least `by` from `base`.
    #[must_use]
    pub fn first_move(&self, base: f64, dir: f64, after: i64, to: i64, by: f64) -> Option<i64> {
        // a hair under `by`: a price exactly half of the way must count whatever the rounding of the division
        self.span(after, to)
            .find(|&(_, p)| dir * (p / base - 1.0) >= by * (1.0 - 1e-9))
            .map(|x| x.0)
    }
}

/// What the Binance side of one event is.
#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub t_ref: i64,
    pub ref_price: f64,
    pub extreme: f64,
    pub t_e: i64,
    pub t_send: i64,
    /// the end of the longest order or lot of the event
    pub end: i64,
}

impl Event {
    #[must_use]
    pub fn dir(&self) -> f64 {
        if self.extreme >= self.ref_price {
            1.0
        } else {
            -1.0
        }
    }

    #[must_use]
    pub fn blow(&self) -> f64 {
        (self.extreme / self.ref_price - 1.0).abs()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Marks {
    /// no Bybit price at or before `ref`, or no Bybit print from `ref` to T: every mark below is empty
    pub silent: bool,
    /// T less the time of the last Bybit print at or before T
    pub age_ms: Option<i64>,
    /// Bybit's largest move up to T over the blow
    pub both: Option<f64>,
    /// the same with Bybit 40 / 70 ms old over Binance's own move at that age; `None` = not knowable (Binance had not made half)
    pub both_known: [Option<f64>; 2],
    /// Bybit's move up to T, 40 ms old (the `own` row)
    pub own_move: Option<f64>,
    /// Binance's price at E over Bybit's last price at E (0, 40, 70 ms old), % on the blow's side
    pub gap: [Option<f64>; 3],
    /// the median of the same difference over the 10 minutes ending at `ref`, the same three ages
    pub standing: [Option<f64>; 3],
    /// the median of Binance over Bybit 40 ms old, %, not turned to the blow's side (the target of the 90 % row)
    pub ratio_40: Option<f64>,
    /// Bybit's price the robot holds at the send (40 ms old), Binance's units
    pub known_px: Option<f64>,
    /// the ms at which Binance / Bybit first pass half of the blow
    pub half_bn: Option<i64>,
    pub half_by: Option<i64>,
    /// the rule's moment: the first ms from `ref` at which Bybit has made half of the blow, up to `end`
    pub u: Option<i64>,
}

impl Marks {
    /// `gap` less its standing difference at age `i` of (0, 40, 70).
    #[must_use]
    pub fn gap_less(&self, i: usize) -> Option<f64> {
        Some(self.gap.get(i).copied().flatten()? - self.standing.get(i).copied().flatten()?)
    }
}

pub(super) fn median(mut v: Vec<f64>) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(f64::total_cmp);
    let m = v.len() / 2;
    let hi = *v.get(m)?;
    Some(if v.len() % 2 == 1 {
        hi
    } else {
        f64::midpoint(*v.get(m.checked_sub(1)?)?, hi)
    })
}

/// The differences Binance / Bybit (age `age`) - 1, %, one a second over the 10 minutes ending at `ref`.
pub(super) fn differences(bn: &Series, by: &Series, t_ref: i64, age: i64) -> Vec<f64> {
    (0..=STANDING_MS / STANDING_STEP)
        .filter_map(|k| {
            let s = t_ref - STANDING_MS + k * STANDING_STEP;
            let (_, b) = bn.last_at(s)?;
            let (_, y) = by.last_at(s - age)?;
            Some((b / y - 1.0) * 100.0)
        })
        .collect()
}

#[must_use]
pub fn marks(bn: &Series, by: &Series, e: &Event) -> Marks {
    let mut m = Marks {
        half_bn: bn.first_move(
            e.ref_price,
            e.dir(),
            e.t_ref,
            e.t_send + FIRST_AFTER,
            e.blow() / 2.0,
        ),
        age_ms: by.last_at(e.t_send).map(|x| e.t_send - x.0),
        ..Marks::default()
    };
    let (dir, blow) = (e.dir(), e.blow());
    let Some((_, base)) = by.last_at(e.t_ref) else {
        m.silent = true;
        return m;
    };
    // the rule runs on to the fill whatever Bybit said before the send
    m.u = by.first_move(base, dir, e.t_ref, e.end, blow / 2.0);
    // "from `ref` to T" takes both ends: a print in the ms of `ref` is the base itself
    let spoke = by.last_at(e.t_send).is_some_and(|(t, _)| t >= e.t_ref);
    if !spoke {
        m.silent = true;
        return m;
    }
    m.half_by = by.first_move(base, dir, e.t_ref, e.t_send + FIRST_AFTER, blow / 2.0);
    m.both = Some(by.move_to(base, dir, e.t_ref, e.t_send) / blow);
    for (slot, age) in m.both_known.iter_mut().zip([AGE, AGE_BESIDE]) {
        let ours = bn.move_to(e.ref_price, dir, e.t_ref, e.t_send - age);
        *slot = (ours >= blow / 2.0 * (1.0 - 1e-9))
            .then(|| by.move_to(base, dir, e.t_ref, e.t_send - age) / ours);
    }
    m.own_move = Some(by.move_to(base, dir, e.t_ref, e.t_send - AGE));
    for (i, age) in [0, AGE, AGE_BESIDE].into_iter().enumerate() {
        let gap = by
            .last_at(e.t_e - age)
            .map(|(_, y)| dir * (e.extreme / y - 1.0) * 100.0);
        let d = differences(bn, by, e.t_ref, age);
        if age == AGE {
            m.ratio_40 = median(d.clone());
        }
        if let (Some(g), Some(s)) = (m.gap.get_mut(i), m.standing.get_mut(i)) {
            *g = gap;
            *s = median(d.into_iter().map(|x| dir * x).collect());
        }
    }
    m.known_px = by.last_at(e.t_send - AGE).map(|x| x.1);
    m
}

/// What the rule does with one order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// as the base has it (a fill before the cancel stands included)
    Stays,
    /// the news came before the send: the order is not sent
    NotSent,
    /// the base filled it after the cancel stood: the lot is taken back
    TakenBack,
    /// an order that never filled, taken off at this ms, before its own end
    Cancelled(i64),
}

/// `u` = the rule's moment; `age` = Bybit's age at the robot; `send` = T; `fill` = the fill of the order, `gone` = its end in the base.
#[must_use]
pub fn fate(u: Option<i64>, age: i64, send: i64, fill: Option<i64>, gone: i64) -> Fate {
    let Some(u) = u else {
        return Fate::Stays;
    };
    if send >= u + age {
        return Fate::NotSent;
    }
    let cancel = u + age + OURS;
    match fill {
        Some(t) if t < cancel => Fate::Stays,
        Some(_) => Fate::TakenBack,
        None if cancel < gone => Fate::Cancelled(cancel),
        None => Fate::Stays,
    }
}

#[cfg(test)]
#[path = "marks_tests.rs"]
mod tests;
