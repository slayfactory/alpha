//! The core with a record beside it: every send, fill and closed piece as a row of `bot/replay`'s table (`live.md`). The dry run
//! and `live` ask the same [`Kept`]; after the start it allocates nothing (the queue of rows is made with its room).

use crate::settings::sizes;
use alpha_bot::coin::Rules;
use alpha_bot::exits::Exit;
use alpha_bot::main_loop::{Bot, Core};
use alpha_bot::size::Risk;
use alpha_bot::types::{
    Act, Coin, Event, Kind, Note, Ns, OrderId, Out, Px, Qty, Said, Side, Timed, Usd, NS_IN_MS,
};
use alpha_bot_hands::rig::Driven;
use std::collections::VecDeque;

/// Orders remembered: far over what lives at once.
const SENT: usize = 1024;
/// Rows that may wait to be written.
const ROOM: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Send,
    Refused,
    Fill,
    Exit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub what: What,
    pub coin: u16,
    pub side: Side,
    pub ms: i64,
    pub px: Px,
    pub qty: Qty,
    /// The entry's blow stamp; 0 = an entry this process did not send.
    pub send_ms: i64,
    pub step: Px,
    pub lot: Qty,
    pub usd: Usd,
    pub flags: &'static str,
}

#[derive(Clone, Copy)]
struct Sent {
    id: OrderId,
    coin: u16,
    side: Side,
    kind: Kind,
    send_ms: i64,
    px: Px,
    qty: Qty,
    /// Of an entry: the coins written as filled.
    filled: Qty,
    how: &'static str,
}

#[derive(Clone, Copy, Default)]
struct Meta {
    rules: Rules,
    old: bool,
}

struct Rows {
    sent: Box<[Option<Sent>]>,
    next: usize,
    meta: Box<[Meta]>,
    out: VecDeque<Row>,
    /// Rows the queue had no room for.
    lost: u64,
}

impl Rows {
    fn find(&mut self, id: OrderId) -> Option<&mut Sent> {
        self.sent.iter_mut().flatten().find(|s| s.id == id)
    }

    /// The newest entry of a coin and side.
    fn entry_of(&self, coin: u16, side: Side) -> Option<Sent> {
        (1..=SENT)
            .filter_map(|back| self.sent.get((self.next + SENT - back) % SENT).copied()?)
            .find(|s| s.kind == Kind::Entry && s.coin == coin && s.side == side)
    }

    #[allow(clippy::too_many_arguments, reason = "one row's own fields")]
    fn row(
        &mut self,
        what: What,
        coin: u16,
        side: Side,
        ms: i64,
        px: Px,
        qty: Qty,
        send_ms: i64,
        usd: Usd,
        flags: &'static str,
    ) {
        if self.out.len() >= ROOM {
            self.lost += 1;
            return;
        }
        let meta = self
            .meta
            .get(usize::from(coin))
            .copied()
            .unwrap_or_default();
        self.out.push_back(Row {
            what,
            coin,
            side,
            ms,
            px,
            qty,
            send_ms,
            step: meta.rules.step80,
            lot: meta.rules.lot,
            usd,
            flags,
        });
    }

    fn sent(&mut self, bot: &Bot, out: &Out) {
        for act in out.acts() {
            let Act::Send(o) = *act else {
                continue;
            };
            let coin = o.coin.0;
            let send_ms = match o.kind {
                Kind::Entry => o.sig_ms,
                _ => self.entry_of(coin, o.side).map_or(0, |e| e.send_ms),
            };
            let how = match o.kind {
                Kind::Entry => "",
                Kind::Take => "take",
                Kind::StopLimit => "limit",
                Kind::Market if send_ms == 0 => "market restart",
                Kind::Market => match bot.closing(o.coin, o.side) {
                    Some(Exit::Colour) => "market colour",
                    Some(Exit::Silence) => "market silence",
                    Some(Exit::Stop) | None => "market stop",
                },
            };
            if let Some(slot) = self.sent.get_mut(self.next) {
                *slot = Some(Sent {
                    id: o.id,
                    coin,
                    side: o.side,
                    kind: o.kind,
                    send_ms,
                    px: o.px,
                    qty: o.qty,
                    filled: 0,
                    how,
                });
            }
            self.next = (self.next + 1) % SENT;
            if o.kind == Kind::Entry {
                let old = self.meta.get(usize::from(coin)).is_some_and(|m| m.old);
                let flags = if old { "oldstep" } else { "" };
                self.row(
                    What::Send,
                    coin,
                    o.side,
                    o.sig_ms,
                    o.px,
                    o.qty,
                    send_ms,
                    0,
                    flags,
                );
            }
        }
    }

    /// What the exchange said of an entry: its fills and its refusal. A closed piece comes with the core's note.
    fn heard(&mut self, id: OrderId, ms: i64, said: Said) {
        let Some(s) = self.find(id) else {
            return;
        };
        if s.kind != Kind::Entry {
            return;
        }
        let (what, px, qty) = match said {
            Said::Refused => (What::Refused, s.px, s.qty),
            Said::Filled { px, qty, .. } => {
                s.filled = s.filled.saturating_add(qty);
                (What::Fill, px, qty)
            }
            // coins learned of by a question alone, at the average of all of them
            Said::State { filled, px, .. } if filled > s.filled => {
                let more = filled - s.filled;
                s.filled = filled;
                (What::Fill, px, more)
            }
            _ => return,
        };
        let s = *s;
        self.row(what, s.coin, s.side, ms, px, qty, s.send_ms, 0, "");
    }

    fn see(&mut self, bot: &Bot, t: Timed, out: &Out) {
        let mut ms = t.at.div_euclid(NS_IN_MS);
        if let Event::Answer(a) = t.ev {
            ms = a.stamp_ms;
            self.heard(a.id, a.stamp_ms, a.said);
        } else if let Event::Position { stamp_ms, .. } = t.ev {
            ms = stamp_ms;
        }
        // before the closes: an exit may be sent and filled by one event
        self.sent(bot, out);
        for note in out.notes() {
            let Note::Closed {
                entry,
                exit,
                qty,
                px,
                usd,
            } = *note
            else {
                continue;
            };
            let Some(x) = self.find(exit).map(|x| *x) else {
                continue;
            };
            let send_ms = self.find(entry).map_or(0, |e| e.send_ms);
            let flags = if send_ms == 0 && x.kind == Kind::Market {
                "market restart"
            } else {
                x.how
            };
            self.row(What::Exit, x.coin, x.side, ms, px, qty, send_ms, usd, flags);
        }
    }
}

/// The core and the record of what it did.
pub struct Kept {
    pub bot: Bot,
    rows: Rows,
}

impl Kept {
    /// `coins` = the room of the bot's table.
    pub fn new(bot: Bot, coins: usize) -> Kept {
        Kept {
            bot,
            rows: Rows {
                sent: vec![None; SENT].into_boxed_slice(),
                next: 0,
                meta: vec![Meta::default(); coins].into_boxed_slice(),
                out: VecDeque::with_capacity(ROOM),
                lost: 0,
            },
        }
    }

    /// `old` = the step of the day before yesterday stands (yesterday's is not out).
    pub fn set_rules(&mut self, coin: Coin, rules: Rules, old: bool) {
        self.bot.set_rules(coin, rules);
        if let Some(m) = self.rows.meta.get_mut(usize::from(coin.0)) {
            *m = Meta { rules, old };
        }
    }

    pub fn row(&mut self) -> Option<Row> {
        self.rows.out.pop_front()
    }
}

/// A bot with the sizes of a settings file, for the tests and `main`.
pub fn bot(order_usd: i64, max_out_usd: i64, coins: usize) -> Bot {
    let set = alpha_bot::main_loop::Settings {
        size: sizes(order_usd, max_out_usd),
        ..Default::default()
    };
    Bot::new(set, &vec![Rules::default(); coins])
}

impl Core for Kept {
    fn on(&mut self, t: Timed, out: &mut Out) {
        self.bot.on(&t, out);
        self.rows.see(&self.bot, t, out);
    }

    fn deadline(&self) -> Option<Ns> {
        self.bot.deadline()
    }

    fn hole(&mut self, coin: Coin, at: Ns) {
        self.bot.hole(coin, at);
    }
}

impl Driven for Kept {
    fn risk(&self) -> Risk {
        self.bot.risk()
    }

    fn set_risk(&mut self, risk: Risk) {
        self.bot.set_risk(risk);
    }

    fn set_last_id(&mut self, last: u32) {
        self.bot.set_last_id(last);
    }
}
