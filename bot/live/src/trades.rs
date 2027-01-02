//! The core with a record beside it: every send, fill and closed piece as a row of `bot/replay`'s table (`live.md`). The dry run
//! and `live` ask the same [`Kept`]; after the start it allocates nothing (the queue of rows is made with its room).

use alpha_bot::coin::Rules;
use alpha_bot::exits::Exit;
use alpha_bot::main_loop::{Bot, Core};
use alpha_bot::size::Risk;
use alpha_bot::types::{
    Act, Coin, Event, Kind, Note, Ns, OrderId, Out, Px, Qty, Said, Side, Timed, Usd, E8, NS_IN_MS,
};
use alpha_bot_hands::rig::Driven;
use alpha_bot_hands::trigger::Fall;
use alpha_bot_hands::Sold;
use alpha_bot_wire::say;
use std::collections::VecDeque;

/// The exchange's fees, in millionths (`bot/src/exits.rs`).
const MAKER_PPM: i128 = 140;
const TAKER_PPM: i128 = 350;
/// Orders remembered: far over what lives at once.
const SENT: usize = 1024;
/// Entries sent whose arrival is not yet past.
const FRESH: usize = 16;
/// An order is on the exchange 0.6 ms after its blow; stamps are whole ms: a print of the blow's or the next one is before it.
const ARRIVES_MS: i64 = 1;
/// Rows that may wait to be written.
const ROOM: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Send,
    Refused,
    Fill,
    Exit,
    /// The order did not go out: `flags` = why.
    Held,
    /// The order is over with coins not filled.
    Unfilled,
    /// Coins closed by no order of the core's: `flags` = `guard` or `stop` (a start adds `bot`).
    Sold,
    /// Dry: the price had passed the entry sent before it could reach the exchange, which would have refused it. A mark only.
    Would,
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
    /// The order of the row; 0 = none.
    pub id: u32,
    /// The exchange's code of a refusal.
    pub code: i32,
}

/// How many orders the core has given and how many have their last row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub acts: u64,
    pub ends: u64,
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
    /// The coins written as filled (an entry) or as closed (a close).
    filled: Qty,
    how: &'static str,
    /// Why the hands held it back; empty = they did not.
    why: &'static str,
    /// It has its last row.
    done: bool,
    /// The $ result by the price the hands say its fills had, and what of it the brake has.
    realized: Usd,
    taken: Usd,
}

#[derive(Clone, Copy, Default)]
struct Meta {
    rules: Rules,
    old: bool,
    /// Dry: the latest print (stamp, price), and the latest of an earlier millisecond.
    last: (i64, Px),
    before: (i64, Px),
}

struct Rows {
    sent: Box<[Option<Sent>]>,
    next: usize,
    meta: Box<[Meta]>,
    out: VecDeque<Row>,
    /// Rows the queue had no room for, and how many of them have been told.
    lost: u64,
    told: u64,
    tally: Tally,
    /// Dry only: the entries just sent.
    fresh: Option<[Option<(Sent, Px)>; FRESH]>,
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
        (id, code): (u32, i32),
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
            id,
            code,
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
                Kind::OwnStop => "own stop",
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
                    why: "",
                    done: false,
                    realized: 0,
                    taken: 0,
                });
                self.tally.acts += 1;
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
                    (o.id.0, 0),
                );
                let met = self.met(coin, send_ms.saturating_add(ARRIVES_MS));
                let found = self.sent.iter().flatten().find(|s| s.id == o.id);
                let sent = found.map(|s| (*s, met));
                if let Some(free) = self
                    .fresh
                    .as_mut()
                    .and_then(|f| f.iter_mut().find(|s| s.is_none()))
                {
                    *free = sent;
                }
            }
        }
    }

    /// A fill of an entry: a row of its own. A close's coins come with the core's notes.
    fn filled(&mut self, id: OrderId, ms: i64, said: Said) {
        let Some(s) = self.find(id) else {
            return;
        };
        if s.kind != Kind::Entry {
            return;
        }
        let (px, qty) = match said {
            Said::Filled { px, qty, .. } => {
                s.filled = s.filled.saturating_add(qty);
                (px, qty)
            }
            // coins learned of by a question alone, at the average of all of them
            Said::State { filled, px, .. } if filled > s.filled => {
                let more = filled - s.filled;
                s.filled = filled;
                (px, more)
            }
            _ => return,
        };
        let s = *s;
        let tag = (s.id.0, 0);
        self.row(
            What::Fill,
            s.coin,
            s.side,
            ms,
            px,
            qty,
            s.send_ms,
            0,
            "",
            tag,
        );
    }

    /// Filled whole: the fill or exit rows are its last word.
    fn whole(&mut self, id: OrderId) {
        let Some(s) = self.find(id) else {
            return;
        };
        if !s.done && s.filled >= s.qty {
            s.done = true;
            self.tally.ends += 1;
        }
    }

    /// Every order the core holds dead that has no last row gets it: held back, refused, or not filled.
    fn ended(&mut self, bot: &Bot, ms: i64, answer: Option<(OrderId, Said)>) {
        for i in 0..SENT {
            let Some(Some(s)) = self.sent.get(i).copied() else {
                continue;
            };
            if s.done || !bot.dead(s.id) {
                continue;
            }
            let said = answer.filter(|a| a.0 == s.id).map(|a| a.1);
            let (what, code) = match said {
                _ if !s.why.is_empty() => (What::Held, 0),
                // post-only that would have traded: no code, as the replay writes it
                Some(Said::Refused) => (What::Refused, 0),
                Some(Said::Rejected { code }) => (What::Refused, code),
                _ => (What::Unfilled, 0),
            };
            if let Some(Some(s)) = self.sent.get_mut(i) {
                s.done = true;
            }
            self.tally.ends += 1;
            let left = s.qty.saturating_sub(s.filled).max(0);
            let flags = match what {
                What::Held => s.why,
                _ => s.how,
            };
            let tag = (s.id.0, code);
            self.row(
                what, s.coin, s.side, ms, s.px, left, s.send_ms, 0, flags, tag,
            );
        }
    }

    /// Dry: the price an entry would have met, from what was heard of its coin when it was sent.
    fn met(&self, coin: u16, arrival_ms: i64) -> Px {
        let m = self
            .meta
            .get(usize::from(coin))
            .copied()
            .unwrap_or_default();
        if m.last.0 <= arrival_ms {
            m.last.1
        } else {
            m.before.1
        }
    }

    /// Dry: a print moves the price the entries just sent would meet; one stamped after their arrival decides them.
    fn passed(&mut self, coin: u16, px: Px, t_ms: i64) {
        for i in 0..FRESH {
            let Some(Some((s, met))) = self.fresh.as_ref().and_then(|f| f.get(i)).copied() else {
                continue;
            };
            if s.coin != coin {
                continue;
            }
            let late = t_ms > s.send_ms.saturating_add(ARRIVES_MS);
            if let Some(to) = self.fresh.as_mut().and_then(|f| f.get_mut(i)) {
                *to = (!late).then_some((s, px));
            }
            let beyond = match s.side {
                Side::Long => met != 0 && met < s.px,
                Side::Short => met > s.px,
            };
            if late && beyond {
                let tag = (s.id.0, 0);
                let flags = "would be refused";
                self.row(
                    What::Would,
                    coin,
                    s.side,
                    t_ms,
                    s.px,
                    s.qty,
                    s.send_ms,
                    0,
                    flags,
                    tag,
                );
            }
        }
    }

    fn see(&mut self, bot: &mut Bot, t: Timed, out: &Out) {
        let mut ms = t.at.div_euclid(NS_IN_MS);
        let mut answer = None;
        if let Event::Answer(a) = t.ev {
            ms = a.stamp_ms;
            answer = Some((a.id, a.said));
            self.filled(a.id, a.stamp_ms, a.said);
        } else if let Event::Position { stamp_ms, .. } = t.ev {
            ms = stamp_ms;
        }
        if let Event::Print(p) = t.ev {
            if let Some(m) = self.meta.get_mut(usize::from(p.coin.0)) {
                if p.t_ms > m.last.0 {
                    m.before = m.last;
                }
                m.last = (p.t_ms, p.px);
            }
        }
        // before the closes: an exit may be sent and filled by one event
        self.sent(bot, out);
        if let Event::Print(p) = t.ev {
            self.passed(p.coin.0, p.px, p.t_ms);
        }
        for note in out.notes() {
            let Note::Closed {
                entry,
                exit,
                qty,
                px,
                mut usd,
            } = *note
            else {
                continue;
            };
            let send_ms = self.find(entry).map_or(0, |e| e.send_ms);
            let Some(x) = self.find(exit) else {
                continue;
            };
            x.filled = x.filled.saturating_add(qty);
            let restart = send_ms == 0 && x.kind == Kind::Market;
            if restart {
                // the core had no price for what a restart found: its result is the account's
                let more = x.realized.saturating_sub(x.taken);
                x.taken = x.realized;
                usd = usd.saturating_add(more);
                bot.brake_takes(more);
            }
            let x = *x;
            let flags = if restart { "market restart" } else { x.how };
            let tag = (exit.0, 0);
            self.row(
                What::Exit,
                x.coin,
                x.side,
                ms,
                px,
                qty,
                send_ms,
                usd,
                flags,
                tag,
            );
            self.whole(exit);
        }
        if let Some((id, _)) = answer {
            self.whole(id);
        }
        // a print ends no order
        if !matches!(t.ev, Event::Print(_)) && self.tally.ends < self.tally.acts {
            self.ended(bot, ms, answer);
        }
    }

    /// Coins sold by the resting stop or the safety program: a row, and its result to the brake.
    fn beside(&mut self, bot: &mut Bot, sold: &Sold) {
        let coins = |px: Px, qty: Qty| {
            let usd = i128::from(px) * i128::from(qty) / i128::from(E8);
            i64::try_from(usd).unwrap_or(0)
        };
        let out = coins(sold.px, sold.qty);
        let paid = out.saturating_sub(sold.usd.saturating_mul(sold.side.sign()));
        let fees = (i128::from(out) * TAKER_PPM + i128::from(paid) * MAKER_PPM) / 1_000_000;
        let usd = sold.usd.saturating_sub(i64::try_from(fees).unwrap_or(0));
        bot.brake_takes(usd);
        let coin = sold.coin.0;
        let send_ms = self.entry_of(coin, sold.side).map_or(0, |e| e.send_ms);
        let flags = if sold.guard { "guard" } else { "stop" };
        let (ms, px, qty) = (sold.stamp_ms, sold.px, sold.qty);
        self.row(
            What::Sold,
            coin,
            sold.side,
            ms,
            px,
            qty,
            send_ms,
            usd,
            flags,
            (0, 0),
        );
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
                told: 0,
                tally: Tally::default(),
                fresh: None,
            },
        }
    }

    /// `old` = the step of the day before yesterday stands (yesterday's is not out).
    pub fn set_rules(&mut self, coin: Coin, rules: Rules, old: bool) {
        self.bot.set_rules(coin, rules);
        if let Some(m) = self.rows.meta.get_mut(usize::from(coin.0)) {
            (m.rules, m.old) = (rules, old);
        }
    }

    pub fn row(&mut self) -> Option<Row> {
        let next = self.rows.out.pop_front();
        // said once the queue has been emptied, and again if more are lost
        let rows = &mut self.rows;
        if next.is_none() && rows.lost > rows.told {
            let n = rows.lost - rows.told;
            say!("ALARM: {n} rows of the record lost: their queue of {ROOM} was full");
            rows.told = rows.lost;
        }
        next
    }

    /// Dry: mark the entries the price had passed on their arrival.
    pub fn mark_passed(&mut self) {
        self.rows.fresh = Some([None; FRESH]);
    }

    /// Orders the core gave, and those of them with their last row.
    pub fn tally(&self) -> Tally {
        self.rows.tally
    }

    /// A row made before the run's first event: what a start found sold.
    pub fn put(&mut self, row: Row) {
        self.rows.out.push_back(row);
    }
}

impl Core for Kept {
    fn on(&mut self, t: Timed, out: &mut Out) {
        self.bot.on(&t, out);
        self.rows.see(&mut self.bot, t, out);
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

    fn dead(&self, id: OrderId) -> bool {
        self.bot.dead(id)
    }

    fn dummy_view(&self, coin: Coin) -> Result<(Px, Usd), &'static str> {
        self.bot.dummy_view(coin)
    }

    fn trigger_view(&self, coin: Coin) -> Option<Fall> {
        self.bot.trigger_view(coin)
    }

    fn held_back(&mut self, id: OrderId, why: &'static str) {
        if let Some(s) = self.rows.find(id) {
            s.why = why;
        }
    }

    fn realized(&mut self, id: OrderId, usd: Usd) {
        if let Some(s) = self.rows.find(id) {
            s.realized = usd;
        }
    }

    fn sold(&mut self, sold: Sold) {
        self.rows.beside(&mut self.bot, &sold);
    }
}
