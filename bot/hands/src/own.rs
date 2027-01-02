//! A lot's own stops on the exchange (`own_stop`, В-410; TK-1129, `mechanics.md`): two conditional orders at the level, sent behind
//! the entry under the core's own order ids. The core counts them as closing orders and decides when one is given up; here is all that
//! is the exchange's: the request by the door of the resting stop ([`crate::stops`], REST, the lane), its words, its cancel, and the
//! stops of a dead run, cancelled as the lists show them.
//!
//! - A stop is «taken» for the core only by the stream's `NEW`; the `POST`'s `200` says nothing.
//! - One not yet touched is cancelled by `DELETE`; a touched one is an order, cancelled like any other.
//! - `-2011` to the `DELETE` = touched, or gone. Said twice, a second apart, with no word of a touch = gone.
//! - A stop goes only behind an entry or coins of its coin and side, and only where the entries' order room is: with none the entry
//!   has gone and the bot sells at the level itself. Nothing is sent while the exchange says to stay away.
//!
//! Each stop's stamps make one line of the record ([`OwnShot`]) when it ends.

use alpha_bot::types::{Act, Answer, Ns, Order, OrderId, OwnStop, Px, Qty, Said, Side, NS_IN_MS};
use alpha_bot_net::clock::now_ns;
use alpha_bot_wire::{recover, AlgoState, ClientId};

use crate::link::Maker;
use crate::pulse::Pulse;
use crate::{Desk, Hands, Tick, Told, BLOCKED};

/// An own stop's request key: this bit and the order's number, beside the countdowns', the time's and the dummies'.
pub(crate) const KEY: u32 = 1 << 29;
/// The key of a dead run's stop: its row among them.
const ORPHAN: u32 = 1 << 28;
/// Stops remembered: an ended one gives its row to a new one.
const ROWS: usize = 256;
const ORPHANS: usize = 64;
/// The entries' room in the exchange's 300 orders in 10 s and 1 200 in a minute ([`alpha_bot_wire::Limits`]).
const ROOM_TEN_S: u32 = 240;
const ROOM_MINUTE: u32 = 960;
/// A dead run's stop whose cancel has no answer is cancelled again after this.
const ORPHAN_AGAIN_NS: Ns = 1_000 * NS_IN_MS;
/// Between the two `-2011` that say a stop is gone.
const GONE_APART_NS: Ns = 1_000 * NS_IN_MS;
const UNKNOWN_ORDER: i32 = -2011;
const NO_SUCH: i32 = -2013;
/// The client id is used: the lane's second try of a `POST` whose first had no answer and was taken.
const TWICE: i32 = -4116;

pub(crate) fn is_key(key: u32) -> bool {
    (KEY..1 << 30).contains(&key)
}

/// One stop's line of the record. The `_ms` are the exchange's stamps, the `_ns` our clock at the send or the hearing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnShot {
    pub coin: u16,
    pub short: bool,
    pub id: u32,
    /// A limit at the level; else a market order.
    pub limit: bool,
    pub level: Px,
    pub qty: Qty,
    pub filled: Qty,
    /// The entry's judged ms.
    pub sig_ms: i64,
    pub sent_ns: Ns,
    /// The exchange's clock less ours.
    pub offset_ns: i64,
    /// The `POST`'s answer, and its code if it was a refusal.
    pub reply_ns: Ns,
    pub code: i32,
    pub new_ms: i64,
    pub new_ns: Ns,
    pub triggered_ms: i64,
    pub triggered_ns: Ns,
    /// The first trade.
    pub match_ms: i64,
    pub fill_ns: Ns,
    /// The first cancel sent, its answer and code.
    pub cancel_ns: Ns,
    pub cancel_reply_ns: Ns,
    pub cancel_code: i32,
    /// `filled`, `canceled`, `rejected`, `expired`, `refused`, `gone`.
    pub status: &'static str,
}

#[derive(Clone, Copy)]
struct Row {
    shot: OwnShot,
    triggered: bool,
    /// It trades no more.
    dead: bool,
    /// The first `-2011` to its cancel; 0 = none.
    missed: Ns,
}

/// A stop of a dead run, or one of this run that the book has ended and a list still shows.
#[derive(Clone, Copy)]
struct Orphan {
    client: ClientId,
    next: Ns,
}

pub(crate) struct Owns {
    /// `None` = the setting is off: nothing is sent.
    kind: Option<OwnStop>,
    rows: Vec<Option<Row>>,
    orphans: [Option<Orphan>; ORPHANS],
    pub(crate) offset_ns: i64,
}

impl Default for Owns {
    fn default() -> Owns {
        Owns {
            kind: None,
            rows: vec![None; ROWS],
            orphans: [None; ORPHANS],
            offset_ns: 0,
        }
    }
}

impl Owns {
    fn at(&self, id: u32) -> Option<usize> {
        let same = |r: &Option<Row>| r.is_some_and(|r| r.shot.id == id);
        self.rows.iter().position(same)
    }

    fn row(&mut self, id: u32) -> Option<&mut Row> {
        let i = self.at(id)?;
        self.rows.get_mut(i)?.as_mut()
    }

    /// An empty row, else the oldest ended one.
    fn free(&self) -> Option<usize> {
        self.rows.iter().position(Option::is_none).or_else(|| {
            let ended = self.rows.iter().enumerate();
            let ended = ended.filter_map(|(i, r)| Some((i, r.filter(|r| r.dead)?.shot.id)));
            ended.min_by_key(|e| e.1).map(|e| e.0)
        })
    }
}

impl<M: Maker, P: Pulse> Desk<M, P> {
    /// An answer about an order, its stop's book kept: what ends it writes its line.
    pub(crate) fn own_answer(&mut self, a: &Answer) {
        let heard = now_ns();
        let Some(r) = self.own.row(a.id.0) else {
            return;
        };
        if r.dead {
            return;
        }
        match a.said {
            Said::Filled { qty, .. } => {
                if r.shot.match_ms == 0 {
                    (r.shot.match_ms, r.shot.fill_ns) = (a.stamp_ms, heard);
                }
                r.shot.filled = r.shot.filled.saturating_add(qty);
                // what trades is an order: its cancel goes by the order road, with or without the word of the touch
                r.triggered = true;
                if r.shot.filled < r.shot.qty {
                    return;
                }
                r.shot.status = "filled";
            }
            Said::State { filled, open, .. } => {
                r.shot.filled = r.shot.filled.max(filled);
                if open {
                    // the exchange knows an order of this name only once the stop is touched
                    r.triggered = true;
                    return;
                }
            }
            Said::Cancelled { .. } => {}
            _ => return,
        }
        if r.shot.status.is_empty() {
            r.shot.status = "canceled";
        }
        self.own_over(a.id.0);
    }

    /// Stop `id` trades no more: its line goes to the record, once.
    fn own_over(&mut self, id: u32) {
        let Some(r) = self.own.row(id).filter(|r| !r.dead) else {
            return;
        };
        r.dead = true;
        let shot = r.shot;
        self.tell(Told::Own(shot));
    }

    /// The stamp of an answer made of a `REST` reply, which carries none.
    fn own_stamp(&self) -> i64 {
        self.last_tick.map_or(0, |t| t.at.div_euclid(NS_IN_MS))
    }

    /// The core hears that stop `id` is over with what it had not sold.
    fn own_gone(&mut self, id: u32, status: &'static str, stamp_ms: i64) {
        let Some(r) = self.own.row(id).filter(|r| !r.dead) else {
            return;
        };
        r.shot.status = status;
        let left = r.shot.qty.saturating_sub(r.shot.filled).max(0);
        self.account.news += 1;
        self.answer(Answer {
            id: OrderId(id),
            stamp_ms,
            said: Said::Cancelled { left },
        });
    }

    /// `ALGO_UPDATE`.
    pub(crate) fn own_heard(&mut self, id: OrderId, state: AlgoState, stamp_ms: i64) {
        let heard = now_ns();
        let Some(r) = self.own.row(id.0).filter(|r| !r.dead) else {
            return;
        };
        let said = match state {
            AlgoState::New if r.shot.new_ms == 0 => {
                (r.shot.new_ms, r.shot.new_ns) = (stamp_ms, heard);
                Said::Accepted
            }
            AlgoState::Triggering | AlgoState::Triggered if !r.triggered => {
                r.triggered = true;
                (r.shot.triggered_ms, r.shot.triggered_ns) = (stamp_ms, heard);
                Said::Triggered
            }
            // once touched, the order it became tells its end
            AlgoState::Canceled if !r.triggered => {
                return self.own_gone(id.0, "canceled", stamp_ms);
            }
            AlgoState::Expired if !r.triggered => {
                return self.own_gone(id.0, "expired", stamp_ms);
            }
            // touched with nothing held, or refused for good
            AlgoState::Rejected => return self.own_gone(id.0, "rejected", stamp_ms),
            _ => return,
        };
        self.account.news += 1;
        self.answer(Answer { id, stamp_ms, said });
    }

    /// The exchange's answer to a stop's `POST` or `DELETE`; `status` 0 = none came, a 5xx says nothing of the order.
    pub(crate) fn own_answered(&mut self, key: u32, post: bool, status: u16, code: i64) {
        let code = i32::try_from(code).unwrap_or(0);
        let gone = matches!(code, UNKNOWN_ORDER | NO_SUCH);
        if key & ORPHAN != 0 {
            let i = (key & !(KEY | ORPHAN)) as usize;
            if let Some(to) = self.own.orphans.get_mut(i) {
                if status == 200 || gone {
                    *to = None;
                }
            }
            return;
        }
        let id = key & !KEY;
        let (heard, stamp_ms, turn) = (now_ns(), self.own_stamp(), self.turn_at);
        let Some(r) = self.own.row(id) else {
            return;
        };
        if post {
            r.shot.reply_ns = heard;
            // 408, -1006, -1007: the exchange may have taken it
            let silent = status == 408 || matches!(code, -1006 | -1007);
            let refused = (400..500).contains(&status) && code != TWICE && !silent;
            if !refused || r.dead {
                return;
            }
            (r.shot.code, r.shot.status) = (code, "refused");
            self.account.news += 1;
            self.answer(Answer {
                id: OrderId(id),
                stamp_ms,
                said: Said::Rejected { code },
            });
            self.own_over(id);
            return;
        }
        if r.shot.cancel_reply_ns == 0 {
            r.shot.cancel_reply_ns = heard;
        }
        r.shot.cancel_code = if status == 200 { 0 } else { code };
        if r.dead {
            return;
        }
        if status == 200 {
            self.own_gone(id, "canceled", stamp_ms);
        } else if gone && !r.triggered {
            if r.missed != 0 && turn - r.missed >= GONE_APART_NS {
                return self.own_gone(id, "gone", stamp_ms);
            }
            if r.missed == 0 {
                r.missed = turn;
            }
            // touched or gone: the core waits for the word of it and asks
            self.account.news += 1;
            self.answer(Answer {
                id: OrderId(id),
                stamp_ms,
                said: Said::Rejected {
                    code: UNKNOWN_ORDER,
                },
            });
        }
    }

    /// An own stop on the exchange's list: one of a dead run, or of an order the book has ended, is cancelled.
    pub(crate) fn own_listed(&mut self, client: ClientId, now: Ns) {
        // the core may have given it up: nobody else would cancel it
        let open = self.ledger.row(OrderId(client.n)).is_some_and(|r| r.open);
        let alive = open
            && client.start == self.writer.start()
            && self.own.row(client.n).is_some_and(|r| !r.dead);
        let known = self.own.orphans.iter().flatten();
        if alive || known.into_iter().any(|o| o.client == client) {
            return;
        }
        if let Some(to) = self.own.orphans.iter_mut().find(|o| o.is_none()) {
            *to = Some(Orphan { client, next: now });
        }
    }

    /// The dead runs' stops, cancelled until the exchange answers.
    pub(crate) fn own_turn(&mut self, now: Tick) {
        if now.mono < self.rest_until {
            return;
        }
        for i in 0..ORPHANS {
            let due = self.own.orphans.get(i).copied().flatten();
            let Some(o) = due.filter(|o| now.mono >= o.next) else {
                continue;
            };
            let Ok(row) = u32::try_from(i) else {
                continue;
            };
            self.on_lane(|w, out| recover::cancel_own_stop(w, o.client, out));
            if self.send_rest(false, KEY | ORPHAN | row, now) {
                if let Some(Some(o)) = self.own.orphans.get_mut(i) {
                    o.next = now.mono + ORPHAN_AGAIN_NS;
                }
            }
        }
    }
}

impl<M: Maker, P: Pulse> Hands<M, P> {
    /// The setting `own_stop`: what the lots' stops become when touched; `None` = off. The core is given the same.
    pub fn own_stop(&mut self, kind: Option<OwnStop>) {
        self.desk.own.kind = kind;
    }

    /// An own stop goes out, behind its entry.
    pub(crate) fn own_send(&mut self, o: &Order, now: Tick) {
        let now_ms = now.at.div_euclid(NS_IN_MS);
        let act = Act::Send(*o);
        if let Err((why, code)) = self.desk.own_place(o, &act, now) {
            self.desk.held_back_why(&act, why);
            self.desk.refuse(&act, now_ms, code);
        }
    }

    /// `true` = the cancel of order `id` was a matter of its stop, not of the order road.
    pub(crate) fn own_cancel(&mut self, act: &Act, id: OrderId, now: Tick) -> bool {
        let d = &mut self.desk;
        let Some(r) = d.own.row(id.0).map(|r| *r) else {
            return false;
        };
        if r.dead {
            // said again: the core has not had it
            let left = r.shot.qty.saturating_sub(r.shot.filled).max(0);
            let stamp_ms = now.at.div_euclid(NS_IN_MS);
            d.tell(Told::Answer(Answer {
                id,
                stamp_ms,
                said: Said::Cancelled { left },
            }));
            return true;
        }
        if r.triggered {
            return false;
        }
        // 429 / 418, or no room for a cancel: the core sends it again
        let now_ms = d.exchange_ms(now);
        if now.mono < d.rest_until || !d.limits.spare(now_ms) {
            return true;
        }
        let client = ClientId::of(d.writer.start(), id);
        d.on_lane(|w, out| recover::cancel_own_stop(w, client, out));
        if d.send_rest(false, KEY | id.0, now) {
            if let Some(r) = d.own.row(id.0) {
                if r.shot.cancel_ns == 0 {
                    r.shot.cancel_ns = now_ns();
                }
            }
            let run = d.writer.start();
            d.ledger.acted(act, run);
            d.changed();
        }
        true
    }

    /// `true` = the question about order `id` is answered by the book: a stop that has ended.
    pub(crate) fn own_ask(&mut self, id: OrderId, now: Tick) -> bool {
        let d = &mut self.desk;
        let Some(r) = d.own.row(id.0).filter(|r| r.dead).map(|r| *r) else {
            return false;
        };
        let (filled, qty) = (r.shot.filled, r.shot.qty);
        d.tell(Told::Answer(Answer {
            id,
            stamp_ms: now.at.div_euclid(NS_IN_MS),
            said: Said::State {
                filled,
                left: qty.saturating_sub(filled).max(0),
                px: 0,
                open: false,
            },
        }));
        true
    }
}

impl<M: Maker, P: Pulse> Desk<M, P> {
    /// `Err` = why it did not go, and the code the core is told.
    fn own_place(&mut self, o: &Order, act: &Act, now: Tick) -> Result<(), (&'static str, i32)> {
        let kind = self.own.kind.ok_or(("own stop is off", BLOCKED))?;
        if !self.ours(o.coin, o.side) {
            return Err(("no entry to cover", BLOCKED));
        }
        let now_ms = self.exchange_ms(now);
        if now.mono < self.rest_until {
            return Err(("the exchange said to wait", -1015));
        }
        if !self.limits.under(now_ms, ROOM_TEN_S, ROOM_MINUTE) {
            return Err(("our order limit", -1015));
        }
        let c = self.coins.get(o.coin).copied();
        let c = c.ok_or(("no contract", BLOCKED))?;
        let free = self.own.free().ok_or(("too many stops", BLOCKED))?;
        let run = self.writer.start();
        let limit = kind == OwnStop::Limit;
        let stop = recover::OwnStop {
            symbol: &c.symbol,
            side: o.side,
            trigger: o.px,
            limit: limit.then_some(o.px),
            qty: o.qty,
            price_places: alpha_bot_wire::num::decimals(c.tick),
            qty_places: alpha_bot_wire::num::decimals(c.step),
            id: ClientId::of(run, o.id),
        };
        self.on_lane(|w, out| recover::own_stop(w, &stop, out));
        let sent_ns = now_ns();
        if !self.send_rest(true, KEY | o.id.0, now) {
            return Err(("lane full", BLOCKED));
        }
        let shot = OwnShot {
            coin: o.coin.0,
            short: o.side == Side::Short,
            id: o.id.0,
            limit,
            level: o.px,
            qty: o.qty,
            sig_ms: o.sig_ms,
            sent_ns,
            offset_ns: self
                .own
                .offset_ns
                .saturating_add(self.skew.ms().saturating_mul(NS_IN_MS)),
            ..OwnShot::default()
        };
        if let Some(to) = self.own.rows.get_mut(free) {
            *to = Some(Row {
                shot,
                triggered: false,
                dead: false,
                missed: 0,
            });
        }
        self.ledger.acted(act, run);
        self.changed();
        // a conditional order counts in the order limits
        self.limits.count_one(now_ms);
        Ok(())
    }
}
