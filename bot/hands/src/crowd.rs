//! Crowd dummies (TK-1129, `kb/task/TK-1129/dummies.md`): a dummy of [`crate::dummy`] sent not at a stick but into a crowd of
//! the coin's prints, to place the crowd from which an order waits in the exchange's queue. Every print is counted into memory
//! made at the start; the order, its safety and its record are the dummies'.

use alpha_bot::types::{Coin, Ns, Px, Side, Usd, NS_IN_MS};

use crate::dummy::{Moment, Shot};
use crate::link::Maker;
use crate::pulse::Pulse;
use crate::{Hands, Tick};

/// The most the setting may ask for in a UTC day.
pub const CROWD_CEILING: u32 = 200;
/// The two levels, prints of the coin in [`WINDOW_MS`] in the door's unit: prints in a row of the coin with one stamp, one
/// price and one taking side are one.
pub const LOW: u32 = 295;
pub const HIGH: u32 = 661;
/// At most this many a coin a UTC day at each level.
const COIN_DAY: u8 = 6;
/// Stamps of the exchange, ms, the newest print's own included.
const WINDOW_MS: usize = 10;
/// One a coin in this long, a stick's dummy counted; one in all in [`ALL_NS`].
pub(crate) const COIN_NS: Ns = 60_000 * NS_IN_MS;
const ALL_NS: Ns = 1_000 * NS_IN_MS;
/// A coin that has had a low one takes only a high one for this long.
const TURN_NS: Ns = 3_600_000 * NS_IN_MS;
const HOUR_NS: Ns = 3_600_000 * NS_IN_MS;
const DAY_NS: Ns = 24 * HOUR_NS;
const NEVER: Ns = Ns::MIN / 2;
/// Room for coins listed while running.
const LISTED_LATER: usize = 128;

/// A crowd dummy of the day's record: the coin, if it is listed, the window's count, and whether it filled.
pub type Earlier = (Option<Coin>, u32, bool);

#[derive(Clone, Copy)]
struct Stamp {
    t_ms: i64,
    n: u32,
    first: Px,
}

#[derive(Clone, Copy)]
struct Seen {
    stamps: [Stamp; WINDOW_MS],
    /// Prints of the window of the newest print.
    n: u32,
    /// The first price of that window; of the newest print, the price, the stamp and the side that took.
    from: Px,
    last: Px,
    sig_ms: i64,
    taker_buy: bool,
    /// Sent in the UTC day, at the low level and at the high.
    today: [u8; 2],
    /// The last crowd moment of the coin, and the last low one sent, monotonic.
    moment: Ns,
    low: Ns,
}

const NONE: Seen = Seen {
    stamps: [Stamp {
        t_ms: i64::MIN,
        n: 0,
        first: 0,
    }; WINDOW_MS],
    n: 0,
    from: 0,
    last: 0,
    sig_ms: 0,
    taker_buy: false,
    today: [0; 2],
    moment: NEVER,
    low: NEVER,
};

impl Seen {
    /// One print, stamps not older than the coin's newest.
    fn print(&mut self, t_ms: i64, px: Px, taker_buy: bool) -> u32 {
        if (t_ms, px, taker_buy) == (self.sig_ms, self.last, self.taker_buy) {
            return self.n;
        }
        self.taker_buy = taker_buy;
        let at = usize::try_from(t_ms.rem_euclid(WINDOW_MS as i64)).unwrap_or(0);
        if let Some(s) = self.stamps.get_mut(at) {
            if s.t_ms != t_ms {
                *s = Stamp {
                    t_ms,
                    n: 0,
                    first: px,
                };
            }
            s.n = s.n.saturating_add(1);
        }
        let older = t_ms.saturating_sub(WINDOW_MS as i64);
        let (mut n, mut oldest, mut from) = (0u32, i64::MAX, px);
        for s in &self.stamps {
            if s.t_ms > older {
                n = n.saturating_add(s.n);
                if s.t_ms < oldest {
                    (oldest, from) = (s.t_ms, s.first);
                }
            }
        }
        (self.n, self.from, self.last, self.sig_ms) = (n, from, px, t_ms);
        n
    }
}

pub(crate) struct Crowd {
    most: u32,
    coins: Vec<Seen>,
    /// The UTC day of `used`; `None` until the first moment.
    day: Option<i64>,
    /// Sent in the day, at the low level and at the high.
    used: [u32; 2],
    /// One has filled in the day: no more of these until the next.
    filled: bool,
    hour: i64,
    in_hour: u32,
    any: Ns,
}

impl Crowd {
    pub(crate) fn new(most: u32, coins: usize) -> Crowd {
        let mut seen = Vec::with_capacity(coins + LISTED_LATER);
        seen.resize(coins, NONE);
        Crowd {
            most: most.min(CROWD_CEILING),
            coins: seen,
            day: None,
            used: [0; 2],
            filled: false,
            hour: 0,
            in_hour: 0,
            any: NEVER,
        }
    }

    /// The coin's print: how many of its prints are in the window now.
    pub(crate) fn print(&mut self, coin: Coin, t_ms: i64, px: Px, taker_buy: bool) -> u32 {
        let i = usize::from(coin.0);
        if i >= self.coins.len() {
            self.coins.resize(i + 1, NONE);
        }
        self.coins
            .get_mut(i)
            .map_or(0, |s| s.print(t_ms, px, taker_buy))
    }

    /// One an earlier start of this day has sent: its coin, if it is still listed, its count, and whether it filled.
    fn seed(&mut self, (coin, n, filled): Earlier) {
        let level = usize::from(n >= HIGH);
        if let Some(used) = self.used.get_mut(level) {
            *used += 1;
        }
        self.filled |= filled;
        let seen = coin.and_then(|c| self.coins.get_mut(usize::from(c.0)));
        if let Some(today) = seen.and_then(|s| s.today.get_mut(level)) {
            *today = today.saturating_add(1);
        }
    }

    /// A crowd dummy has filled: none more until the next UTC day.
    pub(crate) fn has_filled(&mut self) {
        self.filled = true;
    }

    /// The prints of the coin's newest window.
    pub(crate) fn count(&self, coin: Coin) -> u32 {
        self.coins.get(usize::from(coin.0)).map_or(0, |s| s.n)
    }

    /// May the coin's window of now have a dummy: a level reached, its half of the day not used, and every pace.
    fn due(&mut self, coin: Coin, now: Tick) -> bool {
        if self
            .coins
            .get(usize::from(coin.0))
            .is_none_or(|s| s.n < LOW)
        {
            return false;
        }
        let today = now.at.div_euclid(DAY_NS);
        if self.day.replace(today).is_some_and(|day| day != today) {
            (self.used, self.filled) = ([0; 2], false);
            // once a day, over the coins listed
            for s in &mut self.coins {
                s.today = [0; 2];
            }
        }
        let hour = now.at.div_euclid(HOUR_NS);
        if self.hour != hour {
            (self.hour, self.in_hour) = (hour, 0);
        }
        let Some(s) = self.coins.get(usize::from(coin.0)) else {
            return false;
        };
        let [low, high] = self.used;
        let coin_left = s
            .today
            .get(usize::from(s.n >= HIGH))
            .is_some_and(|&n| n < COIN_DAY);
        let left = if s.n >= HIGH {
            high < self.most / 2
        } else {
            low < self.most.div_ceil(2) && now.mono.saturating_sub(s.low) >= TURN_NS
        };
        !self.filled
            && coin_left
            && left
            && self.in_hour < (self.most / 12).max(1)
            && now.mono.saturating_sub(self.any) >= ALL_NS
            && now.mono.saturating_sub(s.moment) >= COIN_NS
    }

    /// A moment was taken up, sent or not: it is written once.
    fn taken(&mut self, coin: Coin, now: Tick) {
        self.any = now.mono;
        if let Some(s) = self.coins.get_mut(usize::from(coin.0)) {
            s.moment = now.mono;
        }
    }

    pub(crate) fn sent(&mut self, coin: Coin, now: Tick) {
        self.in_hour += 1;
        let Some(s) = self.coins.get_mut(usize::from(coin.0)) else {
            return;
        };
        let level = usize::from(s.n >= HIGH);
        s.low = if level == 0 { now.mono } else { NEVER };
        if let Some(today) = s.today.get_mut(level) {
            *today = today.saturating_add(1);
        }
        if let Some(used) = self.used.get_mut(level) {
            *used += 1;
        }
    }
}

impl<M: Maker, P: Pulse> Hands<M, P> {
    /// The setting `crowd_dummies`: at most `most` a UTC day, half at each level; `earlier` = what an earlier start of this
    /// day has sent. `most` 0 = none. Called after [`Hands::dummies`], whose road these take.
    pub fn crowd_dummies(&mut self, most: u32, earlier: &[Earlier]) {
        if most == 0 {
            return;
        }
        if self.desk.dummy.is_none() {
            self.dummies_made(0, 0);
        }
        let coins = self.desk.coins.len();
        if let Some(d) = self.desk.dummy.as_deref_mut() {
            let mut crowd = Crowd::new(most, coins);
            for &one in earlier {
                crowd.seed(one);
            }
            d.crowd = Some(crowd);
        }
    }

    /// Every print of the feed, before anything asks for a dummy.
    pub fn crowd_print(&mut self, coin: Coin, t_ms: i64, px: Px, taker_buy: bool) {
        if let Some(c) = self
            .desk
            .dummy
            .as_deref_mut()
            .and_then(|d| d.crowd.as_mut())
        {
            c.print(coin, t_ms, px, taker_buy);
        }
    }

    /// Is the coin's window of now one for a dummy? Asked once the core's acts and the sticks' dummies have left.
    pub fn crowd_due(&mut self, coin: Coin, now: Tick) -> bool {
        let Some(d) = self.desk.dummy.as_deref_mut() else {
            return false;
        };
        let quiet = !d.off && d.coin_free(coin, now.mono);
        d.crowd.as_mut().is_some_and(|c| quiet && c.due(coin, now))
    }

    /// The dummy of a crowd: against the window's move, as a stick's. `view` as in [`Hands::dummy`]; a coin out of the pool
    /// is no moment.
    pub fn crowd_dummy(&mut self, coin: Coin, view: Result<(Px, Usd), &'static str>, now: Tick) {
        if view == Err("pool") {
            return;
        }
        let Some(c) = self
            .desk
            .dummy
            .as_deref_mut()
            .and_then(|d| d.crowd.as_mut())
        else {
            return;
        };
        let Some(s) = c.coins.get(usize::from(coin.0)) else {
            return;
        };
        // a fall is sold above, a rise bought below
        let side = if s.last < s.from {
            Side::Short
        } else {
            Side::Long
        };
        let shot = Shot::new(coin, side, Moment::Crowd, s.sig_ms, Some(s.n));
        c.taken(coin, now);
        self.take(shot, view, now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hint::black_box;

    #[test]
    fn the_window_is_ten_stamps_and_its_first_price() {
        let mut c = Crowd::new(10, 1);
        let room = c.coins.as_ptr();
        for i in 0..400 {
            c.print(Coin(0), 1_000, 100, i % 2 == 0);
        }
        // ten stamps on: the first print's millisecond has left the window
        assert_eq!(c.print(Coin(0), 1_009, 99, true), 401);
        assert_eq!(c.coins[0].from, 100);
        assert_eq!(c.print(Coin(0), 1_010, 98, true), 2);
        assert_eq!((c.coins[0].from, c.coins[0].last), (99, 98));
        assert_eq!(c.count(Coin(0)), 2);
        assert_eq!(c.coins.as_ptr(), room);
    }

    /// The door's unit: a run of one stamp, price and side is one print, whatever another coin prints between.
    #[test]
    fn prints_in_a_row_of_one_stamp_price_and_side_are_one() {
        let mut c = Crowd::new(10, 2);
        for _ in 0..50 {
            assert_eq!(c.print(Coin(0), 1_000, 100, true), 1);
            c.print(Coin(1), 1_000, 7, false);
        }
        assert_eq!(c.print(Coin(0), 1_000, 101, true), 2, "another price");
        assert_eq!(c.print(Coin(0), 1_000, 101, false), 3, "another side");
        assert_eq!(c.print(Coin(0), 1_001, 101, false), 4, "another stamp");
        assert_eq!(c.print(Coin(0), 1_001, 100, false), 5);
        // not in a row with the first one of its price
        assert_eq!(c.print(Coin(0), 1_001, 101, false), 6);
        assert_eq!(c.count(Coin(1)), 1);
    }

    #[test]
    fn a_fill_and_a_coins_six_last_until_the_next_utc_day() {
        let mut c = Crowd::new(200, 2);
        let at = |ns: Ns| Tick { at: ns, mono: ns };
        let mut now = DAY_NS;
        for (coin, t) in [(0, 1), (1, 2)] {
            for i in 0..HIGH {
                c.print(Coin(coin), t, 100, i % 2 == 0);
            }
        }
        for _ in 0..COIN_DAY {
            assert!(c.due(Coin(0), at(now)));
            c.taken(Coin(0), at(now));
            c.sent(Coin(0), at(now));
            now += COIN_NS;
        }
        assert!(!c.due(Coin(0), at(now)), "the coin's six");
        assert!(c.due(Coin(1), at(now)), "another coin");
        c.has_filled();
        assert!(!c.due(Coin(1), at(now)), "a fill");
        now += DAY_NS;
        assert!(c.due(Coin(0), at(now)) && c.due(Coin(1), at(now)));
    }

    /// The count's price on the hot path, ns a print: `cargo test --release -p alpha-bot-hands crowd -- --ignored --nocapture`.
    #[test]
    #[ignore = "a measurement, not a check"]
    fn the_cost_of_a_print() {
        const COINS: u16 = 500;
        const PRINTS: i64 = 100_000_000;
        let mut c = Crowd::new(200, usize::from(COINS));
        let run = |count: &mut dyn FnMut(Coin, i64, i64)| {
            let began = std::time::Instant::now();
            for i in 0..PRINTS {
                // a coin in a pseudo-random order, eight prints a millisecond
                let coin = Coin(((i.wrapping_mul(2_654_435_761) >> 16) % i64::from(COINS)) as u16);
                count(black_box(coin), black_box(i / 8), black_box(i));
            }
            began.elapsed().as_nanos() as f64 / PRINTS as f64
        };
        let bare = run(&mut |coin, t, i| {
            black_box((coin, t, i));
        });
        // every print a new one of its coin
        let counted = run(&mut |coin, t, i| {
            black_box(c.print(coin, t, i, true));
        });
        // every print the one before again
        let joined = run(&mut |coin, _, _| {
            black_box(c.print(coin, PRINTS, 1, true));
        });
        println!(
            "crowd count: {:.1} ns a print counted, {:.1} ns joined (loop {bare:.1})",
            counted - bare,
            joined - bare
        );
    }
}
