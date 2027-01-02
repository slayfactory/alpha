//! One line of `orders-DATE.tsv` for each real order (the entry, the take, our own sale): the road it took, in the exchange's
//! stamps and our clock (TK-1129, `hands-under-load.md`). Filled from what is heard anyway; the deciding thread only copies.
//! A row is told twice: at the send (`reply_ns` = 0 and `fill_ns` = 0, the disk counts the coin's prints) and when the reply and
//! the first fill are both known, or the order ends without one. A row pushed out by later ones is told as it stands.

use alpha_bot::types::{Answer, Kind, Order, Said, NS_IN_MS};
use alpha_bot_net::clock::now_ns;

use crate::link::Maker;
use crate::pulse::Pulse;
use crate::{Desk, Told};

const ROWS: usize = 64;

/// `conn` = the order connection's seat, or [`BY_REST`].
pub const BY_REST: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OrderShot {
    pub coin: u16,
    pub short: bool,
    pub id: u32,
    pub kind: Kind,
    /// The signal's ms.
    pub sig_ms: i64,
    pub sent_ns: i64,
    /// The exchange's clock less ours.
    pub offset_ns: i64,
    /// The exchange's stamp of the order in the reply to its placing, and our clock as the reply was heard.
    pub order_ms: i64,
    pub reply_ns: i64,
    /// A refusal's code.
    pub code: i32,
    /// The first trade.
    pub fill_ms: i64,
    pub fill_ns: i64,
    pub conn: u8,
    /// Told at the send: nothing is known of it yet.
    pub sent: bool,
}

pub(crate) struct Shots {
    /// On the heap: inline they would weigh the hands down by 5 KB of every stack they cross.
    rows: Box<[Option<OrderShot>]>,
    next: usize,
}

impl Default for Shots {
    fn default() -> Shots {
        Shots {
            rows: vec![None; ROWS].into_boxed_slice(),
            next: 0,
        }
    }
}

impl<M: Maker, P: Pulse> Desk<M, P> {
    /// An order of the core's has left by `conn`.
    pub(crate) fn shot_sent(&mut self, o: &Order, conn: u8) {
        let shot = OrderShot {
            coin: o.coin.0,
            short: o.side == alpha_bot::types::Side::Short,
            id: o.id.0,
            kind: o.kind,
            sig_ms: o.sig_ms,
            sent_ns: now_ns(),
            offset_ns: self
                .own
                .offset_ns
                .saturating_add(self.skew.ms().saturating_mul(NS_IN_MS)),
            order_ms: 0,
            reply_ns: 0,
            code: 0,
            fill_ms: 0,
            fill_ns: 0,
            conn,
            sent: true,
        };
        let i = self.shots.next % ROWS;
        self.shots.next = self.shots.next.wrapping_add(1);
        let row = self.shots.rows.get_mut(i);
        let old = row.and_then(|r| {
            r.replace(OrderShot {
                sent: false,
                ..shot
            })
        });
        if let Some(old) = old {
            self.tell(Told::Order(old));
        }
        self.tell(Told::Order(shot));
    }

    /// The closes sent by REST of which nothing is known: (id, coin), asked about as a connection is back.
    pub(crate) fn by_rest_unknown(&self) -> impl Iterator<Item = (u32, u16)> + '_ {
        let open = |r: &&OrderShot| {
            r.conn == BY_REST
                && matches!(r.kind, Kind::Market | Kind::StopLimit)
                && r.code == 0
                && r.fill_ns == 0
        };
        self.shots
            .rows
            .iter()
            .flatten()
            .filter(open)
            .map(|r| (r.id, r.coin))
    }

    /// News of an order; `reply` = by an order connection (or the REST reply), not by the account's stream.
    pub(crate) fn shot_heard(&mut self, a: &Answer, reply: bool) {
        let Some(row) = self
            .shots
            .rows
            .iter_mut()
            .find(|r| r.is_some_and(|r| r.id == a.id.0))
        else {
            return;
        };
        let Some(s) = row.as_mut() else {
            return;
        };
        let mut over = false;
        if reply && s.reply_ns == 0 {
            (s.order_ms, s.reply_ns) = (a.stamp_ms, now_ns());
        }
        match a.said {
            Said::Filled { .. } if s.fill_ns == 0 => {
                (s.fill_ms, s.fill_ns) = (a.stamp_ms, now_ns())
            }
            Said::Rejected { code } if reply => (s.code, over) = (code, true),
            Said::Refused | Said::Cancelled { .. } => over = true,
            _ => {}
        }
        if over || (s.reply_ns != 0 && s.fill_ns != 0) {
            let shot = *s;
            *row = None;
            self.tell(Told::Order(shot));
        }
    }
}
