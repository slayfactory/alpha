//! TK-1129 verifier, third reading: attacks on the lot and the loop @ 6f08c2467, kept as tests. `p` = a fault it found, `c` = a control.
#![allow(dead_code)]
use crate::bars::Colour;
use crate::coin::Rules;
use crate::exits::{Ids, Lot, Plan};
use crate::main_loop::{Bot, Settings};
use crate::size::stop_share;
use crate::types::*;

const T0: i64 = 1_798_479_773_197;
const Q: Qty = 1_000 * E8;
const OURS: Px = 100_050_000;
const LOW: Px = 98_000_000;
const HIGH: Px = 101_000_000;

struct B {
    lot: Lot,
    ids: Ids,
    out: Out,
    alarms: Vec<String>,
}
fn ns(ms: i64) -> Ns {
    ms * NS_IN_MS
}
fn plan() -> Plan {
    let rules = Rules::new(1_000, E8, 5 * E8, true, false, Some(1_000));
    Plan {
        coin: Coin(1),
        side: Side::Long,
        px: OURS,
        qty: Q,
        stop: stop_share(106_000_000, 100_000_000),
        rules,
        takes: false,
        sig_ms: T0,
    }
}
impl B {
    fn new() -> B {
        let (mut ids, mut out) = (Ids::default(), Out::default());
        let lot = Lot::send(
            plan(),
            Colour::new(Side::Long, i64::MAX),
            &mut ids,
            &mut out,
        );
        out.clear();
        B {
            lot,
            ids,
            out,
            alarms: Vec::new(),
        }
    }
    fn got(&mut self) -> Vec<Act> {
        for n in self.out.notes() {
            if let Note::Alarm { what, .. } = n {
                self.alarms.push(format!("{what:?}"));
            }
        }
        let v = self.out.acts().copied().collect();
        self.out.clear();
        v
    }
    fn say(&mut self, id: u32, at: i64, stamp: i64, said: Said) -> Vec<Act> {
        self.lot.on_answer(
            &Answer {
                id: OrderId(id),
                stamp_ms: stamp,
                said,
            },
            ns(at),
            &mut self.ids,
            &mut self.out,
        );
        self.got()
    }
    fn fill(&mut self, id: u32, at: i64, stamp: i64, px: Px, coins: i64) -> Vec<Act> {
        self.say(
            id,
            at,
            stamp,
            Said::Filled {
                px,
                qty: coins * E8,
                maker: true,
            },
        )
    }
    fn pos(&mut self, at: i64, stamp: i64, coins: i64) -> Vec<Act> {
        self.lot.on_position(
            coins * E8,
            stamp,
            ns(stamp),
            ns(at),
            &mut self.ids,
            &mut self.out,
        );
        self.got()
    }
    fn print(&mut self, ms: i64, px: Px) -> Vec<Act> {
        let p = Print {
            coin: Coin(1),
            px,
            qty: E8,
            t_ms: ms,
            id: 0,
            taker_buy: false,
        };
        self.lot.on_print(&p, ns(ms), &mut self.ids, &mut self.out);
        self.got()
    }
    /// Every deadline up to `ms`, nobody answers.
    fn run(&mut self, ms: i64) -> Vec<Act> {
        let mut all = Vec::new();
        for _ in 0..200 {
            let Some(d) = self.lot.deadline().filter(|d| *d <= ns(ms)) else {
                break;
            };
            self.lot.on_clock(d, &mut self.ids, &mut self.out);
            all.extend(self.got());
        }
        all
    }
    fn open(&self) -> i64 {
        self.lot.open() / E8
    }
    fn lived(&mut self) {
        self.say(1, T0 + 8, T0 + 4, Said::Accepted);
    }
}
fn kinds(v: &[Act]) -> Vec<(Kind, Qty)> {
    v.iter()
        .filter_map(|a| {
            if let Act::Send(o) = a {
                Some((o.kind, o.qty / E8))
            } else {
                None
            }
        })
        .collect()
}

/// C1. The word older than the last fill changes nothing; an equal count changes nothing.
#[test]
fn c1_an_older_word_is_ignored() {
    let mut b = B::new();
    b.lived();
    b.fill(1, T0 + 14, T0 + 10, OURS, 1_000);
    b.pos(T0 + 20, T0 + 9, 0);
    b.pos(T0 + 21, T0 + 10, 1_000);
    b.run(T0 + 3_000);
    assert_eq!((b.open(), b.lot.exit()), (1_000, None), "{:?}", b.alarms);
}
/// C2. The word is ahead of the fill message (Binance sends the account's word first): nothing is sold.
#[test]
fn c2_the_word_before_the_fill_message() {
    let mut b = B::new();
    b.lived();
    b.pos(T0 + 13, T0 + 10, 1_000);
    let a = b.fill(1, T0 + 14, T0 + 10, OURS, 1_000);
    let c = b.run(T0 + 3_000);
    assert_eq!(
        (b.open(), kinds(&a), kinds(&c)),
        (1_000, vec![], vec![]),
        "{:?}",
        b.alarms
    );
}
/// C3. The fill message never comes; the word and then the exchange's State do: once, not twice.
#[test]
fn c3_the_word_then_the_state() {
    let mut b = B::new();
    b.lived();
    b.pos(T0 + 13, T0 + 10, 1_000);
    b.say(
        1,
        T0 + 21,
        T0 + 17,
        Said::State {
            filled: Q,
            left: 0,
            px: OURS,
            open: false,
        },
    );
    b.run(T0 + 3_000);
    assert_eq!((b.open(), b.lot.exit()), (1_000, None), "{:?}", b.alarms);
}
/// P1. Two fills of one ms; the word after the first carries the same stamp, the word after the second is lost.
#[test]
fn p1_a_word_with_the_stamp_of_the_last_fill() {
    let mut b = B::new();
    b.lived();
    b.pos(T0 + 13, T0 + 10, 300);
    b.fill(1, T0 + 14, T0 + 10, OURS, 300);
    b.fill(1, T0 + 14, T0 + 10, OURS, 700);
    b.run(T0 + 3_000);
    let stop = b.print(T0 + 3_100, LOW);
    assert_eq!(
        b.open(),
        1_000,
        "700 coins forgotten, the stop sells {:?}, alarms {:?}",
        kinds(&stop),
        b.alarms
    );
}
/// P2. The fill is learned from State (its message lost); a word from before the fill comes after it.
#[test]
fn p2_an_old_word_after_a_fill_learned_from_state() {
    let mut b = B::new();
    b.lived();
    b.run(T0 + 1_100);
    b.say(1, T0 + 1_120, T0 + 1_116, Said::Rejected { code: -2011 });
    b.say(
        1,
        T0 + 1_130,
        T0 + 1_126,
        Said::State {
            filled: Q,
            left: 0,
            px: OURS,
            open: false,
        },
    );
    assert_eq!(b.open(), 1_000);
    b.pos(T0 + 1_140, T0 + 9, 0);
    b.run(T0 + 3_000);
    let stop = b.print(T0 + 3_100, LOW);
    assert_eq!(
        b.open(),
        1_000,
        "forgotten, done {}, the stop sells {:?}, alarms {:?}",
        b.lot.done(),
        kinds(&stop),
        b.alarms
    );
}
/// P2b. A sale learned from State, an old word of the whole position after it: the bot sells what is not there.
#[test]
fn p2b_an_old_word_after_a_sale_learned_from_state() {
    let mut b = B::new();
    b.lived();
    b.fill(1, T0 + 14, T0 + 10, OURS, 1_000);
    b.lot.flatten(ns(T0 + 100), &mut b.ids, &mut b.out);
    let a = b.got();
    let id = a
        .iter()
        .find_map(|a| {
            if let Act::Send(o) = a {
                Some(o.id.0)
            } else {
                None
            }
        })
        .unwrap();
    b.say(
        id,
        T0 + 1_300,
        T0 + 1_296,
        Said::State {
            filled: Q,
            left: 0,
            px: OURS,
            open: false,
        },
    );
    assert_eq!(b.open(), 0);
    b.pos(T0 + 1_310, T0 + 50, 1_000);
    let c = b.run(T0 + 5_000);
    assert_eq!(kinds(&c), vec![], "coins sold again, alarms {:?}", b.alarms);
}
/// P3. An entry never heard of dies by two «unknown» 3 s apart; its true end comes later: 600 of 1 000 bought, the fills lost.
#[test]
fn p3_the_true_end_after_the_death_by_unknown() {
    let mut b = B::new();
    let mut t = T0;
    for _ in 0..60 {
        let Some(d) = b.lot.deadline() else { break };
        t = d / NS_IN_MS;
        b.lot.on_clock(d, &mut b.ids, &mut b.out);
        let a = b.got();
        for x in a {
            match x {
                Act::Ask { .. } => {
                    b.say(1, t + 8, t + 4, Said::Unknown);
                }
                Act::Cancel { .. } => {
                    b.say(1, t + 8, t + 4, Said::Rejected { code: -2011 });
                }
                _ => {}
            }
        }
        if b.lot.done() {
            break;
        }
    }
    assert!(b.lot.done(), "not dead by {} ms", t - T0);
    let seen = b.alarms.len();
    b.say(1, t + 50, t + 46, Said::Cancelled { left: 400 * E8 });
    b.run(t + 5_000);
    assert!(
        b.open() == 600 || b.alarms.len() > seen,
        "dead after {} ms; «cancelled, 400 left» of 1 000: open {}, no alarm {:?}",
        t - T0,
        b.open(),
        b.alarms
    );
}
/// P4. The word cuts 100 truly gone coins; the later sale of the 900 is learned from State.
#[test]
fn p4_a_sale_learned_from_state_after_a_cut() {
    let mut b = B::new();
    b.lived();
    b.fill(1, T0 + 14, T0 + 10, OURS, 1_000);
    b.pos(T0 + 500, T0 + 496, 900);
    // one word forgets nothing now: the second, asked 500 ms later, says the same
    assert_eq!(b.open(), 1_000);
    b.pos(T0 + 1_010, T0 + 1_006, 900);
    b.run(T0 + 1_600);
    assert_eq!(b.open(), 900);
    b.lot.flatten(ns(T0 + 2_000), &mut b.ids, &mut b.out);
    let a = b.got();
    let id = a
        .iter()
        .find_map(|a| {
            if let Act::Send(o) = a {
                Some(o.id.0)
            } else {
                None
            }
        })
        .unwrap();
    let c = b.say(
        id,
        T0 + 3_100,
        T0 + 3_096,
        Said::State {
            filled: 900 * E8,
            left: 0,
            px: OURS,
            open: false,
        },
    );
    assert_eq!(
        (b.open(), kinds(&c)),
        (0, vec![]),
        "coins that do not exist are open"
    );
}
/// P5. One wrong smaller number with an honest new stamp: how long do the coins stand without a stop if nobody speaks again?
#[test]
fn p5_one_wrong_smaller_number() {
    let mut b = B::new();
    b.lived();
    b.fill(1, T0 + 14, T0 + 10, OURS, 1_000);
    b.pos(T0 + 500, T0 + 496, 0);
    let a = b.run(T0 + 60_000);
    let asked = a
        .iter()
        .filter(|a| matches!(a, Act::AskPosition { .. }))
        .count();
    let stop = b.print(T0 + 60_100, LOW);
    assert!(b.open() == 1_000 || asked > 0, "1 000 coins forgotten after one word, done {}, the word was not asked again ({asked}), the stop sells {:?}, alarms {:?}", b.lot.done(), kinds(&stop), b.alarms);
}
/// C6. 100 fills of one coin each without a trade id, each told twice, the copies 40 messages later.
#[test]
fn c6_many_pieces_with_old_copies() {
    let mut b = B::new();
    b.lived();
    for i in 0..1_000_i64 {
        b.fill(1, T0 + 14 + i, T0 + 10 + i, OURS, 1);
        if i >= 40 {
            b.fill(1, T0 + 14 + i, T0 + 10 + i - 40, OURS, 1);
        }
    }
    assert_eq!(b.open(), 1_000);
}
/// P7. An exchange that refuses every close at once: how many closes go in the worst sliding minute?
#[test]
fn p7_closes_in_a_sliding_minute() {
    let mut b = B::new();
    b.lived();
    b.fill(1, T0 + 14, T0 + 10, OURS, 1_000);
    b.lot.flatten(ns(T0 + 100), &mut b.ids, &mut b.out);
    let mut todo: Vec<(i64, u32)> = Vec::new();
    let mut sent = Vec::new();
    let mut t = T0 + 100;
    let mut a = b.got();
    while t < T0 + 200_000 {
        for x in &a {
            if let Act::Send(o) = x {
                sent.push(t);
                todo.push((t + 8, o.id.0));
            }
        }
        let d = b.lot.deadline().map_or(i64::MAX, |d| d / NS_IN_MS);
        let n = todo.first().map_or(i64::MAX, |x| x.0);
        if d.min(n) == i64::MAX {
            break;
        }
        if n <= d {
            t = n;
            let id = todo.remove(0).1; // «accepted» first: the exchange answers again, every pause is zero
            let mut v = b.say(id, t, t - 4, Said::Accepted);
            v.extend(b.say(id, t, t - 4, Said::Cancelled { left: Q }));
            a = v;
        } else {
            t = d.max(t);
            b.lot.on_clock(ns(t), &mut b.ids, &mut b.out);
            a = b.got();
        }
    }
    let worst = sent
        .iter()
        .map(|&s| sent.iter().filter(|&&x| x >= s && x < s + 60_000).count())
        .max()
        .unwrap_or(0);
    let second = sent
        .iter()
        .map(|&s| sent.iter().filter(|&&x| x >= s && x < s + 1_000).count())
        .max()
        .unwrap_or(0);
    println!(
        "ROW closes sent in 200 s {}, worst sliding minute {worst}, worst second {second}",
        sent.len()
    );
    assert!(worst <= 80, "{worst} closes in a sliding minute, not 80");
}

/// P10. A closing order's end is learned from State before its fill message (another connection); the rest is sold by an order that takes its
/// slot; then the fill message comes: counted a second time.
#[test]
fn p10_a_fill_learned_from_state_is_counted_again() {
    let mut b = B::new();
    b.lived();
    b.fill(1, T0 + 14, T0 + 10, OURS, 1_000);
    b.lot.flatten(ns(T0 + 100), &mut b.ids, &mut b.out);
    assert_eq!(kinds(&b.got()), [(Kind::Market, 1_000)]);
    let q = b.run(T0 + 1_100);
    assert_eq!(q.iter().filter(|a| matches!(a, Act::Ask { .. })).count(), 1);
    let c = b.say(
        2,
        T0 + 1_108,
        T0 + 1_104,
        Said::State {
            filled: 800 * E8,
            left: 200 * E8,
            px: OURS,
            open: false,
        },
    );
    assert_eq!((b.open(), kinds(&c)), (200, vec![(Kind::Market, 200)]));
    b.say(
        2,
        T0 + 1_110,
        T0 + 104,
        Said::Filled {
            px: OURS,
            qty: 800 * E8,
            maker: false,
        },
    );
    assert_eq!(
        b.open(),
        200,
        "200 coins are at the exchange, their close still flies; the lot thinks none, alarms {:?}",
        b.alarms
    );
}
/// P10b. The same with the stop: how late must the fill message be?
#[test]
fn p10b_the_smallest_lag_at_the_stop() {
    let mut first = None;
    for lag in 0..1_500_i64 {
        let mut b = B::new();
        b.lived();
        b.fill(1, T0 + 14, T0 + 10, OURS, 1_000);
        assert_eq!(kinds(&b.print(T0 + 50, LOW)), [(Kind::StopLimit, 1_000)]);
        // (heard at, id, stamp, word): the limit trades 400 at +140, is cancelled at +158; every market order sells half and gives up the rest
        let mut q: Vec<(i64, u32, i64, Said)> = vec![
            (58, 2, 54, Said::Accepted),
            (
                144 + lag,
                2,
                140,
                Said::Filled {
                    px: OURS,
                    qty: 400 * E8,
                    maker: true,
                },
            ),
        ];
        let (mut t, mut truth) = (50, 1_000);
        let mut told = vec![(2u32, 1_000i64, 400i64)];
        for _ in 0..200 {
            let d = b.lot.deadline().map_or(i64::MAX, |d| d / NS_IN_MS - T0);
            q.sort_by_key(|x| x.0);
            let n = q.first().map_or(i64::MAX, |x| x.0);
            if d.min(n) == i64::MAX || d.min(n) > 1_900 {
                break;
            }
            let a = if n <= d {
                t = n.max(t);
                let (_, id, s, w) = q.remove(0);
                b.say(id, T0 + t, T0 + s, w)
            } else {
                t = d.max(t);
                b.lot.on_clock(ns(T0 + t), &mut b.ids, &mut b.out);
                b.got()
            };
            for x in a {
                match x {
                    Act::Cancel { id, .. } if id.0 == 2 => {
                        q.push((t + 8, 2, t + 4, Said::Cancelled { left: 600 * E8 }));
                        if truth == 1_000 {
                            truth = 600;
                        }
                    }
                    Act::Ask { id, .. } => {
                        let &(_, qty, f) = told.iter().find(|x| x.0 == id.0).unwrap();
                        q.push((
                            t + 8,
                            id.0,
                            t + 4,
                            Said::State {
                                filled: f * E8,
                                left: (qty - f) * E8,
                                px: OURS,
                                open: false,
                            },
                        ));
                    }
                    Act::Send(o) => {
                        let c = o.qty / E8;
                        let f = if c > 1 { c / 2 } else { c };
                        let f = f.min(truth);
                        truth -= f;
                        told.push((o.id.0, c, f));
                        q.push((
                            t + 8,
                            o.id.0,
                            t + 4,
                            Said::Filled {
                                px: OURS,
                                qty: f * E8,
                                maker: false,
                            },
                        ));
                        q.push((t + 8, o.id.0, t + 4, Said::Cancelled { left: (c - f) * E8 }));
                    }
                    _ => {}
                }
            }
        }
        if b.lot.done() && truth > 0 && first.is_none() {
            first = Some((lag, truth));
        }
    }
    println!("ROW the limit at the stop part-filled, its fill message late by: first lag with coins forgotten {first:?}");
    assert!(first.is_none(), "{first:?}");
}

// ---- the loop
struct L {
    bot: Bot,
    out: Out,
    notes: Vec<String>,
    closed: i64,
}
impl L {
    fn new() -> L {
        let r = Rules::new(1_000, E8, 5 * E8, true, false, Some(1_000));
        L {
            bot: Bot::new(
                Settings {
                    silence_ms: None,
                    ..Settings::default()
                },
                &[r; 3],
            ),
            out: Out::default(),
            notes: Vec::new(),
            closed: 0,
        }
    }
    fn on(&mut self, ms: i64, ev: Event) -> Vec<Act> {
        self.out.clear();
        self.bot.on(&Timed { at: ns(ms), ev }, &mut self.out);
        for n in self.out.notes() {
            match n {
                Note::Alarm { what, .. } => self.notes.push(format!("{what:?}")),
                Note::Closed { usd, .. } => self.closed += usd,
                _ => {}
            }
        }
        self.out.acts().copied().collect()
    }
    fn run(&mut self, ms: i64) -> Vec<(i64, Act)> {
        let mut v = Vec::new();
        for _ in 0..1_000 {
            let Some(d) = self.bot.deadline().filter(|d| *d <= ns(ms)) else {
                break;
            };
            let t = d / NS_IN_MS;
            v.extend(self.on(t, Event::Clock).into_iter().map(|a| (t, a)));
        }
        v
    }
    fn print(&mut self, ms: i64, coin: u16, px: Px) -> Vec<Act> {
        self.on(
            ms,
            Event::Print(Print {
                coin: Coin(coin),
                px,
                qty: E8,
                t_ms: ms,
                id: 0,
                taker_buy: false,
            }),
        )
    }
    fn pos(&mut self, ms: i64, side: Side, coins: i64) -> Vec<Act> {
        self.on(
            ms,
            Event::Position {
                coin: Coin(1),
                side,
                qty: coins * E8,
                stamp_ms: ms - 4,
                asked: (ms - 4) * NS_IN_MS,
            },
        )
    }
}
/// P6. A position nobody of ours opened (a hand's trade, another program): what does the bot do, and what enters the brake?
fn foreign(side: Side, printed: bool) -> (Vec<(Kind, Side, i64)>, i64, String) {
    let mut l = L::new();
    if printed {
        l.print(T0, 1, OURS);
    }
    let before = format!("{:?}", l.bot.risk());
    l.pos(T0 + 100, side, 1_000);
    let mut v: Vec<(i64, Act)> = l
        .pos(T0 + 612, side, 1_000)
        .into_iter()
        .map(|a| (T0 + 612, a))
        .collect();
    v.extend(l.run(T0 + 1_200));
    let sends: Vec<_> = v
        .iter()
        .filter_map(|(t, a)| {
            if let Act::Send(o) = a {
                Some((o.kind, o.side, o.qty / E8, o.id, *t))
            } else {
                None
            }
        })
        .collect();
    if let Some(&(_, _, _, id, t)) = sends.first() {
        l.on(
            t + 8,
            Event::Answer(Answer {
                id,
                stamp_ms: t + 4,
                said: Said::Filled {
                    px: OURS,
                    qty: Q,
                    maker: false,
                },
            }),
        );
    }
    let after = format!("{:?}", l.bot.risk());
    println!("ROW foreign {side:?}, a print before {printed}: sends {sends:?}, closed {:.2} $, alarms {:?}\n    brake before {before}\n    brake after  {after}", l.closed as f64 / 1e8, l.notes);
    (
        sends.iter().map(|s| (s.0, s.1, s.2)).collect(),
        l.closed,
        after,
    )
}
/// Kept as the decided rule, not as the finding: a coin the bot did not buy is sold after two words (`contract.md`: its own account).
#[test]
fn p6a_a_foreign_position_is_sold_after_two_words() {
    for side in [Side::Long, Side::Short] {
        assert_eq!(foreign(side, true).0, [(Kind::Market, side, 1_000)]);
    }
}
#[test]
fn p6b_a_position_before_the_first_print_and_the_brake() {
    let v: Vec<_> = [Side::Long, Side::Short]
        .into_iter()
        .map(|s| foreign(s, false).1 as f64 / 1e8)
        .collect();
    assert!(
        v.iter().all(|u| u.abs() < 5.0),
        "the whole notional enters as a result: long {:.2} $, short {:.2} $",
        v[0],
        v[1]
    );
}

// ---- the hands' order: a `State` or `Cancelled` comes before the fills it counts, and every fill is passed on

/// An entry's end told first, its two fills after: once.
#[test]
fn h1_the_entrys_end_before_its_fills() {
    let mut b = B::new();
    b.lived();
    b.say(
        1,
        T0 + 1_020,
        T0 + 1_016,
        Said::Cancelled { left: 400 * E8 },
    );
    assert_eq!(b.open(), 600);
    b.fill(1, T0 + 1_021, T0 + 10, OURS, 250);
    b.fill(1, T0 + 1_022, T0 + 11, OURS, 350);
    assert_eq!(
        (b.open(), b.lot.filled() / E8),
        (600, 600),
        "{:?}",
        b.alarms
    );
}
/// A close's end told first, its fill after its slot was taken by many later closes: once.
#[test]
fn h2_a_closes_total_before_its_fill_and_after_its_slot_is_taken() {
    let mut b = B::new();
    b.lived();
    b.fill(1, T0 + 14, T0 + 10, OURS, 1_000);
    b.lot.flatten(ns(T0 + 100), &mut b.ids, &mut b.out);
    let mut a = b.got();
    let mut t = T0 + 1_100;
    // eight closes, each sells 100 told by its total alone
    for n in 0..8_i64 {
        let id = a
            .iter()
            .find_map(|a| {
                if let Act::Send(o) = a {
                    Some(o.id.0)
                } else {
                    None
                }
            })
            .unwrap();
        a = b.say(
            id,
            t,
            t - 4,
            Said::State {
                filled: 100 * E8,
                left: (900 - 100 * n) * E8,
                px: OURS,
                open: false,
            },
        );
        t += 1_100;
    }
    assert_eq!(b.open(), 200);
    for id in 2..10 {
        b.fill(id, t, t - 4, OURS, 100);
        t += 1;
    }
    assert_eq!(b.open(), 200, "{:?}", b.alarms);
}

// ---- after a restart: coins on the account, handed to the loop as positions

/// An account that holds `held` coins of coin 1 long, answers every question, and refuses the first `refuse` closes with `code`.
struct Account {
    l: L,
    held: i64,
    refuse: u32,
    code: i32,
    sends: Vec<(i64, i64)>,
    wire: Vec<(i64, Event)>,
}
impl Account {
    fn new(held: i64, refuse: u32, code: i32) -> Account {
        Account {
            l: L::new(),
            held,
            refuse,
            code,
            sends: Vec::new(),
            wire: Vec::new(),
        }
    }
    fn take(&mut self, ms: i64, acts: Vec<Act>) {
        for a in acts {
            match a {
                Act::AskPosition { coin, side, .. } => self.wire.push((
                    ms + 8,
                    Event::Position {
                        coin,
                        side,
                        qty: self.held * E8,
                        stamp_ms: T0,
                        asked: ns(ms),
                    },
                )),
                Act::Send(o) => {
                    let c = o.qty / E8;
                    self.sends.push((ms, c));
                    if self.refuse > 0 {
                        self.refuse -= 1;
                        self.wire.push((
                            ms + 8,
                            Event::Answer(Answer {
                                id: o.id,
                                stamp_ms: ms + 4,
                                said: Said::Rejected { code: self.code },
                            }),
                        ));
                    } else {
                        let f = c.min(self.held);
                        self.held -= f;
                        self.wire.push((
                            ms + 8,
                            Event::Answer(Answer {
                                id: o.id,
                                stamp_ms: ms + 4,
                                said: Said::State {
                                    filled: f * E8,
                                    left: (c - f) * E8,
                                    px: OURS,
                                    open: false,
                                },
                            }),
                        ));
                        self.wire.push((
                            ms + 9,
                            Event::Answer(Answer {
                                id: o.id,
                                stamp_ms: ms + 4,
                                said: Said::Filled {
                                    px: OURS,
                                    qty: f * E8,
                                    maker: false,
                                },
                            }),
                        ));
                    }
                }
                // a refused close was never at the exchange
                Act::Ask { id, .. } => self.wire.push((
                    ms + 8,
                    Event::Answer(Answer {
                        id,
                        stamp_ms: ms + 4,
                        said: Said::Unknown,
                    }),
                )),
                Act::Cancel { .. } => {}
            }
        }
    }
    /// The hands' word of the stream at `T0`, then everything until `until`; `add` = coins that appear on the account and when.
    fn start(&mut self, add: &[(i64, i64)], until: i64) {
        self.wire.push((
            T0,
            Event::Position {
                coin: Coin(1),
                side: Side::Long,
                qty: self.held * E8,
                stamp_ms: T0,
                asked: 0,
            },
        ));
        let mut added = 0;
        for _ in 0..2_000 {
            let next = self.wire.iter().map(|w| w.0).min();
            let due = self.l.bot.deadline().map(|d| d / NS_IN_MS);
            let Some(t) = next.into_iter().chain(due).min().filter(|t| *t <= until) else {
                break;
            };
            while added < add.len() && add[added].0 <= t {
                self.held += add[added].1;
                added += 1;
            }
            let ev = match self.wire.iter().position(|w| w.0 == t) {
                Some(i) => self.wire.remove(i).1,
                None => Event::Clock,
            };
            let acts = self.l.on(t, ev);
            self.take(t, acts);
        }
        self.held += add[added..]
            .iter()
            .filter(|a| a.0 <= until)
            .map(|a| a.1)
            .sum::<i64>();
    }
}
/// No print of the coin yet: the stream's word sells nothing, two answers 500 ms apart do.
#[test]
fn r1_coins_after_a_restart_are_sold_with_no_print_yet() {
    let mut a = Account::new(1_000, 0, 0);
    a.start(&[], T0 + 10_000);
    assert_eq!((a.held, a.l.bot.lots()), (0, 0), "{:?}", a.l.notes);
    assert_eq!(a.sends.len(), 1, "{:?}", a.sends);
    assert!((500..2_000).contains(&(a.sends[0].0 - T0)), "{:?}", a.sends);
    assert!(a.l.closed.abs() < 5 * E8, "{}", a.l.closed);
}
/// The first closes refused: asked again, sent again, sold.
#[test]
fn r2_coins_after_a_restart_are_sold_through_refusals() {
    for code in [-1003, -2022, -1007] {
        let mut a = Account::new(1_000, 6, code);
        a.start(&[], T0 + 60_000);
        assert_eq!(
            (a.held, a.l.bot.lots()),
            (0, 0),
            "code {code}: {:?} {:?}",
            a.sends,
            a.l.notes
        );
        assert!(a.sends.len() <= 8, "code {code}: {:?}", a.sends);
    }
}
/// An old entry fills while it is being cancelled: between the words, and after the first sale.
#[test]
fn r3_an_old_entry_that_fills_while_cancelled_is_sold_too() {
    let mut a = Account::new(1_000, 0, 0);
    a.start(&[(T0 + 200, 400), (T0 + 3_000, 200)], T0 + 3_500);
    assert_eq!(a.held, 200, "{:?}", a.sends);
    assert_eq!(
        a.sends.iter().map(|s| s.1).collect::<Vec<_>>(),
        [1_400],
        "{:?}",
        a.sends
    );
    // the last 200 come to light by the hands' next poll
    let t = T0 + 4_000;
    let acts = a.l.on(
        t,
        Event::Position {
            coin: Coin(1),
            side: Side::Long,
            qty: 200 * E8,
            stamp_ms: T0,
            asked: ns(t - 8),
        },
    );
    a.take(t, acts);
    a.start(&[], T0 + 9_000);
    assert_eq!(
        (a.held, a.l.bot.lots()),
        (0, 0),
        "{:?} {:?}",
        a.sends,
        a.l.notes
    );
}
