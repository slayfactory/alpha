//! H-635: one grid's deposit dealt in time order under a brake, the same 500 $ rule as `granted`.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use sitecount::brake::{Form, Replay};

use crate::exit_ahead::orders::DEPOSIT;

/// Sizes a lot may be sent at: full, half, then the flat shares of the brake rows.
pub const FULL: usize = 0;
pub const HALF: usize = 1;
/// the launch form's third size; other rows put their flat share here
pub const QUARTER: usize = 2;

/// Closed pieces: (ms, $ freed, $ result).
pub type Pieces = Vec<(i64, f64, f64)>;

/// One lot as the replay takes it: at each size its closed pieces (ms, $ freed, $ result).
#[derive(Clone)]
pub struct Lot1 {
    pub send: i64,
    pub t_in: i64,
    pub long: bool,
    /// H-633: the coin and side of a lot of a mixed deposit; 0 = nothing is held apart
    pub key: u32,
    /// H-639: the coin, for its own brake; 0 = none
    pub coin: u32,
    /// H-633: a lot of the 3 - 5 % sticks
    pub stick: bool,
    /// $ at full size
    pub size: f64,
    /// the size's factor and the pieces
    pub at: Vec<(f64, Pieces)>,
    /// H-639 item 7: the larger order of this lot, ($, pieces); sent in place of the full one by [`Room::big_under`]
    pub big: Option<(f64, Pieces)>,
}

/// H-639: what the deposit may hold and the coin's own brake.
#[derive(Clone, Copy)]
pub struct Room {
    /// the most out at a time, $
    pub cap: f64,
    /// (window ms, $): no send on a coin whose closed $ over the window are that low or lower
    pub coin_brake: Option<(i64, f64)>,
    /// H-639 item 7: with the brake at full size and the fall under this share of the deposit, a lot's larger order goes if it
    /// fits; infinite = whenever the brake is at full size
    pub big_under: Option<f64>,
}

/// The size a lot was taken at, when it was its larger order.
pub const BIG: usize = usize::MAX;

impl Room {
    pub const PAGE: Room = Room {
        cap: DEPOSIT,
        coin_brake: None,
        big_under: None,
    };
}

/// What the deposit does with its next order.
#[derive(Clone, Copy)]
pub enum Rule<'a> {
    /// every order at one size
    Flat(usize),
    /// half from a fall of `on` $ until it is under `off`
    Half { on: f64, off: f64 },
    /// no orders from a fall of `on` $ until the paper deposit has won back half of it
    Stop { on: f64 },
    /// each lot's size chosen ahead: `None` = not sent
    Chosen(&'a [Option<usize>]),
    /// the launch brake (`sitecount::brake`): the size by what had closed at the lot's own send
    At(Form),
}

/// A side's $ and largest fall of the closed path: all, long, short.
#[derive(Clone, Copy, Default)]
pub struct Path {
    pub usd: f64,
    top: f64,
    pub fall: f64,
}

impl Path {
    fn add(&mut self, pnl: f64) {
        self.usd += pnl;
        self.top = self.top.max(self.usd);
        self.fall = self.fall.max(self.top - self.usd);
    }
}

#[derive(Clone, Copy, PartialEq)]
struct At {
    t: i64,
    pnl: f64,
    long: bool,
}

impl Eq for At {}

impl PartialOrd for At {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for At {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.t.cmp(&o.t).then_with(|| self.pnl.total_cmp(&o.pnl))
    }
}

#[derive(Default)]
struct State {
    closed: f64,
    peak: f64,
    on: bool,
    paper: f64,
    paper_top: f64,
    paper_low: f64,
}

impl State {
    fn real(&mut self, rule: &Rule<'_>, pnl: f64) {
        self.closed += pnl;
        self.peak = self.peak.max(self.closed);
        let fall = self.peak - self.closed;
        match *rule {
            Rule::Half { on, off } => {
                if !self.on && fall >= on - 1e-9 {
                    self.on = true;
                } else if self.on && fall < off {
                    self.on = false;
                }
            }
            Rule::Stop { on } => {
                if !self.on && fall >= on - 1e-9 {
                    self.on = true;
                    self.paper_top = self.paper + fall;
                    self.paper_low = self.paper;
                }
            }
            Rule::Flat(_) | Rule::Chosen(_) | Rule::At(_) => {}
        }
    }

    fn paper(&mut self, pnl: f64) {
        self.paper += pnl;
        if !self.on {
            return;
        }
        self.paper_low = self.paper_low.min(self.paper);
        if self.paper >= (self.paper_top + self.paper_low) / 2.0 {
            self.on = false;
            // the fall is counted afresh
            self.peak = self.closed;
        }
    }
}

/// What a replay gives beyond its paths.
#[derive(Default)]
pub struct Dealt {
    pub sides: [Path; 3],
    /// (place in `lots`, size) of the lots the deposit took
    pub took: Vec<(usize, usize)>,
    /// lots not sent, lots sent at half
    pub skipped: usize,
    pub halved: usize,
    pub quartered: usize,
    /// H-639: lots not sent by the coin's own brake
    pub coin_braked: usize,
    /// the closed pieces in time order, where asked
    pub closed: Vec<(i64, f64)>,
}

/// H-639: the closed pieces a coin's lots left in the deposit.
struct CoinBrake {
    rule: Option<(i64, f64)>,
    of: HashMap<u32, Vec<(i64, f64)>>,
}

impl CoinBrake {
    fn new(rule: Option<(i64, f64)>) -> Self {
        Self {
            rule,
            of: HashMap::new(),
        }
    }

    /// Whether what closed on the coin in the window up to `send` is at the brake's $ or under it.
    fn stops(&mut self, coin: u32, send: i64) -> bool {
        let Some((window, usd)) = self.rule else {
            return false;
        };
        let Some(v) = self.of.get(&coin) else {
            return false;
        };
        let closed: f64 = v
            .iter()
            .filter(|x| x.0 <= send && x.0 > send - window)
            .map(|x| x.1)
            .sum();
        closed <= usd + 1e-9
    }

    fn takes(&mut self, coin: u32, shift: i64, pieces: &[(i64, f64, f64)]) {
        if self.rule.is_some() {
            let v = self.of.entry(coin).or_default();
            v.extend(pieces.iter().map(|&(t, _, pnl)| (t + shift, pnl)));
        }
    }
}

/// Deals `lots` = (place, shift ms) in the order given (by fill). `paper` = the full deposit's closed pieces in time order (read
/// by `Rule::Stop` alone). `record` keeps the closed pieces and the taken lots.
pub fn deal(
    all: &[Lot1],
    order: impl Iterator<Item = (usize, i64)>,
    rule: &Rule<'_>,
    paper: &[(i64, f64)],
    record: bool,
) -> Dealt {
    deal_in(&Room::PAGE, all, order, rule, paper, record)
}

/// [`deal`] in another room than the page's.
pub fn deal_in(
    room: &Room,
    all: &[Lot1],
    order: impl Iterator<Item = (usize, i64)>,
    rule: &Rule<'_>,
    paper: &[(i64, f64)],
    record: bool,
) -> Dealt {
    let mut out = Dealt::default();
    let mut state = State::default();
    let mut open: BinaryHeap<Reverse<At>> = BinaryHeap::new();
    let mut held: Vec<(i64, f64)> = Vec::new();
    // H-633, a coin and side: the ends of the open lot of the sticks and of version 4's
    let mut apart: HashMap<u32, (i64, i64)> = HashMap::new();
    let mut by_coin = CoinBrake::new(room.coin_brake);
    let mut brake = match *rule {
        Rule::At(form) => Some(Replay::new(form)),
        _ => None,
    };
    let mut seen = 0;
    let mut close =
        |upto: i64, state: &mut State, open: &mut BinaryHeap<Reverse<At>>, out: &mut Dealt| loop {
            let real = open.peek().map(|x| x.0.t).filter(|&t| t <= upto);
            let ghost = paper.get(seen).copied().filter(|x| x.0 <= upto);
            match (real, ghost) {
                (Some(t), Some((g, pnl))) if g <= t => {
                    state.paper(pnl);
                    seen += 1;
                }
                (None, Some((_, pnl))) => {
                    state.paper(pnl);
                    seen += 1;
                }
                (Some(_), _) => {
                    let Some(Reverse(a)) = open.pop() else { break };
                    state.real(rule, a.pnl);
                    let [all, long, short] = &mut out.sides;
                    all.add(a.pnl);
                    if a.long { long } else { short }.add(a.pnl);
                    if record {
                        out.closed.push((a.t, a.pnl));
                    }
                }
                (None, None) => break,
            }
        };
    for (i, shift) in order {
        let Some(l) = all.get(i) else {
            continue;
        };
        close(l.send + shift, &mut state, &mut open, &mut out);
        let size = match *rule {
            Rule::Flat(v) => Some(v),
            Rule::Half { .. } => Some(if state.on { HALF } else { FULL }),
            Rule::Stop { .. } => (!state.on).then_some(FULL),
            Rule::Chosen(c) => c.get(i).copied().flatten(),
            Rule::At(_) => brake.as_mut().map(|b| {
                let share = b.size(l.send + shift);
                if share < 0.3 {
                    QUARTER
                } else if share < 0.6 {
                    HALF
                } else {
                    FULL
                }
            }),
        };
        let Some(size) = size else {
            out.skipped += 1;
            continue;
        };
        out.halved += usize::from(size == HALF);
        out.quartered += usize::from(brake.is_some() && size == QUARTER);
        let Some((factor, pieces)) = l.at.get(size) else {
            continue;
        };
        let large = room
            .big_under
            .filter(|_| size == FULL)
            .filter(|&u| {
                brake
                    .as_ref()
                    .is_some_and(|b| b.fall(l.send + shift) < u - 1e-9)
            })
            .and(l.big.as_ref());
        let t_in = l.t_in + shift;
        held.retain(|h| h.0 > t_in);
        // between the two streams one lot a coin and side at a time; version 4 against itself is as before
        let ends = apart.get(&l.key).copied();
        if ends.is_some_and(|(stick, own)| stick > t_in || (l.stick && own > t_in)) {
            continue;
        }
        if by_coin.stops(l.coin, l.send + shift) {
            out.coin_braked += 1;
            continue;
        }
        // the larger order only if it fits the room; else the lot goes at its own size
        let out_now = held.iter().map(|h| h.1).sum::<f64>();
        let large = large.filter(|b| out_now + b.0 <= room.cap + 1e-9);
        let (size, pieces) = match large {
            Some(b) => (BIG, &b.1),
            None if out_now + l.size * factor <= room.cap + 1e-9 => (size, pieces),
            None => continue,
        };
        by_coin.takes(l.coin, shift, pieces);
        if l.key != 0 {
            let end = pieces.iter().map(|x| x.0).max().map_or(t_in, |t| t + shift);
            let e = apart.entry(l.key).or_insert((i64::MIN, i64::MIN));
            let mine = if l.stick { &mut e.0 } else { &mut e.1 };
            *mine = (*mine).max(end);
        }
        for &(t, freed, pnl) in pieces {
            held.push((t + shift, freed));
            open.push(Reverse(At {
                t: t + shift,
                pnl,
                long: l.long,
            }));
            if let Some(b) = &mut brake {
                b.piece(t + shift, pnl, DEPOSIT);
            }
        }
        if record {
            out.took.push((i, size));
        }
    }
    close(i64::MAX, &mut state, &mut open, &mut out);
    out
}
