//! One grid's deposit dealt in time order with the added parts, under the launch brake. Without them it is `brake::sim::deal`
//! with `Rule::At(LAUNCH)` (the gate of the table holds it to the ruler's $).

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use sitecount::brake::{Replay, LAUNCH};

use super::plan::{Pieces, Plan, Plans};
use crate::exit_ahead::orders::DEPOSIT;

/// One first order as the deposit takes it: at each brake share its size and pieces.
pub(super) struct Item {
    pub send: i64,
    pub t_in: i64,
    pub long: bool,
    /// a long of the still-coin line
    pub still: bool,
    pub coin: u32,
    pub at: [(f64, Pieces); 3],
}

/// Closed $ and the largest fall of its path.
#[derive(Clone, Copy, Default)]
pub(super) struct Path {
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

/// A lot the deposit took.
#[derive(Clone, Copy)]
pub(super) struct Taken {
    pub item: usize,
    pub pnl: f64,
    /// of it the added part's, and the added $ (0 = none)
    pub add_pnl: f64,
    pub add_usd: f64,
    /// its last piece
    pub end: i64,
    pub share: usize,
    /// the pieces in force: 0 = the stored lot's, 1 = the plan's
    turn: u8,
}

/// Paths of all, long, short and still-coin longs; the lots taken; the most out at once.
#[derive(Default)]
pub(super) struct Dealt {
    pub sides: [Path; 4],
    pub taken: Vec<Taken>,
    pub most_out: f64,
}

#[derive(Clone, Copy, PartialEq)]
struct Event {
    t: i64,
    /// 0 = the add, 1 = a closed piece: at one ms the add goes first, so that what it replaces is not closed
    kind: u8,
    pnl: f64,
    freed: f64,
    lot: usize,
    turn: u8,
    of_add: bool,
}

impl Eq for Event {}

impl PartialOrd for Event {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Event {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        (self.t, self.kind)
            .cmp(&(o.t, o.kind))
            .then_with(|| self.pnl.total_cmp(&o.pnl))
    }
}

/// The variant dealt: every lot's plans and the variant's place in them.
pub(super) type With<'a> = Option<(&'a [Plans], &'a [usize], usize)>;

struct Deposit<'a> {
    items: &'a [Item],
    with: With<'a>,
    /// what all open parts together may hold
    cap_all: f64,
    open: BinaryHeap<Reverse<Event>>,
    held: f64,
    held_add: f64,
    brake: Option<Replay>,
    out: Dealt,
    /// the redraw's shift of each taken lot
    shifts: Vec<i64>,
}

impl Deposit<'_> {
    fn plan(&self, lot: usize) -> Option<&Plan> {
        let (plans, of, v) = self.with?;
        let t = self.out.taken.get(lot)?;
        let at = *of.get(t.item)?;
        plans.get(at)?.get(v)?.get(t.share)?.as_ref()
    }

    fn close(&mut self, upto: i64) {
        while self.open.peek().is_some_and(|e| e.0.t <= upto) {
            let Some(Reverse(e)) = self.open.pop() else {
                break;
            };
            if e.kind == 0 {
                self.add(e);
                continue;
            }
            let Some(t) = self.out.taken.get_mut(e.lot) else {
                continue;
            };
            if e.turn != t.turn && !e.of_add {
                continue;
            }
            t.pnl += e.pnl;
            t.end = t.end.max(e.t);
            if e.of_add {
                t.add_pnl += e.pnl;
                self.held_add -= e.freed;
            } else {
                self.held -= e.freed;
            }
            let Some(item) = self.items.get(t.item) else {
                continue;
            };
            let [all, long, short, still] = &mut self.out.sides;
            all.add(e.pnl);
            if item.long { long } else { short }.add(e.pnl);
            if item.still {
                still.add(e.pnl);
            }
            if let Some(b) = &mut self.brake {
                b.piece(e.t, e.pnl, DEPOSIT);
            }
        }
    }

    fn add(&mut self, e: Event) {
        let shift = self.shifts.get(e.lot).copied().unwrap_or(0);
        let Some(plan) = self.plan(e.lot) else {
            return;
        };
        if self.held + self.held_add + plan.usd > self.cap_all + 1e-9 {
            return;
        }
        let usd = plan.usd;
        let first: Vec<Event> = plan
            .first
            .iter()
            .filter(|x| x.0 >= plan.at)
            .map(|&(t, freed, pnl)| Event {
                t: t + shift,
                kind: 1,
                pnl,
                freed,
                lot: e.lot,
                turn: 1,
                of_add: false,
            })
            .collect();
        let added: Vec<Event> = plan
            .add
            .iter()
            .map(|&(t, freed, pnl)| Event {
                t: t + shift,
                kind: 1,
                pnl,
                freed,
                lot: e.lot,
                turn: 1,
                of_add: true,
            })
            .collect();
        self.open
            .extend(first.into_iter().chain(added).map(Reverse));
        if let Some(t) = self.out.taken.get_mut(e.lot) {
            t.turn = 1;
            t.add_usd = usd;
        }
        self.held_add += usd;
        self.out.most_out = self.out.most_out.max(self.held + self.held_add);
    }
}

/// Deals `items` in the order of `order` = (item, shift ms). The first orders hold at most `cap_first` $ together, with the
/// added parts `cap_all`. `of` of `with` = each item's place among the range's lots.
pub(super) fn deal(
    items: &[Item],
    order: impl Iterator<Item = (usize, i64)>,
    with: With<'_>,
    brake: bool,
    cap_first: f64,
    cap_all: f64,
) -> Dealt {
    let mut d = Deposit {
        items,
        with,
        cap_all,
        open: BinaryHeap::new(),
        held: 0.0,
        held_add: 0.0,
        brake: brake.then(|| Replay::new(LAUNCH)),
        out: Dealt::default(),
        shifts: Vec::new(),
    };
    for (i, shift) in order {
        let Some(item) = items.get(i) else {
            continue;
        };
        let send = item.send + shift;
        d.close(send);
        let share = d.brake.as_mut().map_or(0, |b| {
            let s = b.size(send);
            if s < 0.3 {
                2
            } else if s < 0.6 {
                1
            } else {
                0
            }
        });
        let Some((size, pieces)) = item.at.get(share) else {
            continue;
        };
        d.close(item.t_in + shift);
        if d.held + size > cap_first + 1e-9 {
            continue;
        }
        let lot = d.out.taken.len();
        d.out.taken.push(Taken {
            item: i,
            pnl: 0.0,
            add_pnl: 0.0,
            add_usd: 0.0,
            end: 0,
            share,
            turn: 0,
        });
        d.shifts.push(shift);
        d.held += size;
        d.open.extend(pieces.iter().map(|&(t, freed, pnl)| {
            Reverse(Event {
                t: t + shift,
                kind: 1,
                pnl,
                freed,
                lot,
                turn: 0,
                of_add: false,
            })
        }));
        if let Some(at) = d.plan(lot).map(|p| p.at) {
            d.open.push(Reverse(Event {
                t: at + shift,
                kind: 0,
                pnl: 0.0,
                freed: 0.0,
                lot,
                turn: 0,
                of_add: false,
            }));
        }
        d.out.most_out = d.out.most_out.max(d.held + d.held_add);
    }
    d.close(i64::MAX);
    d.out
}
