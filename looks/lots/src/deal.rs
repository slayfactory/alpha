//! One grid's deposit dealt with the launch brake or none. An order is taken or refused at its send, by what is open or already
//! on its way (sent earlier and filled later: it holds its $ and its coin and side from its send), and once sent it is never
//! taken back; orders of one ms go version 4 first, then the listed sticks, then the still ones, each by coin. `judge=fill` is
//! `looks`' `rows/brake/sim.rs::deal_in`: in the order of the fills, by what is open at the fill.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap};

use sitecount::brake::{Form, Replay};
use sitecount::DEPOSIT;

use crate::table::{Lot, Piece};

/// The place of the larger order in place of a size of [`Card::at`].
pub const BIG: usize = usize::MAX;
/// The ms a cancel is on its way.
pub const CANCEL_MS: i64 = 4;
/// The shares of its full size an order may be sent at under the brake.
pub const FACTORS: [f64; 3] = [1.0, 0.5, 0.25];

/// One lot as a replay takes it.
pub struct Card<'t> {
    /// the lot itself: one and the same across rows of one ground
    pub lot: &'t Lot,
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
    /// an order that never fills: it holds its $ and coin until `until` and is no lot
    pub unfilled: bool,
    /// the order rests in the book until here: its fill, or the moment it is gone
    pub until: i64,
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
    /// judged at the fill, else at the send ([`Spec::at_fill`](crate::spec::Spec::at_fill))
    pub at_fill: bool,
    pub apart: bool,
    /// a version 4 order cancels a stick that still rests on its coin and side
    pub cancel: bool,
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
    /// (place of the lot, why) of the lots it did not take, kept with `took`
    pub missed: Vec<(usize, Why)>,
    /// the most $ held at once by the moment the row is judged at
    pub most_out: f64,
    /// version 4 signals, sent or not, that met a stick resting on their coin and side
    pub meets: u32,
    /// sticks cancelled for a version 4 order
    pub cancelled: u32,
}

/// Why a filled order was not held.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    /// its coin and side held by another lot, or the coin's own brake
    Coin,
    /// no room
    Full,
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

/// A stick under `cancel` while it rests: taken, and not yet a lot.
struct Resting {
    place: usize,
    shift: i64,
    size: usize,
    usd: f64,
    until: i64,
}

/// What a replay holds as it goes.
#[derive(Default)]
struct State {
    out: Dealt,
    open: BinaryHeap<Reverse<At>>,
    /// (until, $)
    held: Vec<(i64, f64)>,
    /// a coin and side: the ends of the open lot of the sticks and of version 4's
    apart: HashMap<u32, (i64, i64)>,
    /// a coin: its closed pieces
    by_coin: HashMap<u32, Vec<(i64, f64)>>,
    brake: Option<Replay>,
    /// a coin and side: until when its sticks rest
    rests: HashMap<u32, i64>,
    /// under `cancel`, the sticks that may still be cancelled, by coin and side
    pending: BTreeMap<u32, Resting>,
}

impl State {
    /// A taken order: its $ held, its coin and side, and, if it is a lot, its money.
    fn take(&mut self, room: &Room, l: &Card<'_>, at: (usize, i64, usize), record: bool) {
        let (place, shift, size) = at;
        let pieces = if size == BIG {
            l.big.as_ref().map(|b| &b.1)
        } else {
            l.at.get(size).map(|x| &x.1)
        };
        let Some(pieces) = pieces else {
            return;
        };
        let end = pieces
            .iter()
            .map(|p| p.t)
            .max()
            .map_or(l.t_in + shift, |t| t + shift);
        let e = self.apart.entry(l.key()).or_insert((i64::MIN, i64::MIN));
        let mine = if l.stick { &mut e.0 } else { &mut e.1 };
        *mine = (*mine).max(end);
        for p in pieces {
            self.held.push((p.t + shift, p.freed));
        }
        if l.unfilled {
            return;
        }
        if room.coin_brake.is_some() {
            self.by_coin
                .entry(l.id)
                .or_default()
                .extend(pieces.iter().map(|p| (p.t + shift, p.pnl)));
        }
        for p in pieces {
            self.open.push(Reverse(At {
                t: p.t + shift,
                pnl: p.pnl,
                long: l.sd > 0,
            }));
            if let Some(b) = &mut self.brake {
                b.piece(p.t + shift, p.pnl, DEPOSIT);
            }
        }
        if record {
            self.out.took.push((place, size));
        }
    }

    /// The pending sticks that rest no longer by `upto` become lots (or, unfilled, are gone).
    fn settle(&mut self, room: &Room, all: &[Card<'_>], upto: i64, record: bool) {
        let mut due: Vec<(i64, u32)> = self
            .pending
            .iter()
            .filter(|x| x.1.until <= upto)
            .map(|x| (x.1.until, *x.0))
            .collect();
        due.sort_unstable();
        for (_, key) in due {
            let Some(r) = self.pending.remove(&key) else {
                continue;
            };
            if let Some(l) = all.get(r.place) {
                // an unfilled one is gone: nothing of it is held any longer
                if !l.unfilled {
                    self.take(room, l, (r.place, r.shift, r.size), record);
                }
            }
        }
    }
}

/// Deals `cards` = (place, shift ms) in the order given (by the moment judged). `record` keeps the lots taken.
pub fn deal(
    room: &Room,
    all: &[Card<'_>],
    order: impl Iterator<Item = (usize, i64)>,
    record: bool,
) -> Dealt {
    let mut s = State {
        brake: room.brake.map(Replay::new),
        ..State::default()
    };
    for (i, shift) in order {
        let Some(l) = all.get(i) else {
            continue;
        };
        let send = l.send + shift;
        s.settle(room, all, send, record);
        close(send, &mut s.open, &mut s.out);
        let size = s.brake.as_mut().map_or(0, |b| {
            let share = b.size(send);
            if share < 0.3 {
                2
            } else if share < 0.6 {
                1
            } else {
                0
            }
        });
        let Some((factor, _)) = l.at.get(size) else {
            continue;
        };
        let calm = s
            .brake
            .as_ref()
            .is_none_or(|b| b.fall(send) < room.big_under - 1e-9);
        let large = l.big.as_ref().filter(|_| size == 0 && calm);
        let judged = if room.at_fill { l.t_in + shift } else { send };
        s.held.retain(|h| h.0 > judged);
        let key = l.key();
        let until = l.until + shift;
        if !l.stick && s.rests.get(&key).is_some_and(|&t| t > send) {
            s.out.meets += 1;
        }
        // between the two streams one lot a coin and side at a time; version 4 against itself is as before
        let blocked = s.apart.get(&key).is_some_and(|&(stick, own)| {
            (stick > judged && (l.stick || room.apart)) || (l.stick && own > judged)
        });
        // a stick still resting: it stops another stick, and version 4 only if it fills before the cancel is there
        let waiting = s.pending.get(&key);
        let fills_first = waiting.is_some_and(|r| {
            l.stick || all.get(r.place).is_some_and(|c| !c.unfilled) && r.until <= send + CANCEL_MS
        });
        if blocked || fills_first {
            if record {
                s.out.missed.push((i, Why::Coin));
            }
            continue;
        }
        if let Some((window, usd)) = room.coin_brake {
            let closed: f64 = s.by_coin.get(&l.id).map_or(0.0, |v| {
                v.iter()
                    .filter(|x| x.0 <= send && x.0 > send - window)
                    .map(|x| x.1)
                    .sum()
            });
            if s.by_coin.contains_key(&l.id) && closed <= usd + 1e-9 {
                if record {
                    s.out.missed.push((i, Why::Coin));
                }
                continue;
            }
        }
        // the larger order only if it fits the room; else the lot goes at its own size. A resting stick's $ are in the room
        // until its cancel has arrived.
        let out_now = s.held.iter().map(|h| h.1).sum::<f64>()
            + s.pending.values().map(|r| r.usd).sum::<f64>();
        let size = match large.filter(|b| out_now + b.0 <= room.cap + 1e-9) {
            Some(_) => BIG,
            None if out_now + l.size * factor <= room.cap + 1e-9 => size,
            None => {
                if record {
                    s.out.missed.push((i, Why::Full));
                }
                continue;
            }
        };
        let usd = if size == BIG {
            l.big.as_ref().map_or(0.0, |b| b.0)
        } else {
            l.size * factor
        };
        s.out.most_out = s.out.most_out.max(out_now + usd);
        if !l.stick {
            if let Some(r) = s.pending.remove(&key) {
                s.held.push((send + CANCEL_MS, r.usd));
                s.rests.insert(key, send + CANCEL_MS);
                s.out.cancelled += 1;
            }
        } else {
            let rest = s.rests.entry(key).or_insert(i64::MIN);
            *rest = (*rest).max(until);
            if room.cancel {
                s.pending.insert(
                    key,
                    Resting {
                        place: i,
                        shift,
                        size,
                        usd,
                        until,
                    },
                );
                continue;
            }
        }
        s.take(room, l, (i, shift, size), record);
    }
    s.settle(room, all, i64::MAX, record);
    close(i64::MAX, &mut s.open, &mut s.out);
    s.out
}
