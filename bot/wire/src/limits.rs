//! Our own count of orders against the exchange's 300 in 10 s and 1 200 in 1 min (per account). Counted here: `order.place`. Whether the
//! exchange counts a cancel or a question too is not written (`wire.md`, open point 7); its own counts, which hold whatever it counts,
//! come in every reply ([`Limits::told`]). An exit is held only at the ceiling of every message ([`ALL_TEN_S`]); an entry is held before the counts are full, so that an exit always has
//! room, and after -1003 or -1015 for as long as the reply said ([`Limits::hold`]). An entry held is not sent: the caller answers the core
//! `Said::Rejected { code: -1015 }` for it.

use alpha_bot::types::{Act, Kind, Order};

const TEN_S: i64 = 10_000;
const MINUTE: i64 = 60_000;
/// Sends remembered: more than a minute may hold.
const KEPT: usize = 2048;

/// The budget over every order message of both connections and REST (an order, a cancel, a question), whatever the exchange
/// counts of them. Closes have it whole; cancels and questions stop far below, so that closes always have their room. A cancel
/// and a question weigh 1 of the address's 2 400 a minute.
pub const ALL_TEN_S: u32 = 290;
pub const ALL_MINUTE: u32 = 1_150;
pub const SPARE_TEN_S: u32 = 140;
pub const SPARE_MINUTE: u32 = 600;

/// Entries stop here; the rest of each window is the exits'.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Room {
    pub ten_s: u32,
    pub minute: u32,
}

impl Default for Room {
    /// Four fifths of the exchange's 300 and 1 200.
    fn default() -> Self {
        Room {
            ten_s: 240,
            minute: 960,
        }
    }
}

#[derive(Debug)]
pub struct Limits {
    room: Room,
    /// Times of our sends, a ring.
    sent: Vec<i64>,
    next: usize,
    /// Times of every order message of ours, a ring.
    all: Vec<i64>,
    all_next: usize,
    /// The exchange's last word: (count, when) of each window.
    told_ten: (u32, i64),
    told_minute: (u32, i64),
    held_until: i64,
}

impl Limits {
    pub fn new(room: Room) -> Limits {
        Limits {
            room,
            sent: vec![i64::MIN; KEPT],
            next: 0,
            all: vec![i64::MIN; KEPT],
            all_next: 0,
            told_ten: (0, i64::MIN),
            told_minute: (0, i64::MIN),
            held_until: i64::MIN,
        }
    }

    /// Our orders in the `window` ms up to `now`.
    fn count(&self, now_ms: i64, window: i64, cap: u32) -> u32 {
        count(&self.sent, self.next, now_ms, window, cap)
    }

    fn all_under(&self, now_ms: i64, ten_s: u32, minute: u32) -> bool {
        count(&self.all, self.all_next, now_ms, TEN_S, ten_s) < ten_s
            && count(&self.all, self.all_next, now_ms, MINUTE, minute) < minute
    }

    /// An order message that is never held: a stop's cancel.
    pub fn message(&mut self, now_ms: i64) {
        self.all_one(now_ms);
    }

    fn all_one(&mut self, now_ms: i64) {
        if let Some(to) = self.all.get_mut(self.all_next) {
            *to = now_ms;
        }
        self.all_next = (self.all_next + 1) % KEPT;
    }

    /// May a cancel or a question go now? Counted if so.
    pub fn spare(&mut self, now_ms: i64) -> bool {
        let fits = self.all_under(now_ms, SPARE_TEN_S, SPARE_MINUTE);
        if fits {
            self.all_one(now_ms);
        }
        fits
    }

    /// May this order go out now? Counted if so. Cancels and questions pass: they are taken where they are written
    /// ([`Limits::spare`]).
    pub fn take(&mut self, act: &Act, now_ms: i64) -> bool {
        let Act::Send(Order { kind, .. }) = act else {
            return true;
        };
        if *kind == Kind::Entry
            && !(self.entry_fits(now_ms)
                && self.all_under(now_ms, self.room.ten_s, self.room.minute))
        {
            return false;
        }
        if !self.all_under(now_ms, ALL_TEN_S, ALL_MINUTE) {
            return false;
        }
        self.all_one(now_ms);
        if let Some(to) = self.sent.get_mut(self.next) {
            *to = now_ms;
        }
        self.next = (self.next + 1) % KEPT;
        true
    }

    /// An order that is not an act of the core: a stop that rests on the exchange.
    pub fn count_one(&mut self, now_ms: i64) {
        self.all_one(now_ms);
        if let Some(to) = self.sent.get_mut(self.next) {
            *to = now_ms;
        }
        self.next = (self.next + 1) % KEPT;
    }

    fn entry_fits(&self, now_ms: i64) -> bool {
        let told = |(n, at): (u32, i64), window: i64| {
            if now_ms.saturating_sub(at) < window {
                n
            } else {
                0
            }
        };
        now_ms >= self.held_until
            && self.count(now_ms, TEN_S, self.room.ten_s) < self.room.ten_s
            && self.count(now_ms, MINUTE, self.room.minute) < self.room.minute
            && told(self.told_ten, TEN_S) < self.room.ten_s
            && told(self.told_minute, MINUTE) < self.room.minute
    }

    /// Are fewer than `ten_s` orders in the last 10 s and fewer than `minute` in the last minute, ours and as the exchange
    /// counts them, and no hold on? What the dummies ask (`bot/hands`).
    pub fn under(&self, now_ms: i64, ten_s: u32, minute: u32) -> bool {
        let told = |(n, at): (u32, i64), window: i64, most: u32| {
            n < most || now_ms.saturating_sub(at) >= window
        };
        now_ms >= self.held_until
            && self.count(now_ms, TEN_S, ten_s) < ten_s
            && self.count(now_ms, MINUTE, minute) < minute
            && told(self.told_ten, TEN_S, ten_s)
            && told(self.told_minute, MINUTE, minute)
    }

    /// No entry before `until_ms` (`Heard::Hold`).
    pub fn hold(&mut self, until_ms: i64) {
        self.held_until = self.held_until.max(until_ms);
    }

    /// How much of a hold is left, ms.
    pub fn held_ms(&self, now_ms: i64) -> i64 {
        self.held_until.saturating_sub(now_ms).max(0)
    }

    /// The counts of a reply's `rateLimits` (they hold the orders of every program on the account).
    pub fn told(&mut self, ten_s: Option<u32>, minute: Option<u32>, now_ms: i64) {
        if let Some(n) = ten_s {
            self.told_ten = (n, now_ms);
        }
        if let Some(n) = minute {
            self.told_minute = (n, now_ms);
        }
    }
}

/// The times of a ring in the `window` ms up to `now`, newest first, counted as far as `cap`.
fn count(ring: &[i64], next: usize, now_ms: i64, window: i64, cap: u32) -> u32 {
    let from = now_ms.saturating_sub(window);
    let (old, new) = ring.split_at(next.min(ring.len()));
    let mut n = 0;
    for &t in old.iter().rev().chain(new.iter().rev()) {
        if t <= from || n >= cap {
            break;
        }
        n += 1;
    }
    n
}

#[cfg(test)]
mod tests {
    use alpha_bot::types::{Coin, OrderId, Side};

    use super::*;

    fn order(kind: Kind) -> Act {
        Act::Send(Order {
            id: OrderId(1),
            coin: Coin(0),
            side: Side::Long,
            kind,
            px: 1,
            qty: 1,
            sig_ms: 0,
            at_ms: 0,
        })
    }

    #[test]
    fn entries_stop_at_their_room_and_exits_at_the_ceiling() {
        let mut l = Limits::new(Room::default());
        for _ in 0..240 {
            assert!(l.take(&order(Kind::Entry), 1_000));
        }
        assert!(!l.take(&order(Kind::Entry), 1_000));
        for _ in 0..50 {
            assert!(l.take(&order(Kind::Market), 1_000));
        }
        // 290 messages: nothing more for 10 s, and no cancel long before that
        assert!(!l.take(&order(Kind::Market), 1_000) && !l.spare(1_000));
        // the sends leave the window 10 s later
        assert!(!l.take(&order(Kind::Entry), 10_999));
        assert!(l.take(&order(Kind::Entry), 11_000));
    }

    #[test]
    fn the_minute_holds_entries_too() {
        let mut l = Limits::new(Room::default());
        for k in 0..960 {
            assert!(l.take(&order(Kind::Entry), k * 50), "{k}");
        }
        assert!(!l.take(&order(Kind::Entry), 48_000));
        assert!(l.take(&order(Kind::Take), 48_000));
        assert!(l.take(&order(Kind::Entry), 61_000));
    }

    #[test]
    fn the_exchanges_count_holds_an_entry_for_its_window() {
        let mut l = Limits::new(Room::default());
        l.told(Some(240), None, 5_000);
        assert!(!l.take(&order(Kind::Entry), 14_999));
        assert!(l.take(&order(Kind::StopLimit), 14_999));
        assert!(l.take(&order(Kind::Entry), 15_000));
    }

    #[test]
    fn a_cancel_is_not_counted() {
        let mut l = Limits::new(Room {
            ten_s: 1,
            minute: 1,
        });
        let cancel = Act::Cancel {
            id: OrderId(1),
            coin: Coin(0),
            sig_ms: 0,
        };
        for _ in 0..5 {
            assert!(l.take(&cancel, 0));
        }
        assert!(l.take(&order(Kind::Entry), 0));
    }
}
