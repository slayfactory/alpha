//! A plan and what it changes of the counting of one deposit.

use sitecount::brake::{Replay, LAUNCH};
use sitecount::count::{Body, How, Money, Piece, Rule};
use sitecount::{MAKER, TAKER};

use crate::data::Grid;

pub const START: f64 = 500.0;
/// The borders of the engine's size rule, $ (long, short), for an order at 500 $ 1x.
const BORDER: (f64, f64) = (35_425.0, 50_067.0);

/// Which lots the book's weight holds, and by what border.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Weight {
    /// version 4's as the page counts it: the list's own lots, the border as it is, no mark past 10 %
    Page,
    /// version 4's with the border grown with the order: the list's own lots
    Listed,
    /// one weight for every lot, the border grown with the order and taken so many times
    Every(f64),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lever {
    Always(f64),
    /// `from` until the closed deposit is `times` the start, `to` ever after
    Switch {
        from: f64,
        to: f64,
        times: f64,
    },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Plan {
    pub weight: Weight,
    /// an order at most this share of the $ behind the stick
    pub ceil: Option<f64>,
    /// the share of the profit back in; `None` = every order from 500 $
    pub reinvest: Option<f64>,
    pub lever: Lever,
    /// of the $ traded beyond our price, and of each print an exit waits for, the part an order may have
    pub share: f64,
    /// the launch brake on the next order after losses
    pub brake: bool,
}

/// The page's: version 4 at a fixed 500 $, 1x.
pub const PAGE: Plan = Plan {
    weight: Weight::Page,
    ceil: None,
    reinvest: None,
    lever: Lever::Always(1.0),
    share: 0.10,
    brake: false,
};

impl Plan {
    pub fn how(&self) -> How {
        How {
            period: 0,
            // the rule names each order's
            lev: 1.0,
            money: self
                .reinvest
                .map_or(Money::Fixed, |reinvest| Money::Full { reinvest }),
            start: START,
            half: 1.0 / 3.0,
            market: Some(self.share),
        }
    }

    /// The columns weight, ceiling, growth, leverage, share.
    pub fn names(&self) -> String {
        let weight = match self.weight {
            Weight::Page => "version 4".to_string(),
            Weight::Listed => "version 4, border grown".to_string(),
            Weight::Every(m) => format!("every lot, border x {m}"),
        };
        let ceil = self.ceil.map_or("none".to_string(), |c| {
            format!("{} % of the book", c * 100.0)
        });
        let growth = self.reinvest.map_or("fixed 500 $".to_string(), |r| {
            format!("reinvest {:.0} %", r * 100.0)
        });
        let lever = match self.lever {
            Lever::Always(x) => format!("{x}"),
            Lever::Switch { from, to, times } => format!("{from} -> {to} at x{times}"),
        };
        format!(
            "{weight}\t{ceil}\t{growth}\t{lever}\t{}",
            (self.share * 100.0).round()
        )
    }
}

/// An open piece's change of the closed $ and of the worst $ standing open.
pub struct Event {
    pub t: i64,
    /// a close goes before an open of the same ms
    pub opens: bool,
    pub closed: f64,
    pub open: f64,
    pub long: bool,
}

/// One counting's rule: the plan, what it has closed, what was taken.
pub struct Run<'a> {
    plan: Plan,
    grid: &'a Grid,
    /// keep what the fall with open lots needs
    deep: bool,
    /// of the lot in hand: fill time, order / the order at 500 $ 1x
    t_in: i64,
    k: f64,
    /// the launch brake, and of the lot in hand: its size by it, the working deposit its order was sized from
    brake: Option<Replay>,
    cut: f64,
    work: f64,
    /// pieces not yet counted into `closed` (the leverage switch), and the closed $
    pending: Vec<(i64, f64)>,
    closed: f64,
    switched: bool,
    /// (ms, $, long) of every piece
    pub path: Vec<(i64, f64, bool)>,
    pub events: Vec<Event>,
    /// (long, $) of every lot
    pub lots: Vec<(bool, f64)>,
}

impl<'a> Run<'a> {
    pub fn new(plan: Plan, grid: &'a Grid, deep: bool) -> Self {
        Run {
            plan,
            grid,
            deep,
            t_in: 0,
            k: 1.0,
            brake: plan.brake.then(|| Replay::new(LAUNCH)),
            cut: 1.0,
            work: START,
            pending: Vec::new(),
            closed: 0.0,
            switched: false,
            path: Vec::new(),
            events: Vec::new(),
            lots: Vec::new(),
        }
    }

    fn long(&self, at: usize) -> bool {
        self.grid.lots.get(at).is_some_and(|l| l.sd > 0)
    }
}

impl Rule for Run<'_> {
    fn lev(&mut self, at: usize, t_in: i64, _lev: f64) -> f64 {
        let (from, to, times) = match self.plan.lever {
            Lever::Always(x) => return x,
            Lever::Switch { from, to, times } => (from, to, times),
        };
        // the closed results known at the send
        let send = t_in - self.grid.sticks.get(at).map_or(0, |s| s.ahead);
        let closed = &mut self.closed;
        self.pending.retain(|&(t, pnl)| {
            if t <= send {
                *closed += pnl;
            }
            t > send
        });
        self.switched |= START + self.closed >= times * START;
        if self.switched {
            to
        } else {
            from
        }
    }

    fn deposit(&mut self, d: f64) -> f64 {
        self.work = d;
        d
    }

    fn order(&mut self, at: usize, t_in: i64, want: f64) -> f64 {
        let (Some(l), Some(s)) = (self.grid.lots.get(at), self.grid.sticks.get(at)) else {
            return want;
        };
        let stop = (l.stop_px / l.p_in - 1.0).abs();
        let at_start = (START * 0.01 / (stop + MAKER + TAKER)).min(START);
        let want = match (s.behind, self.plan.ceil) {
            // no book at all: at most the page's order
            (None, _) if self.plan.weight != Weight::Page => want.min(at_start),
            (Some(b), Some(c)) => want.min(c * b),
            _ => want,
        };
        (self.t_in, self.k) = (t_in, want / at_start);
        // the brake acts on the order as it would have gone: the book's weight keeps the border of the full one
        self.cut = self.brake.as_mut().map_or(1.0, |b| b.size(t_in - s.ahead));
        want * self.cut
    }

    fn size(&mut self, at: usize, _b: &Body, got: f64) -> f64 {
        let (Some(l), Some(s)) = (self.grid.lots.get(at), self.grid.sticks.get(at)) else {
            return got;
        };
        let border = if l.sd > 0 { BORDER.0 } else { BORDER.1 };
        let part = |times: f64| {
            s.behind
                .map_or(1.0, |b| (b / (times * border * self.k.max(1e-12))).min(1.0))
        };
        got * match self.plan.weight {
            Weight::Page if s.sizes => s.scale,
            Weight::Listed if s.sizes => part(1.0),
            Weight::Page | Weight::Listed => 1.0,
            Weight::Every(m) => part(m),
        }
    }

    fn others(&mut self, _at: usize, b: &Body) -> f64 {
        b.others * self.k * self.cut
    }

    fn took(&mut self, at: usize, worst: f64, mine: &[Piece]) {
        let long = self.long(at);
        self.path.extend(mine.iter().map(|p| (p.0, p.2, long)));
        if let Lever::Switch { .. } = self.plan.lever {
            self.pending.extend(mine.iter().map(|p| (p.0, p.2)));
        }
        self.lots.push((long, mine.iter().map(|p| p.2).sum()));
        if let Some(b) = &mut self.brake {
            for p in mine {
                b.piece(p.0, p.2, self.work);
            }
        }
        if !self.deep {
            return;
        }
        let size: f64 = mine.iter().map(|p| p.1).sum();
        for p in mine {
            let open = if size > 0.0 { worst * p.1 / size } else { 0.0 };
            self.events.push(Event {
                t: self.t_in,
                opens: true,
                closed: 0.0,
                open,
                long,
            });
            self.events.push(Event {
                t: p.0,
                opens: false,
                closed: p.2,
                open: -open,
                long,
            });
        }
    }
}
