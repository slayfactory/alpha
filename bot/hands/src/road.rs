//! The second road of a close (TK-1129, `hands-under-load.md`): with no order connection to write to, a market sale, the limit
//! at the stop and a cancel of the core's go over REST, by the lane of what rests, ahead of the stops. Their fills and ends come by
//! the account's stream; a refusal comes by the reply. **Tried once**: a sale carried out whose reply was lost must not go again
//! under a second try; with no word the core asks by its own clock.

use alpha_bot::types::{Act, Answer, Kind, Order, OrderId, Said, NS_IN_MS};
use alpha_bot_wire::codes::OVERLOADED;
use alpha_bot_wire::{recover, ClientId};

use crate::link::Maker;
use crate::pulse::Pulse;
use crate::shots;
use crate::{Desk, Tick};

/// A request's key: this bit and the order's number.
pub(crate) const KEY: u32 = 1 << 23;

pub(crate) fn is_key(key: u32) -> bool {
    (KEY..crate::trigger::FIRST).contains(&key)
}

impl<M: Maker, P: Pulse> Desk<M, P> {
    /// `true` = the act left by REST: a close, or the cancel of an order of the core's.
    pub(crate) fn road(&mut self, act: &Act, now: Tick) -> bool {
        // 429 / 418 bind all of REST; the short pause does not hold a close
        if now.mono < self.ban_until {
            return false;
        }
        let run = self.writer.start();
        let (post, id) = match *act {
            Act::Send(Order {
                id,
                coin,
                side,
                kind: kind @ (Kind::Market | Kind::StopLimit),
                px,
                qty,
                ..
            }) => {
                let Some(c) = self.coins.get(coin).copied() else {
                    return false;
                };
                let close = recover::Close {
                    symbol: &c.symbol,
                    side,
                    limit: (kind == Kind::StopLimit).then_some(px),
                    qty,
                    price_places: alpha_bot_wire::num::decimals(c.tick),
                    qty_places: alpha_bot_wire::num::decimals(c.step),
                    id: ClientId::of(run, id),
                };
                self.on_lane(|w, out| recover::close(w, &close, out));
                (true, id)
            }
            Act::Cancel { id, coin, .. } => {
                let Some(c) = self.coins.get(coin).copied() else {
                    return false;
                };
                let client = ClientId::of(run, id);
                self.on_lane(|w, out| recover::cancel_order(w, &c.symbol, client, out));
                (false, id)
            }
            _ => return false,
        };
        if id.0 >= KEY || !self.send_rest(post, KEY | id.0, now) {
            return false;
        }
        if let Act::Send(o) = act {
            self.shot_sent(o, shots::BY_REST);
        }
        self.ledger.acted(act, run);
        self.changed();
        true
    }

    /// The reply to [`Desk::road`]'s request: only a refusal says something the stream will not.
    pub(crate) fn road_answered(&mut self, key: u32, status: u16, code: i32, now: Tick) {
        let stamp_ms = self.exchange_ms(now).max(now.at.div_euclid(NS_IN_MS));
        let said = Said::Rejected { code };
        // 408, -1006, -1007 and a 5xx: it may have been carried out
        let named = (400..500).contains(&status) && status != 408 && !matches!(code, -1006 | -1007);
        if !named && !(status == 503 && code == OVERLOADED) {
            return;
        }
        self.account.news += 1;
        let a = Answer {
            id: OrderId(key & !KEY),
            stamp_ms,
            said,
        };
        self.shot_heard(&a, true);
        self.answer(a);
    }
}
