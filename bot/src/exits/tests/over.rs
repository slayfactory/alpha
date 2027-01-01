//! The wait for the account's word after a close refused as over the position (-2022): it ends by itself.

use super::super::*;
use crate::size::stop_share;
use crate::types::{Coin, E8};

const T0: i64 = 1_798_479_773_197;
const OURS: Px = 100_050_000;
const LOW: Px = 98_000_000;

fn ns(ms: i64) -> Ns {
    ms * NS_IN_MS
}

/// A long of 1 000 coins, on the clock of ms from the entry's send.
struct B {
    lot: Lot,
    ids: Ids,
    out: Out,
    /// When each alarm of words that differ was raised.
    words: Vec<i64>,
    now: i64,
}

impl B {
    fn new() -> B {
        let rules = Rules::new(1_000, E8, 5 * E8, true, false, Some(1_000));
        let plan = Plan {
            coin: Coin(1),
            side: Side::Long,
            px: OURS,
            qty: 1_000 * E8,
            stop: stop_share(106_000_000, 100_000_000),
            rules,
            takes: false,
            sig_ms: T0,
        };
        let (mut ids, mut out) = (Ids::default(), Out::default());
        let colour = Colour::new(Side::Long, i64::MAX);
        let lot = Lot::send(plan, colour, &mut ids, &mut out);
        out.clear();
        B {
            lot,
            ids,
            out,
            words: Vec::new(),
            now: 0,
        }
    }

    fn got(&mut self) -> Vec<Act> {
        for n in self.out.notes() {
            if let Note::Alarm { what, .. } = n {
                if matches!(what, Alarm::Extra { .. } | Alarm::Missing { .. }) {
                    self.words.push(self.now);
                }
            }
        }
        let acts = self.out.acts().copied().collect();
        self.out.clear();
        acts
    }

    fn say(&mut self, id: u32, at: i64, said: Said) -> Vec<Act> {
        self.now = at;
        let answer = Answer {
            id: OrderId(id),
            stamp_ms: T0 + at - 2,
            said,
        };
        self.lot
            .on_answer(&answer, ns(T0 + at), &mut self.ids, &mut self.out);
        self.got()
    }

    fn fill(&mut self, id: u32, at: i64, coins: i64) -> Vec<Act> {
        let said = Said::Filled {
            px: if id == 1 { OURS } else { LOW },
            qty: coins * E8,
            maker: true,
        };
        self.say(id, at, said)
    }

    /// The account's word; `asked` 0 = the stream's.
    fn word(&mut self, at: i64, asked: i64, coins: i64) -> Vec<Act> {
        self.now = at;
        let asked = if asked == 0 { 0 } else { ns(T0 + asked) };
        self.lot.on_position(
            coins * E8,
            T0 + at - 2,
            asked,
            ns(T0 + at),
            &mut self.ids,
            &mut self.out,
        );
        self.got()
    }

    fn low(&mut self, at: i64) -> Vec<Act> {
        self.now = at;
        let print = Print {
            coin: Coin(1),
            px: LOW,
            qty: E8,
            t_ms: T0 + at,
            id: 0,
            taker_buy: false,
        };
        self.lot
            .on_print(&print, ns(T0 + at), &mut self.ids, &mut self.out);
        self.got()
    }

    fn clock(&mut self, at: i64) -> Vec<Act> {
        self.now = at;
        if self.lot.deadline().is_some_and(|d| d <= ns(T0 + at)) {
            self.lot.on_clock(ns(T0 + at), &mut self.ids, &mut self.out);
        }
        self.got()
    }
}

fn sends(acts: &[Act]) -> Vec<(u32, i64)> {
    acts.iter()
        .filter_map(|a| match a {
            Act::Send(o) => Some((o.id.0, o.qty / E8)),
            _ => None,
        })
        .collect()
}

/// The market close at the stop has no news for 3 s and goes again; the first had sold 10, so the second is refused as over the
/// position, and a word of the stream older than that comes last. No list answers until `mute`. Returns ms from the refusal to the
/// close that sells the 990 left, and when a man was told of the words.
fn race(mute: i64) -> (i64, Vec<i64>) {
    let mut b = B::new();
    b.say(1, 4, Said::Accepted);
    b.fill(1, 10, 1_000);
    let limit = sends(&b.low(100))[0].0;
    b.say(limit, 104, Said::Accepted);
    let mut t = 105;
    while !b.clock(t).iter().any(|a| matches!(a, Act::Cancel { .. })) {
        t += 1;
    }
    let left = Said::Cancelled { left: 1_000 * E8 };
    let first = sends(&b.say(limit, t + 4, left))[0].0;
    let again = loop {
        t += 1;
        assert!(t < 30_000, "no second close");
        let mut acts = b.clock(t);
        for a in acts.clone() {
            if let Act::Ask { id, .. } = a {
                acts.extend(b.say(id.0, t, Said::Rejected { code: -1003 }));
            }
        }
        if let Some(s) = sends(&acts).first() {
            break s.0;
        }
    };
    let from = t;
    b.fill(first, t + 3, 10);
    b.say(first, t + 3, Said::Cancelled { left: 990 * E8 });
    b.say(again, t + 4, Said::Rejected { code: -2022 });
    b.word(t + 6, 0, 995);
    let mut sold_at = None;
    for t in t + 7..t + mute + 5_000 {
        let mut acts = b.clock(t);
        if t > from + mute && acts.iter().any(|a| matches!(a, Act::AskPosition { .. })) {
            let held = if sold_at.is_some() { 0 } else { 990 };
            acts.extend(b.word(t, t - 1, held));
        }
        for (id, qty) in sends(&acts) {
            if sold_at.is_none() && qty <= 990 {
                sold_at = Some(t);
                b.fill(id, t, qty);
            }
        }
    }
    let sold = sold_at.expect("never sold");
    (sold - (from + 4), b.words)
}

#[test]
fn a_failing_list_holds_a_close_2_s_at_most() {
    for mute in [1_000, 10_000, 60_000, 600_000] {
        let (ms, _) = race(mute);
        assert!(ms <= 2_100, "lists fail {mute} ms: sold after {ms}");
    }
    // a man is told again while the words go on differing
    let (_, told) = race(200_000);
    assert!(told.len() >= 3, "{told:?}");
}
