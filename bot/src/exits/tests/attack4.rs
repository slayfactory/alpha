//! The fourth verifier reading's two small faults (G2, G4), from his tapes.

use crate::bars::Colour;
use crate::coin::Rules;
use crate::exits::{Ids, Lot, Plan};
use crate::size::stop_share;
use crate::types::*;

const T0: i64 = 1_798_479_773_197;
const Q: Qty = 1_000 * E8;
const OURS: Px = 100_050_000;
const LOW: Px = 98_000_000;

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
    /// The account's word heard at `at`, its question written at `asked`; 0 = the stream's.
    fn word(&mut self, at: i64, asked: i64, coins: i64) -> Vec<Act> {
        self.lot.on_position(
            coins * E8,
            at - 4,
            ns(asked),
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

/// Who answers what. Times are ms from T0; `held` = what the exchange holds.
struct X {
    held: i64,
    wire: Vec<(i64, W)>,

    sends: Vec<(i64, Kind, i64)>,
    asked_orders: Vec<i64>,
    asked_account: Vec<i64>,
}
#[derive(Clone, Copy)]
enum W {
    Say(u32, i64, Said),
    Word(i64, i64),
}
impl X {
    fn new(held: i64) -> X {
        X {
            held,
            wire: Vec::new(),
            sends: Vec::new(),
            asked_orders: Vec::new(),
            asked_account: Vec::new(),
        }
    }
    /// Runs lot and exchange to `until`; `f` is asked for every act: what to put on the wire.
    fn run(
        &mut self,
        b: &mut B,
        first: Vec<Act>,
        from: i64,
        until: i64,
        mut f: impl FnMut(&mut X, i64, Act),
    ) {
        let (mut t, mut acts) = (from, first);
        for _ in 0..200_000 {
            for a in std::mem::take(&mut acts) {
                match a {
                    Act::Send(o) => self.sends.push((t, o.kind, o.qty / E8)),
                    Act::Ask { .. } => self.asked_orders.push(t),
                    Act::AskPosition { .. } => self.asked_account.push(t),
                    Act::Cancel { .. } => {}
                }
                f(self, t, a);
            }
            let d = b.lot.deadline().map_or(i64::MAX, |d| d / NS_IN_MS - T0);
            self.wire.sort_by_key(|w| w.0);
            let n = self.wire.first().map_or(i64::MAX, |w| w.0);
            if d.min(n) > until {
                return;
            }
            if n <= d {
                t = n.max(t);
                acts = match self.wire.remove(0).1 {
                    W::Say(id, s, w) => b.say(id, T0 + t, T0 + s, w),
                    W::Word(asked, c) => b.word(T0 + t, if asked == 0 { 0 } else { T0 + asked }, c),
                };
            } else {
                t = d.max(t);
                b.lot.on_clock(ns(T0 + t), &mut b.ids, &mut b.out);
                acts = b.got();
            }
        }
        panic!("no end of steps");
    }
}
fn opened() -> B {
    let mut b = B::new();
    b.lived();
    b.fill(1, T0 + 14, T0 + 10, OURS, 1_000);
    b
}

/// Q1. A close ends as `Cancelled { left: 200 }`; its fill messages and every later question about orders are lost for `mute` ms; the
/// account answers honestly. When does the lot end?
fn q1(mute: i64, code: Option<i32>) -> (Option<i64>, X, Vec<String>, i64) {
    let mut b = opened();
    b.lot.flatten(ns(T0 + 100), &mut b.ids, &mut b.out);
    let a = b.got();
    let mut x = X::new(1_000);
    let mut end = None;
    let mut told: Vec<(u32, i64, i64)> = Vec::new();
    let mut until = 1_000;
    let mut first = a;
    let mut from = 100;
    while until <= 300_000 {
        x.run(
            &mut b,
            std::mem::take(&mut first),
            from,
            until,
            |x, t, a| match a {
                Act::Send(o) => {
                    let c = o.qty / E8;
                    if c > x.held {
                        x.wire
                            .push((t + 8, W::Say(o.id.0, t + 4, Said::Rejected { code: -2022 })));
                        return;
                    }
                    let f = if o.id.0 == 2 { 800 } else { c };
                    x.held -= f;
                    told.push((o.id.0, c, f));
                    x.wire.push((
                        t + 8,
                        W::Say(o.id.0, t + 4, Said::Cancelled { left: (c - f) * E8 }),
                    ));
                    if o.id.0 != 2 {
                        x.wire.push((
                            t + 8,
                            W::Say(
                                o.id.0,
                                t + 4,
                                Said::Filled {
                                    px: OURS,
                                    qty: f * E8,
                                    maker: false,
                                },
                            ),
                        ));
                    }
                }
                Act::Ask { id, .. } => {
                    if t < mute {
                        if let Some(code) = code {
                            x.wire
                                .push((t + 8, W::Say(id.0, t + 4, Said::Rejected { code })));
                        }
                        return;
                    }
                    let said =
                        told.iter()
                            .find(|x| x.0 == id.0)
                            .map_or(Said::Unknown, |&(_, q, f)| Said::State {
                                filled: f * E8,
                                left: (q - f) * E8,
                                px: OURS,
                                open: false,
                            });
                    x.wire.push((t + 8, W::Say(id.0, t + 4, said)));
                }
                Act::AskPosition { .. } => {
                    let h = x.held;
                    x.wire.push((t + 8, W::Word(t, h)));
                }
                Act::Cancel { id, .. } => x
                    .wire
                    .push((t + 8, W::Say(id.0, t + 4, Said::Rejected { code: -2011 }))),
            },
        );
        if b.lot.done() && end.is_none() {
            end = Some(until);
            break;
        }
        from = until;
        until += 1_000;
    }
    (end, x, b.alarms.clone(), b.lot.held_usd() / E8)
}
#[test]
fn q1_a_cancelled_total_whose_price_never_comes() {
    for (mute, code, name) in [
        (0, None, "the State answers"),
        (30_000, None, "questions silent for 30 s"),
        (30_000, Some(-1003), "questions refused for 30 s"),
        (i64::MAX, None, "silent for ever"),
        (i64::MAX, Some(-1003), "refused for ever"),
    ] {
        let (end, x, alarms, room) = q1(mute, code);
        assert_eq!(x.held, 0, "{name}");
        // a lot that never ends tells a man again every minute
        if mute == i64::MAX {
            assert!(alarms.len() >= 4 && room > 0, "{name}: {alarms:?}");
        }
        if mute < 100_000 {
            assert!(end.is_some_and(|e| e < mute + 5_000));
        }
    }
}

/// Q7. A dead entry's fill comes late: coins with a stop at once; and one that stands after all is cancelled.
#[test]
fn q7_a_dead_entrys_coins_have_a_stop() {
    let mut quiet = Vec::new();
    for how in 0..4 {
        let mut b = B::new();
        let mut t = T0;
        for _ in 0..60 {
            let Some(d) = b.lot.deadline() else { break };
            t = d / NS_IN_MS;
            b.lot.on_clock(d, &mut b.ids, &mut b.out);
            for x in b.got() {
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
        assert!(b.lot.done());
        let a = match how {
            0 => b.fill(1, t + 50, t + 46, OURS, 600),
            1 => b.say(1, t + 50, t + 46, Said::Cancelled { left: 400 * E8 }),
            2 => b.say(1, t + 50, t + 46, state(600, false)),
            _ => b.say(1, t + 50, t + 46, state(600, true)),
        };
        let cancels = a.iter().filter(|a| matches!(a, Act::Cancel { .. })).count();
        let more = b.run(t + 1_300);
        let cancels = cancels
            + more
                .iter()
                .filter(|a| matches!(a, Act::Cancel { .. }))
                .count();
        let s = b.print(t + 1_400, LOW);
        if b.alarms.is_empty() {
            quiet.push(how);
        }
        assert!(b.open() == 600 && kinds(&s).iter().map(|k| k.1).sum::<i64>() >= 600);
        if how == 0 || how == 3 {
            assert!(cancels > 0, "it may stand and is not cancelled");
        }
    }
    assert!(
        quiet.is_empty(),
        "coins of a dead entry come back and nobody is told: {quiet:?} (2 = State, over)"
    );
}
fn state(filled: i64, open: bool) -> Said {
    Said::State {
        filled: filled * E8,
        left: Q - filled * E8,
        px: OURS,
        open,
    }
}
