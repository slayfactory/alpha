//! The dry run's paper chain: spec 17's trade through [`Dry`], driven as the first thread drives it (the print's stamp, a
//! `Clock` while `deadline()` is not after now, then the print).

#![cfg(target_os = "linux")]

use alpha_bot::coin::Rules;
use alpha_bot::types::{Coin, Event, Note, Out, Print, Px, Timed, E8, NS_IN_MS};
use alpha_bot_live::core::{Core, Dry, LiveCore};

/// 17:42:00.000 of the told trade: a whole minute.
const H: i64 = 60_000_000;

/// Prices in steps of 0.00001.
const fn p(steps: i64) -> Px {
    steps * 1_000
}

struct Run {
    core: Dry,
    out: Out,
    now_ms: i64,
    /// From a print's stamp to hearing it.
    delay_ms: i64,
    sent: u32,
    closed: u32,
}

impl Run {
    fn give(&mut self, at: i64, ev: Event) {
        self.out.clear();
        self.core.on(Timed { at, ev }, &mut self.out);
        assert!(!self.out.spilt);
        for n in self.out.notes() {
            match n {
                Note::Bounce { sent: Ok(_), .. } => self.sent += 1,
                Note::Closed { .. } => self.closed += 1,
                _ => {}
            }
        }
    }

    fn due(&mut self, at: i64) {
        for _ in 0..1_000 {
            if self.core.deadline().is_none_or(|d| d > at) {
                return;
            }
            self.give(at, Event::Clock);
        }
        panic!("a deadline that never moves");
    }

    /// The thread's turns up to `ms`: one a millisecond.
    fn until(&mut self, ms: i64) {
        while self.now_ms < ms {
            self.now_ms += 1;
            self.due(self.now_ms * NS_IN_MS);
        }
    }

    fn one(&mut self, t_ms: i64, px: Px, coins: i64, taker_buy: bool) {
        let heard = t_ms + self.delay_ms;
        self.until(heard - 1);
        self.core.stamp(t_ms);
        self.due(heard * NS_IN_MS);
        let print = Print {
            coin: Coin(0),
            px,
            qty: coins * E8,
            t_ms,
            id: 0,
            taker_buy,
        };
        self.give(heard * NS_IN_MS, Event::Print(print));
    }
}

#[test]
fn the_told_trade_is_sent_filled_and_closed_on_paper() {
    assert_eq!(
        told_trade(None, 0),
        (1, 2),
        "the entry; the take and the rest"
    );
    assert_eq!(told_trade(Some(16), 0), (1, 2), "in time under the limit");
}

#[test]
fn far_from_the_exchange_only_the_limit_stops_the_send() {
    assert_eq!(told_trade(None, 118), (1, 2), "as in the replay");
    assert_eq!(told_trade(Some(16), 118), (0, 0), "16A.13");
}

/// (entries sent, lots' parts closed)
fn told_trade(late_ms: Option<i64>, delay_ms: i64) -> (u32, u32) {
    let mut core = Dry::new(1, Default::default(), late_ms);
    core.rules(
        Coin(0),
        Rules::new(1_000, E8 / 10, 5 * E8, true, false, Some(1_000)),
    );
    let mut r = Run {
        core,
        out: Out::default(),
        now_ms: H + 52_196 - 1_100_000,
        delay_ms,
        sent: 0,
        closed: 0,
    };
    let mut t = r.now_ms;
    while t < H + 52_196 {
        r.one(t, p(98_501), 1, true);
        t += 250;
    }
    r.one(H + 52_196, p(98_501), 1_000, true);
    r.one(H + 53_182, p(99_000), 1_000, true);
    r.one(H + 53_195, p(102_350), 1_000, true);
    r.one(H + 53_196, p(103_420), 1, true);
    r.one(H + 53_196, p(103_510), 1, true);
    r.one(H + 53_197, p(103_530), 1, true);
    r.one(H + 53_197, p(96_600), 1, false);
    r.one(H + 53_198, p(104_000), 1_000, true);
    for (ms, px, buy) in [
        (53_200, 104_060, true),
        (53_201, 104_130, true),
        (53_204, 104_338, true),
        (53_206, 104_487, true),
        (53_212, 100_187, false),
        (53_216, 100_100, false),
    ] {
        r.one(H + ms, p(px), 1_000, buy);
    }
    // the fall to 0.9493 and the turn: the colour of 12/104/42 ends the rest of the lot
    let (mut t, mut px) = (H + 53_250, p(100_000));
    while t < H + 70_000 {
        r.one(t, px, 1_000, t % 500 == 0);
        px = if t < H + 56_600 {
            px - p(380)
        } else {
            (px + p(150)).min(p(96_600))
        };
        t += 250;
    }
    (r.sent, r.closed)
}
