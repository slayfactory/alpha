//! The dry run's paper chain: spec 17's trade through [`Dry`], driven as the first thread drives it (the print's stamp, a
//! `Clock` while `deadline()` is not after now, then the print).

#![cfg(target_os = "linux")]

use alpha_bot::coin::Rules;
use alpha_bot::types::{Act, Coin, Event, Note, Out, Print, Px, Side, Timed, Why, E8, NS_IN_MS};
use alpha_bot_live::core::{Core, Dry, LiveCore};
use alpha_bot_live::trades::{Row, What};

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
    acts: Vec<Act>,
    /// The record's rows.
    rows: Vec<Row>,
    /// Sends refused for a missing id.
    gapped: u32,
    /// Sends refused for what the contract is.
    foreign: u32,
    /// The road of both connections jams from the first of these milliseconds to the second.
    stall: (i64, i64),
}

impl Run {
    fn give(&mut self, at: i64, ev: Event) {
        self.out.clear();
        self.core.on(Timed { at, ev }, &mut self.out);
        assert!(!self.out.spilt);
        self.acts.extend(self.out.acts());
        while let Some(row) = self.core.row() {
            self.rows.push(row);
        }
        for n in self.out.notes() {
            match n {
                Note::Bounce { sent: Ok(_), .. } => self.sent += 1,
                Note::Closed { .. } => self.closed += 1,
                Note::Bounce {
                    sent: Err(Why::Gap),
                    ..
                } => self.gapped += 1,
                Note::Bounce {
                    sent: Err(Why::NotCrypto),
                    ..
                } => self.foreign += 1,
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
        let mut heard = t_ms + self.delay_ms;
        if t_ms >= self.stall.0 {
            heard = heard.max(self.stall.1);
        }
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
    assert_eq!(counts(None, 0), (1, 2), "the entry; the take and the rest");
    assert_eq!(counts(Some(16), 0), (1, 2), "in time under the limit");
}

#[test]
fn far_from_the_exchange_only_the_limit_stops_the_send() {
    assert_eq!(counts(None, 118), (1, 2), "as in the replay");
    assert_eq!(counts(Some(16), 118), (0, 0), "16A.13");
}

/// The road jams for 5 s with the lot about to open: nothing is lost, so on the stamps nothing changes.
#[test]
fn a_jam_of_five_seconds_changes_no_act_on_the_stamps() {
    let jam = (H + 53_190, H + 58_190);
    let whole = told_trade(None, 118, (i64::MAX, 0));
    assert_eq!((whole.0, whole.1), (1, 2));
    assert_eq!(told_trade(None, 118, jam), whole);
}

#[test]
fn a_missing_id_stops_the_send() {
    let r = run(None, 0, (i64::MAX, 0), Held::Gap);
    assert_eq!((r.sent, r.gapped), (0, 1));
    assert!(r.rows.is_empty());
}

#[test]
fn a_contract_not_on_a_crypto_coin_is_never_sent() {
    let r = run(None, 0, (i64::MAX, 0), Held::Foreign);
    assert_eq!((r.sent, r.foreign), (0, 1));
    assert!(r.rows.is_empty());
}

/// The record holds what the replay's `send`, `fill` and `exit` rows hold.
#[test]
fn the_record_has_the_send_every_fill_and_every_closed_piece() {
    let r = run(None, 0, (i64::MAX, 0), Held::Nothing);
    let rows = &r.rows;
    let send = rows[0];
    assert_eq!(
        (send.what, send.side, send.ms, send.send_ms),
        (What::Send, Side::Short, send.send_ms, send.send_ms)
    );
    assert!(send.ms >= H + 53_196 && send.step == 1_000 && send.lot == E8 / 10);
    let of = |what| rows.iter().filter(move |r| r.what == what);
    assert!(rows.iter().all(|r| r.send_ms == send.send_ms));
    let filled: i64 = of(What::Fill).map(|r| r.qty).sum();
    let closed: i64 = of(What::Exit).map(|r| r.qty).sum();
    assert!(filled > 0, "{rows:?}");
    assert_eq!(filled, closed, "{rows:?}");
    let flags: Vec<_> = of(What::Exit).map(|r| r.flags).collect();
    assert_eq!(flags, ["take", "market colour"], "{rows:?}");
    assert!(of(What::Exit).all(|r| r.usd != 0 && r.ms > send.ms && r.px > 0));
    // every order the core gave has its last row
    let tally = r.core.tally();
    assert!(
        tally.acts >= 3 && tally.acts == tally.ends,
        "{tally:?} {rows:?}"
    );
}

fn counts(late_ms: Option<i64>, delay_ms: i64) -> (u32, u32) {
    let (sent, closed, _) = told_trade(late_ms, delay_ms, (i64::MAX, 0));
    (sent, closed)
}

/// (entries sent, lots' parts closed, every act)
fn told_trade(late_ms: Option<i64>, delay_ms: i64, stall: (i64, i64)) -> (u32, u32, Vec<Act>) {
    let r = run(late_ms, delay_ms, stall, Held::Nothing);
    (r.sent, r.closed, r.acts)
}

/// What holds the coin in a run.
#[derive(Clone, Copy, PartialEq)]
enum Held {
    Nothing,
    Gap,
    Foreign,
    /// The price is back under the entry by the time it arrives.
    Back,
}

fn run(late_ms: Option<i64>, delay_ms: i64, stall: (i64, i64), held: Held) -> Run {
    let mut core = Dry::new(1, Default::default(), late_ms);
    let mut rules = Rules::new(1_000, E8 / 10, 5 * E8, true, false, Some(1_000));
    rules.foreign = held == Held::Foreign;
    core.rules(Coin(0), rules, false);
    core.gap(Coin(0), held == Held::Gap);
    let mut r = Run {
        core,
        out: Out::default(),
        now_ms: H + 52_196 - 1_100_000,
        delay_ms,
        sent: 0,
        closed: 0,
        acts: Vec::new(),
        rows: Vec::new(),
        gapped: 0,
        foreign: 0,
        stall,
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
    if held == Held::Back {
        r.one(H + 53_198, p(103_000), 1, false);
    }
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
    r
}

const WARM_MS: i64 = 1_040_000;
const MINUTE_MS: i64 = 60_000;

/// A coin off the list alone: a print every half second from `from` to `to`, the clock between as the thread gives it.
fn feed(core: &mut Dry, from: i64, to: i64) {
    let mut out = Out::default();
    for t_ms in (from..to).step_by(500) {
        let at = (t_ms + 4) * NS_IN_MS;
        for _ in 0..1_000 {
            if core.deadline().is_none_or(|d| d > at) {
                break;
            }
            out.clear();
            core.on(
                Timed {
                    at,
                    ev: Event::Clock,
                },
                &mut out,
            );
        }
        let print = Print {
            coin: Coin(0),
            px: p(100_000),
            qty: E8,
            t_ms,
            id: 0,
            taker_buy: true,
        };
        out.clear();
        core.on(
            Timed {
                at,
                ev: Event::Print(print),
            },
            &mut out,
        );
    }
}

fn past(core: &mut Dry, now_ms: i64) {
    let now = now_ms / MINUTE_MS;
    let closes: Vec<(i64, Px)> = (now - 240..=now)
        .map(|m| (m * MINUTE_MS, p(100_000)))
        .collect();
    core.past_closes(Coin(0), now_ms, &closes);
}

fn off_the_list(late_ms: Option<i64>) -> Dry {
    let mut core = Dry::new(1, Default::default(), late_ms);
    let rules = Rules::new(1_000, E8 / 10, 5 * E8, true, false, Some(E8));
    core.rules(Coin(0), rules, false);
    assert_eq!(core.reads_past(Coin(0)), Some(false), "off the list");
    core
}

/// (open, held by the minutes, by a hole, by the warm-up, silences)
fn held(core: &Dry) -> (u32, u32, u32, u32, u32) {
    let c = core.census().expect("a census");
    (c.open, c.minutes, c.hole, c.warm_up, c.silences)
}

/// 21:20 of 31.12 in made time: the whole feed jams for 10 s and ids are lost. The core on the stamps has no silence rule, so
/// it keeps the coin's minutes: after the hole's 1 040 s it is whole, and the census says so.
#[test]
fn after_a_jam_on_the_stamps_the_census_says_what_the_core_holds() {
    let mut core = off_the_list(None);
    past(&mut core, H);
    let warm = H + WARM_MS + 2_000;
    feed(&mut core, H, warm);
    assert_eq!(held(&core), (1, 0, 0, 0, 0));
    let back = warm + 10_000;
    core.hole(Coin(0), (back + 4) * NS_IN_MS);
    feed(&mut core, back, back + 1_000);
    assert_eq!(held(&core), (0, 0, 1, 0, 0));
    feed(&mut core, back + 1_000, back + WARM_MS + 2_000);
    assert_eq!(held(&core), (1, 0, 0, 0, 0));
}

/// With the silence rule (live) the core forgets: the closes are read again once the feed is heard, and the coin is whole when
/// its 1 040 s are over.
#[test]
fn after_a_silence_the_closes_read_again_leave_the_coin_whole_with_its_bars() {
    let mut core = off_the_list(Some(16));
    past(&mut core, H);
    let warm = H + WARM_MS + 2_000;
    feed(&mut core, H, warm);
    assert_eq!(held(&core), (1, 0, 0, 0, 0));
    let back = warm + 10_000;
    feed(&mut core, back, back + 1_000);
    assert_eq!(held(&core), (0, 0, 0, 1, 1));
    assert!(core.heard() && core.silences() == 1);
    assert_eq!(core.reads_past(Coin(0)), Some(true), "printed");
    past(&mut core, back + 1_000);
    feed(&mut core, back + 1_000, back + WARM_MS + 2_000);
    assert_eq!(held(&core), (1, 0, 0, 0, 1));
}

/// A send the price had passed on its arrival is marked; one it came back to by then is not.
#[test]
fn a_dry_send_the_price_had_passed_is_marked() {
    let marked = |held| {
        let r = run(None, 0, (i64::MAX, 0), held);
        let would = r.rows.iter().filter(|r| r.flags == "would be refused");
        (would.count(), r.sent, r.closed)
    };
    assert_eq!(marked(Held::Nothing), (1, 1, 2));
    assert_eq!(marked(Held::Back), (0, 1, 2));
}
