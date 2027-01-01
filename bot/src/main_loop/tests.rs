//! The loop against the tape as an exchange (`sim`): spec 17, 16A.5, .8, .13, 1.6, 8.3.

use super::*;
use crate::sim::{Book, NoBook, Refusal, Road, Sim};
use crate::types::{Act, Kind, Order, Qty, E8};

/// 17:42:00.000 of the told trade: a whole minute.
const H: i64 = 60_000_000;

struct Flat(Px);

impl Book for Flat {
    fn sale(&mut self, _: Coin, _: Side, _: Qty, _: i64, _: Px) -> Option<Px> {
        Some(self.0)
    }
}

struct Rig<B> {
    bot: Bot,
    sim: Sim<B>,
    out: Out,
    now: Ns,
    acts: Vec<Act>,
    notes: Vec<Note>,
}

fn rules(tick: Px) -> Rules {
    Rules::new(tick, E8 / 10, 5 * E8, true, false, Some(tick))
}

impl<B: Book> Rig<B> {
    fn new(set: Settings, rules: &[Rules], book: B, refused: Vec<Refusal>) -> Rig<B> {
        let mut sim = Sim::new(Road::default(), book, refused);
        for (i, r) in rules.iter().enumerate() {
            sim.set_step(Coin(i as u16), r.tick);
        }
        Rig {
            bot: Bot::new(set, rules),
            sim,
            out: Out::default(),
            now: 0,
            acts: Vec::new(),
            notes: Vec::new(),
        }
    }

    fn give(&mut self, at: Ns, ev: Event) {
        self.now = self.now.max(at);
        self.out.clear();
        self.bot.on(&Timed { at, ev }, &mut self.out);
        assert!(!self.out.spilt);
        for a in self.out.acts() {
            self.sim.act(a);
            self.acts.push(*a);
        }
        self.notes.extend(self.out.notes().copied());
    }

    /// Everything due before `until`; the answers heard at it too.
    fn pump(&mut self, until: Ns) {
        for _ in 0..1_000_000 {
            let heard = self.sim.next_heard().filter(|&t| t <= until);
            let cancel = self
                .sim
                .deadline()
                .map(|ms| ms * NS_IN_MS)
                .filter(|&t| t <= until);
            let clock = self.bot.deadline().filter(|&t| t < until);
            let first = [cancel, heard, clock].into_iter().flatten().min();
            let Some(t) = first else {
                return;
            };
            if cancel == Some(t) {
                self.sim.advance(t / NS_IN_MS);
            } else if heard == Some(t) {
                let a = self.sim.hear().unwrap();
                self.give(a.at, a.ev);
            } else {
                self.give(t.max(self.now), Event::Clock);
            }
        }
        panic!("a deadline that never moves");
    }

    /// The prints of one millisecond: (coin, price, coins, the taker bought).
    fn ms(&mut self, t_ms: i64, prints: &[(u16, Px, Qty, bool)]) {
        let at = t_ms * NS_IN_MS;
        self.pump(at);
        let v: Vec<Print> = prints
            .iter()
            .map(|&(c, px, qty, taker_buy)| Print {
                coin: Coin(c),
                px,
                qty,
                t_ms,
                id: 0,
                taker_buy,
            })
            .collect();
        for same in v.chunk_by(|a, b| a.coin == b.coin) {
            self.sim.tape(same);
        }
        for p in v {
            self.give(at, Event::Print(p));
        }
    }

    fn one(&mut self, t_ms: i64, coin: u16, px: Px, taker_buy: bool) {
        self.ms(t_ms, &[(coin, px, 1_000 * E8, taker_buy)]);
    }

    /// A flat price for every coin from `from` to `to`, one print a quarter second.
    fn flat(&mut self, from: i64, to: i64, coins: u16, px: Px) {
        let mut t = from;
        while t < to {
            let v: Vec<_> = (0..coins).map(|c| (c, px, E8, c % 2 == 0)).collect();
            self.ms(t, &v);
            t += 250;
        }
    }

    fn sends(&self) -> Vec<Order> {
        self.acts
            .iter()
            .filter_map(|a| match a {
                Act::Send(o) => Some(*o),
                Act::Cancel { .. } | Act::Ask { .. } | Act::AskPosition { .. } => None,
            })
            .collect()
    }

    fn whys(&self) -> Vec<Result<(), Why>> {
        self.notes
            .iter()
            .filter_map(|n| match n {
                Note::Bounce { sent, .. } => Some(sent.map(|_| ())),
                _ => None,
            })
            .collect()
    }

    fn closed(&self) -> Vec<(Qty, Px, Usd)> {
        self.notes
            .iter()
            .filter_map(|n| match *n {
                Note::Closed { qty, px, usd, .. } => Some((qty, px, usd)),
                _ => None,
            })
            .collect()
    }
}

/// Prices of the told trade, in steps of 0.00001.
const fn p(steps: i64) -> Px {
    steps * 1_000
}

#[test]
fn the_told_trade_of_spec_17() {
    let mut r = Rig::new(
        Settings::default(),
        &[rules(1_000)],
        Flat(p(96_846)),
        Vec::new(),
    );
    r.flat(H + 52_196 - 1_100_000, H + 52_196, 1, p(98_501));
    r.one(H + 52_196, 0, p(98_501), true);
    r.one(H + 53_182, 0, p(99_000), true);
    r.one(H + 53_195, 0, p(102_350), true);
    r.ms(
        H + 53_196,
        &[(0, p(103_420), E8, true), (0, p(103_510), E8, true)],
    );
    r.ms(
        H + 53_197,
        &[(0, p(103_530), E8, true), (0, p(96_600), E8, false)],
    );
    r.one(H + 53_198, 0, p(104_000), true);
    let sent = r.sends();
    assert_eq!(sent.len(), 1, "{:?}", r.whys());
    let entry = sent[0];
    assert_eq!(
        (entry.kind, entry.side, entry.px, entry.qty, entry.sig_ms),
        (
            Kind::Entry,
            Side::Short,
            p(103_479),
            36_450_000_000,
            H + 53_197
        )
    );
    r.one(H + 53_200, 0, p(104_060), true);
    r.one(H + 53_201, 0, p(104_130), true);
    assert!(r.closed().is_empty() && r.bot.lots() == 1);
    r.one(H + 53_204, 0, p(104_338), true);
    r.one(H + 53_206, 0, p(104_487), true);
    r.one(H + 53_212, 0, p(100_187), false);
    let take = r.sends()[1];
    assert_eq!(
        (take.kind, take.px, take.qty, take.sig_ms),
        (Kind::Take, p(100_892), 12_150_000_000, H + 53_208)
    );
    r.one(H + 53_216, 0, p(100_100), false);
    assert_eq!(r.closed().len(), 1);
    // the price falls to 0.9493, then turns back: the colour of 12/104/42 ends the lot
    let mut t = H + 53_250;
    let mut px = p(100_000);
    while t < H + 70_000 && r.bot.lots() > 0 {
        r.one(t, 0, px, t % 500 == 0);
        px = if t < H + 56_600 {
            px - p(380)
        } else {
            (px + p(150)).min(p(96_600))
        };
        t += 250;
    }
    let exit = r.sends()[2];
    assert_eq!((exit.kind, exit.qty), (Kind::Market, 24_300_000_000));
    assert_eq!(exit.sig_ms.rem_euclid(250), 125, "at a bar's end");
    assert_eq!(r.sends().len(), 3);
    assert_eq!(r.bot.lots(), 0);
    let closed = r.closed();
    assert_eq!(closed.len(), 2);
    // the take: 121.5 coins bought back, + 3.14 $ before fees
    assert_eq!((closed[0].0, closed[0].1), (12_150_000_000, p(100_892)));
    assert!(closed[0].2 > 3 * E8 && closed[1].2 > 0, "{closed:?}");
}

/// Both coins fall 6 % in one ms and turn back in the next: each wants 322 $.
fn two_fall<B: Book>(r: &mut Rig<B>, coins: u16) -> i64 {
    let t = H + 2_000_000;
    r.flat(t - 1_100_000, t, coins, p(100_000));
    let down: Vec<_> = (0..coins).map(|c| (c, p(94_000), E8, false)).collect();
    r.ms(t, &down);
    let back: Vec<_> = (0..coins).map(|c| (c, p(95_900), E8, true)).collect();
    r.ms(t + 1, &back);
    r.pump((t + 3) * NS_IN_MS);
    t
}

#[test]
fn two_coins_cannot_both_take_the_500() {
    let two = [rules(1_000); 2];
    let mut r = Rig::new(Settings::default(), &two, NoBook, Vec::new());
    two_fall(&mut r, 2);
    assert_eq!(r.whys(), [Ok(()), Err(Why::NoRoom)]);
    assert_eq!(r.sends().len(), 1);
    assert!(r.bot.held_usd() > 300 * E8 && r.bot.held_usd() < 500 * E8);
    // flat 20 $: both fit
    let set = Settings {
        size: size::Settings {
            flat: Some(20 * E8),
            ..size::Settings::default()
        },
        ..Settings::default()
    };
    let mut r = Rig::new(set, &two, NoBook, Vec::new());
    two_fall(&mut r, 2);
    assert_eq!(r.whys(), [Ok(()), Ok(())]);
}

#[test]
fn an_answer_no_lot_holds_is_told_and_a_fill_is_asked_about() {
    let mut r = Rig::new(Settings::default(), &[rules(1_000)], NoBook, Vec::new());
    two_fall(&mut r, 1);
    let id = r.sends()[0].id;
    r.pump((H + 2_100_000) * NS_IN_MS);
    assert_eq!(r.bot.lots(), 0);
    let fill = |id| {
        Event::Answer(Answer {
            id,
            stamp_ms: H + 2_100_000,
            said: Said::Filled {
                px: p(94_000),
                qty: E8,
                maker: true,
            },
        })
    };
    let at = (H + 2_100_004) * NS_IN_MS;
    // the done lot kept its place: the fill brings it back, with its coin
    r.give(at, fill(id));
    assert_eq!(r.bot.lots(), 1);
    assert!(r.bot.held_usd() > 0);
    let acts = r.acts.len();
    r.give(at, fill(OrderId(999)));
    assert_eq!(
        r.notes.last(),
        Some(&Note::Alarm {
            coin: NO_COIN,
            what: Alarm::Orphan { id: OrderId(999) },
        })
    );
    assert_eq!(r.acts.len(), acts);
}

#[test]
fn the_accounts_word_of_unheard_coins_sells_them() {
    let mut r = Rig::new(Settings::default(), &[rules(1_000)], NoBook, Vec::new());
    two_fall(&mut r, 1);
    r.pump((H + 2_100_000) * NS_IN_MS);
    assert_eq!(r.bot.lots(), 0);
    let word = |asked_ms: i64| Event::Position {
        coin: Coin(0),
        side: Side::Long,
        qty: 7 * E8,
        stamp_ms: H,
        asked: asked_ms * NS_IN_MS,
    };
    // the stream's word sells nothing and starts the questions
    r.give((H + 2_100_000) * NS_IN_MS, word(0));
    assert_eq!(r.bot.lots(), 1);
    assert!(r.acts.iter().any(|a| matches!(a, Act::AskPosition { .. })));
    let sends = r.sends().len();
    r.give((H + 2_100_008) * NS_IN_MS, word(H + 2_100_001));
    r.give((H + 2_100_408) * NS_IN_MS, word(H + 2_100_401));
    assert_eq!(r.sends().len(), sends, "asked 400 ms apart");
    r.give((H + 2_100_508) * NS_IN_MS, word(H + 2_100_501));
    let close = r.sends()[sends..].to_vec();
    assert_eq!(close.len(), 1);
    assert_eq!((close[0].kind, close[0].qty), (Kind::Market, 7 * E8));
    assert!(r.notes.iter().any(|n| matches!(
        n,
        Note::Alarm { what: Alarm::Extra { qty, .. }, .. } if *qty == 7 * E8
    )));
}

#[test]
fn a_refusal_ends_the_blow() {
    let t = H + 2_000_000;
    let refused = vec![(Coin(0), Side::Long, t + 1)];
    let mut r = Rig::new(Settings::default(), &[rules(1_000)], NoBook, refused);
    two_fall(&mut r, 1);
    r.pump((t + 20) * NS_IN_MS);
    assert_eq!(r.bot.lots(), 0);
    r.one(t + 30, 0, p(92_000), false);
    r.one(t + 31, 0, p(95_000), true);
    r.pump((t + 40) * NS_IN_MS);
    assert_eq!(r.sends().len(), 1);
    assert_eq!(r.whys(), [Ok(())]);
}

#[test]
fn a_silence_with_an_open_lot_ends_flat() {
    let mut r = Rig::new(Settings::default(), &[rules(1_000)], NoBook, Vec::new());
    let t = two_fall(&mut r, 1);
    // through the limit at 0.94047: filled
    r.one(t + 8, 0, p(94_000), false);
    r.one(t + 12, 0, p(94_500), true);
    assert_eq!(r.bot.lots(), 1);
    // nothing for a second: the clock asks to sell
    r.pump((t + 1_100) * NS_IN_MS);
    // two thirds at once, the take's third when its cancel is answered
    let markets: Vec<_> = r
        .sends()
        .into_iter()
        .filter(|o| o.kind == Kind::Market)
        .map(|o| o.sig_ms)
        .collect();
    assert_eq!(markets, [t + 1_012, t + 1_020]);
    r.one(t + 3_000, 0, p(94_400), false);
    r.pump((t + 3_010) * NS_IN_MS);
    assert_eq!(r.bot.lots(), 0);
    let left: Qty = r.closed().iter().map(|c| c.0).sum();
    assert_eq!(left, r.sends()[0].qty);
    // blind until warm again
    r.one(t + 3_100, 0, p(89_000), false);
    r.flat(t + 3_350, t + 64_000, 1, p(94_400));
    r.one(t + 64_000, 0, p(88_000), false);
    r.one(t + 64_001, 0, p(90_000), true);
    r.pump((t + 64_005) * NS_IN_MS);
    assert_eq!(r.whys().last(), Some(&Err(Why::Blind)));
}

#[test]
fn blind_late_not_traded_not_ours() {
    // no warm-up
    let mut r = Rig::new(Settings::default(), &[rules(1_000)], NoBook, Vec::new());
    r.one(H, 0, p(100_000), true);
    r.one(H + 500, 0, p(100_000), true);
    r.one(H + 1_000, 0, p(94_000), false);
    r.one(H + 1_001, 0, p(95_900), true);
    r.pump((H + 1_010) * NS_IN_MS);
    assert_eq!(r.whys(), [Err(Why::Blind)]);
    // heard 17 ms after its stamp
    let t = H + 2_000_000;
    let mut r = Rig::new(Settings::default(), &[rules(1_000)], NoBook, Vec::new());
    r.flat(t - 1_100_000, t, 1, p(100_000));
    r.one(t, 0, p(94_000), false);
    let late = Print {
        coin: Coin(0),
        px: p(95_900),
        qty: E8,
        t_ms: t + 1,
        id: 0,
        taker_buy: true,
    };
    r.give((t + 18) * NS_IN_MS, Event::Print(late));
    r.pump((t + 30) * NS_IN_MS);
    assert_eq!(r.whys(), [Err(Why::Late)]);
    // no whole previous day
    let none = Rules::new(1_000, E8 / 10, 5 * E8, true, false, None);
    let mut r = Rig::new(Settings::default(), &[none], NoBook, Vec::new());
    two_fall(&mut r, 1);
    assert_eq!(r.whys(), [Err(Why::NotTraded)]);
    // off the list (a step of 0.01 on a price of 0.94) with under 240 minutes: the still long waits
    let coarse = Rules::new(1_000, E8 / 10, 5 * E8, true, false, Some(1_000_000));
    let mut r = Rig::new(Settings::default(), &[coarse], NoBook, Vec::new());
    two_fall(&mut r, 1);
    assert_eq!(r.whys(), [Err(Why::Blind)]);
}

#[test]
fn a_still_long_after_240_minutes() {
    let coarse = Rules::new(1_000, E8 / 10, 5 * E8, true, false, Some(1_000_000));
    let mut r = Rig::new(Settings::default(), &[coarse], NoBook, Vec::new());
    let t = H + 20_000_000;
    let mut at = t - 242 * 60_000;
    while at < t - 1_100_000 {
        r.one(at, 0, p(100_000), true);
        at += 900;
    }
    r.flat(at, t, 1, p(100_000));
    r.one(t, 0, p(94_000), false);
    r.one(t + 1, 0, p(95_900), true);
    r.pump((t + 3) * NS_IN_MS);
    assert_eq!(r.whys(), [Ok(())]);
    // a still lot takes no third
    r.one(t + 8, 0, p(94_000), false);
    r.pump((t + 20) * NS_IN_MS);
    assert_eq!(r.bot.lots(), 1);
    assert_eq!(r.sends().len(), 1);
}

#[test]
fn a_small_stick_is_only_written() {
    let mut r = Rig::new(Settings::default(), &[rules(1_000)], NoBook, Vec::new());
    let t = H + 2_000_000;
    r.flat(t - 1_100_000, t, 1, p(100_000));
    r.one(t, 0, p(96_500), false);
    r.one(t + 1, 0, p(98_500), true);
    r.pump((t + 5) * NS_IN_MS);
    assert!(r.sends().is_empty() && r.whys().is_empty());
    assert!(r.notes.iter().any(
        |n| matches!(*n, Note::Stick { side: Side::Long, extreme, .. } if extreme == p(96_500))
    ));
}

#[test]
fn a_bar_end_many_lots_wait_for_is_served_one_coin_a_clock() {
    let set = Settings {
        size: size::Settings {
            flat: Some(20 * E8),
            ..size::Settings::default()
        },
        ..Settings::default()
    };
    let many = [rules(1_000); 20];
    let mut r = Rig::new(set, &many, NoBook, Vec::new());
    let t = two_fall(&mut r, 20);
    assert_eq!(r.sends().len(), 20);
    let fills: Vec<_> = (0..20).map(|c| (c, p(94_000), 1_000 * E8, false)).collect();
    r.ms(t + 8, &fills);
    assert_eq!(r.bot.lots(), 20);
    // a rise and a turn: every lot's colour ends on the same bar
    let mut at = t + 100;
    let mut px = p(94_100);
    while at < t + 20_000 {
        let v: Vec<_> = (0..20)
            .map(|c| (c, px, 1_000 * E8, at % 500 == 100))
            .collect();
        r.ms(at, &v);
        px = if at < t + 4_000 {
            px + p(90)
        } else {
            px - p(20)
        };
        at += 250;
    }
    assert_eq!(r.bot.lots(), 0);
}

/// The told blow of one coin off the list at `T`, after the prices of `price` for the minutes before it: from prints since 250
/// minutes before (`fetched` = `None`), or from prints of the last 1 100 s and the closes `fetched` gives for the older minutes.
fn still_long(price: fn(i64) -> Px, fetched: Option<std::ops::Range<i64>>) -> Vec<Result<(), Why>> {
    const T: i64 = H + 24_000_000;
    let off = Rules::new(1_000, E8 / 10, 5 * E8, true, false, Some(p(100)));
    let mut r = Rig::new(Settings::default(), &[off], NoBook, Vec::new());
    let live = if fetched.is_some() {
        T - 1_100_000
    } else {
        T - 250 * 60_000
    };
    let mut t = live;
    while t < T {
        r.one(t, 0, price(t - T), false);
        t += 250;
    }
    if let Some(minutes) = fetched {
        // newest first; the minute that runs at the asking is offered with a price that is not quiet
        let mut closes: Vec<(i64, Px)> = minutes
            .rev()
            .map(|m| (T + m * 60_000, price(m * 60_000 + 59_750)))
            .collect();
        closes.push((T, p(50_000)));
        r.bot.past_closes(Coin(0), T, &closes);
    }
    r.one(T, 0, p(94_000), false);
    r.one(T + 1, 0, p(95_900), true);
    r.pump((T + 3) * NS_IN_MS);
    r.whys()
}

/// Flat at 1.0: quiet.
fn flat_price(_: i64) -> Px {
    p(100_000)
}

/// 0.89 until 200 minutes before the blow, then up to 1.0 over 5 minutes, too slow to be a blow: not quiet.
fn moved_price(t: i64) -> Px {
    let up = (t + 200 * 60_000).clamp(0, 5 * 60_000);
    p(89_000 + 11_000 * up / (5 * 60_000))
}

#[test]
fn fetched_closes_answer_as_the_prints_of_the_same_minutes_do() {
    assert_eq!(still_long(flat_price, None), [Ok(())]);
    assert_eq!(still_long(flat_price, Some(-250..0)), [Ok(())]);
    assert_eq!(still_long(moved_price, None), [Err(Why::NotOurs)]);
    assert_eq!(still_long(moved_price, Some(-250..0)), [Err(Why::NotOurs)]);
    // ten minutes missing before the listening began: the history does not reach it
    assert_eq!(still_long(flat_price, Some(-250..-29)), [Err(Why::Blind)]);
    // too short a history
    assert_eq!(still_long(flat_price, Some(-239..0)), [Err(Why::Blind)]);
}

/// В-409: a coin the living list takes out with a lot open gets no new entry while the lot runs on to its end; back in the
/// pool without having been heard, it is blind as a new listing is.
#[test]
fn a_left_out_coin_exits_its_lot_and_returns_blind() {
    let mut r = Rig::new(Settings::default(), &[rules(1_000)], NoBook, Vec::new());
    let t = two_fall(&mut r, 1);
    r.bot.set_out(Coin(0), true);
    assert!(r.bot.holds(Coin(0)), "the entry stands");
    r.one(t + 10, 0, p(93_000), false);
    let mut at = t + 250;
    while at < t + 60_000 && r.bot.holds(Coin(0)) {
        r.one(at, 0, p(88_000), false);
        at += 250;
    }
    assert!(
        !r.bot.holds(Coin(0)) && !r.closed().is_empty(),
        "its exits ran"
    );
    // a blow of it while it is out: no entry
    let blow = |r: &mut Rig<NoBook>, t: i64| {
        r.one(t, 0, p(82_000), false);
        r.one(t + 1, 0, p(84_000), true);
        r.pump((t + 3) * NS_IN_MS);
        r.whys().last().copied()
    };
    r.flat(at, at + 300_000, 1, p(88_000));
    assert_eq!(blow(&mut r, at + 300_000), Some(Err(Why::NotTraded)));
    r.bot.set_out(Coin(0), false);
    r.bot.renew(Coin(0));
    let t = at + 400_000;
    assert_eq!(r.bot.blind_at(Coin(0), t), Some(Blind::NoPrint));
    r.one(t, 0, p(88_000), true);
    let warm_up = r.bot.blind_at(Coin(0), t);
    assert!(matches!(warm_up, Some(Blind::WarmUp { .. })), "{warm_up:?}");
    // no bars of its own yet: the fall is not even judged, and nothing is sent
    let (sends, whys) = (r.sends().len(), r.whys().len());
    blow(&mut r, t + 500);
    assert_eq!((r.sends().len(), r.whys().len()), (sends, whys));
}
