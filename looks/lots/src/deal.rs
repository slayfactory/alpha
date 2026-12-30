//! One grid's deposit dealt in the order of the fills: `looks`' `rows/brake/sim.rs::deal_in` with the launch brake or none.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use sitecount::brake::{Form, Replay};
use sitecount::DEPOSIT;

use crate::table::Piece;

/// The place of the larger order in place of a size of [`Card::at`].
pub const BIG: usize = usize::MAX;
/// The shares of its full size an order may be sent at under the brake.
pub const FACTORS: [f64; 3] = [1.0, 0.5, 0.25];

/// One lot as a replay takes it.
pub struct Card<'t> {
    pub send: i64,
    pub t_in: i64,
    pub sd: i8,
    pub coin: &'t str,
    /// the coin's number in the range
    pub id: u32,
    pub stick: bool,
    /// $ at full size
    pub size: f64,
    /// at each of [`FACTORS`]: the factor after the ceiling and the pieces
    pub at: [(f64, Vec<Piece>); 3],
    /// the larger order: ($, pieces)
    pub big: Option<(f64, Vec<Piece>)>,
}

impl Card<'_> {
    /// The coin and side of a lot of a mixed deposit.
    fn key(&self) -> u32 {
        self.id * 2 + u32::from(self.sd > 0)
    }
}

/// What the deposit may hold and its brakes.
#[derive(Clone, Copy)]
pub struct Room {
    pub cap: f64,
    pub coin_brake: Option<(i64, f64)>,
    /// the larger order goes while the fall is under this share of the deposit
    pub big_under: f64,
    pub brake: Option<Form>,
}

/// The $ and largest fall of a closed path.
#[derive(Clone, Copy, Default)]
pub struct Path {
    pub usd: f64,
    top: f64,
    pub fall: f64,
}

impl Path {
    pub fn add(&mut self, pnl: f64) {
        self.usd += pnl;
        self.top = self.top.max(self.usd);
        self.fall = self.fall.max(self.top - self.usd);
    }
}

#[derive(Default)]
pub struct Dealt {
    /// all, long, short
    pub sides: [Path; 3],
    /// (place of the lot, size) of the lots the deposit took
    pub took: Vec<(usize, usize)>,
}

#[derive(PartialEq)]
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

fn close(upto: i64, open: &mut BinaryHeap<Reverse<At>>, out: &mut Dealt) {
    while open.peek().is_some_and(|x| x.0.t <= upto) {
        let Some(Reverse(a)) = open.pop() else { break };
        let [all, long, short] = &mut out.sides;
        all.add(a.pnl);
        if a.long { long } else { short }.add(a.pnl);
    }
}

/// Deals `cards` = (place, shift ms) in the order given (by fill). `record` keeps the lots taken.
pub fn deal(
    room: &Room,
    all: &[Card<'_>],
    order: impl Iterator<Item = (usize, i64)>,
    record: bool,
) -> Dealt {
    let mut out = Dealt::default();
    let mut open: BinaryHeap<Reverse<At>> = BinaryHeap::new();
    let mut held: Vec<(i64, f64)> = Vec::new();
    // a coin and side: the ends of the open lot of the sticks and of version 4's
    let mut apart: HashMap<u32, (i64, i64)> = HashMap::new();
    // a coin: its closed pieces
    let mut by_coin: HashMap<u32, Vec<(i64, f64)>> = HashMap::new();
    let mut brake = room.brake.map(Replay::new);
    for (i, shift) in order {
        let Some(l) = all.get(i) else {
            continue;
        };
        let send = l.send + shift;
        close(send, &mut open, &mut out);
        let size = brake.as_mut().map_or(0, |b| {
            let share = b.size(send);
            if share < 0.3 {
                2
            } else if share < 0.6 {
                1
            } else {
                0
            }
        });
        let Some((factor, pieces)) = l.at.get(size) else {
            continue;
        };
        let calm = brake
            .as_ref()
            .is_none_or(|b| b.fall(send) < room.big_under - 1e-9);
        let large = l.big.as_ref().filter(|_| size == 0 && calm);
        let t_in = l.t_in + shift;
        held.retain(|h| h.0 > t_in);
        // between the two streams one lot a coin and side at a time; version 4 against itself is as before
        let key = l.key();
        if apart
            .get(&key)
            .is_some_and(|&(stick, own)| stick > t_in || (l.stick && own > t_in))
        {
            continue;
        }
        if let Some((window, usd)) = room.coin_brake {
            let closed: f64 = by_coin.get(&l.id).map_or(0.0, |v| {
                v.iter()
                    .filter(|x| x.0 <= send && x.0 > send - window)
                    .map(|x| x.1)
                    .sum()
            });
            if by_coin.contains_key(&l.id) && closed <= usd + 1e-9 {
                continue;
            }
        }
        // the larger order only if it fits the room; else the lot goes at its own size
        let out_now = held.iter().map(|h| h.1).sum::<f64>();
        let (size, pieces) = match large.filter(|b| out_now + b.0 <= room.cap + 1e-9) {
            Some(b) => (BIG, &b.1),
            None if out_now + l.size * factor <= room.cap + 1e-9 => (size, pieces),
            None => continue,
        };
        if room.coin_brake.is_some() {
            by_coin
                .entry(l.id)
                .or_default()
                .extend(pieces.iter().map(|p| (p.t + shift, p.pnl)));
        }
        let end = pieces.iter().map(|p| p.t).max().map_or(t_in, |t| t + shift);
        let e = apart.entry(key).or_insert((i64::MIN, i64::MIN));
        let mine = if l.stick { &mut e.0 } else { &mut e.1 };
        *mine = (*mine).max(end);
        for p in pieces {
            held.push((p.t + shift, p.freed));
            open.push(Reverse(At {
                t: p.t + shift,
                pnl: p.pnl,
                long: l.sd > 0,
            }));
            if let Some(b) = &mut brake {
                b.piece(p.t + shift, p.pnl, DEPOSIT);
            }
        }
        if record {
            out.took.push((i, size));
        }
    }
    close(i64::MAX, &mut open, &mut out);
    out
}
