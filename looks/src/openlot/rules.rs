//! The cells of the page `kb/task/TK-1125/mark-open-lot.md` over one lot: when the rule's order leaves. The live way out is the stored
//! one; a rule replaces it only where its order leaves first (a tie is live's).

use alpha::wickentry::walk::stop_edge;

use super::signal::{futures_move, last_at, Rows, GAP_MS};
use crate::clock::exit::{first_send, stop_send, Prints, NEWS_MS};

/// We know a row at its stamp + 95 ms.
pub const KNOWN_MS: i64 = 95;
const STOP: u8 = 4;
const RULE: u8 = 30;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cell {
    L1,
    L2,
    L3,
    L4,
    E1,
    E2,
}

pub const CELLS: [Cell; 6] = [Cell::L1, Cell::L2, Cell::L3, Cell::L4, Cell::E1, Cell::E2];

impl Cell {
    pub fn name(self) -> &'static str {
        match self {
            Cell::L1 => "L1",
            Cell::L2 => "L2",
            Cell::L3 => "L3",
            Cell::L4 => "L4",
            Cell::E1 => "E1",
            Cell::E2 => "E2",
        }
    }
}

/// The row's move, or the futures' own over its second.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Signal {
    Mark,
    Futures,
}

pub struct Ctx<'a> {
    pub tape: Prints<'a>,
    pub rows: &'a Rows,
    pub signal: Signal,
    pub sd: f64,
    pub t_in: i64,
    pub p_in: f64,
    /// the stored stop price
    pub stop: f64,
    /// the fill of the position's last lot, from which its stop is sent
    pub armed: i64,
    /// the print of the fill
    pub ie: usize,
}

/// The rule's order: when it leaves and as what, and the row behind it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Send {
    pub at: i64,
    pub how: u8,
    /// the stamp of the row the rule read (0: no row)
    pub row: i64,
}

impl Ctx<'_> {
    /// The move of row `j` turned by the lot's side: plus = our way.
    fn our(&self, j: usize) -> f64 {
        let v = match self.signal {
            Signal::Mark => self.rows.moved(j),
            Signal::Futures => match self.rows.t.get(j) {
                // the same rows as the mark's: none across a gap
                Some(&s) if self.rows.moved(j).is_finite() => futures_move(&self.tape, s),
                _ => f64::NAN,
            },
        };
        self.sd * v
    }

    fn stamp(&self, j: usize) -> i64 {
        self.rows.t.get(j).copied().unwrap_or(i64::MAX)
    }

    /// The first row that becomes known after `after`.
    fn first_known(&self, after: i64) -> usize {
        self.rows.t.partition_point(|&s| s + KNOWN_MS <= after)
    }

    /// The last row known at `at`.
    fn last_known(&self, at: i64) -> Option<usize> {
        self.first_known(at).checked_sub(1)
    }

    /// The rows that become known after the fill and before `until`.
    fn known_in(&self, until: i64) -> impl Iterator<Item = (usize, i64)> + '_ {
        (self.first_known(self.t_in)..self.rows.len())
            .map(move |j| (j, self.stamp(j) + KNOWN_MS))
            .take_while(move |&(_, k)| k < until)
    }

    fn beyond(&self, at: i64, price: f64) -> bool {
        last_at(&self.tape, at).is_some_and(|p| self.sd * p <= stop_edge(self.sd, price))
    }

    fn send_of(&self, known: i64) -> i64 {
        known.max(self.t_in + NEWS_MS)
    }

    /// L1, L2: the first row of `by` % and more against us.
    fn against(&self, by: f64, until: i64) -> Option<Send> {
        self.known_in(until)
            .find(|&(j, _)| self.our(j) <= -by + 1e-9)
            .map(|(j, k)| Send {
                at: self.send_of(k),
                how: RULE,
                row: self.stamp(j),
            })
    }

    /// L3: the forecast of row `j` says `by` % and more against us, sent once row `j - 1` is known and before row `j`'s stamp.
    fn foretold(&self, by: f64, until: i64) -> Option<Send> {
        let from = self.rows.t.partition_point(|&s| s <= self.t_in);
        for j in from.max(1)..self.rows.len() {
            let at = self.send_of(self.stamp(j - 1) + KNOWN_MS);
            if at >= until {
                return None;
            }
            if at >= self.stamp(j) {
                continue;
            }
            let v = match self.signal {
                Signal::Mark => self.sd * self.rows.fore(j),
                Signal::Futures => self.our(j - 1),
            };
            if v <= -by + 1e-9 {
                return Some(Send {
                    at,
                    how: RULE,
                    row: self.stamp(j - 1),
                });
            }
        }
        None
    }

    /// E2: a row of `by` % and more against us while the last print is in plus.
    fn in_plus(&self, by: f64, until: i64) -> Option<Send> {
        self.known_in(until)
            .find(|&(j, k)| {
                self.our(j) <= -by + 1e-9
                    && last_at(&self.tape, self.send_of(k))
                        .is_some_and(|p| self.sd * (p - self.p_in) > 0.0)
            })
            .map(|(j, k)| Send {
                at: self.send_of(k),
                how: RULE,
                row: self.stamp(j),
            })
    }

    /// E1: at the colour's send `turn`, stay while the last known row went `by` % our way; `None` = leave at the colour.
    fn stay(&self, by: f64, turn: i64) -> Option<Send> {
        // a row with no move (a gap) pushes nothing
        let pushes = |j: usize| self.our(j) >= by - 1e-9;
        let j0 = self.last_known(turn)?;
        if !pushes(j0) {
            return None;
        }
        let mut prev = self.stamp(j0);
        let mut j = j0 + 1;
        let (at, row) = loop {
            let s = self.stamp(j);
            if j >= self.rows.len() || s - prev > GAP_MS {
                break (prev + GAP_MS + KNOWN_MS, prev);
            }
            if !pushes(j) {
                break (s + KNOWN_MS, s);
            }
            prev = s;
            j += 1;
        };
        let stop = stop_send(
            &self.tape,
            self.tape.stop_trigger(self.sd, self.stop, self.ie),
            self.armed,
        );
        let (at, stopped) = first_send(stop, at.max(turn));
        Some(Send {
            at,
            how: if stopped { STOP } else { RULE },
            row,
        })
    }

    /// L4: the stop asks the mark, a hard stop at two stop distances, the colour stays. `None` = none of the three is in the tape.
    fn asked_stop(&self, by: f64, turn: Option<i64>) -> Option<Send> {
        let hard_px = self.p_in - 2.0 * (self.p_in - self.stop);
        let armed = self.armed + NEWS_MS;
        let hard = stop_send(
            &self.tape,
            self.tape.stop_trigger(self.sd, hard_px, self.ie),
            self.armed,
        );
        let asks = |m: i64| {
            self.last_known(m)
                .filter(|&j| self.our(j) <= -by + 1e-9)
                .map(|j| (m, self.stamp(j)))
        };
        let end = hard.into_iter().chain(turn).min().unwrap_or(i64::MAX);
        let edge = stop_edge(self.sd, self.stop);
        // a print at the old stop or beyond it, the row known then
        let mut soft: Option<(i64, i64)> = None;
        let mut first_touch = None;
        for k in self.ie..self.tape.t.len() {
            let t = self.tape.t.get(k).copied().unwrap_or(i64::MAX);
            let m = t.max(armed);
            if m > end {
                break;
            }
            if self.tape.p.get(k).is_some_and(|&p| self.sd * p <= edge) {
                first_touch.get_or_insert(m);
                if let Some(x) = asks(m) {
                    soft = Some(x);
                    break;
                }
            }
        }
        // a new row while the last print stands beyond the old stop
        if let Some(from) = first_touch {
            let until = soft.map_or(end, |x| x.0.min(end));
            let mut j = self.first_known(from);
            while j < self.rows.len() {
                let k = self.stamp(j) + KNOWN_MS;
                if k > until {
                    break;
                }
                if self.our(j) <= -by + 1e-9 && self.beyond(k, self.stop) {
                    soft = Some((k, self.stamp(j)));
                    break;
                }
                j += 1;
            }
        }
        let stop = match (soft, hard) {
            (Some((s, row)), h) if h.is_none_or(|h| s < h) => Some((s, row)),
            (_, h) => h.map(|h| (h, 0)),
        };
        match (stop, turn) {
            (Some((s, row)), t) if t.is_none_or(|t| s <= t) => Some(Send {
                at: s,
                how: STOP,
                row,
            }),
            (_, t) => t.map(|at| Send {
                at,
                how: RULE,
                row: 0,
            }),
        }
    }
}

/// The rule's order of one lot, `None` = the live way out stands. `live` = when live's order leaves, `turn` = the colour's send as if
/// there were no stop, `stopped` = live left by the stop.
pub fn decide(
    cell: Cell,
    ctx: &Ctx<'_>,
    live: i64,
    turn: Option<i64>,
    stopped: bool,
) -> Option<Send> {
    let first = |s: Option<Send>| s.filter(|s| s.at < live);
    match cell {
        Cell::L1 => first(ctx.against(1.0, live)),
        Cell::L2 => first(ctx.against(0.3, live)),
        Cell::L3 => first(ctx.foretold(1.0, live)),
        Cell::E2 => first(ctx.in_plus(0.3, live)),
        Cell::E1 if stopped => None,
        Cell::E1 => ctx.stay(0.3, live),
        Cell::L4 => ctx.asked_stop(0.3, turn),
    }
}
