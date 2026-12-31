//! One coin of one day: the prints and the answers go to the core in the order of time (at one time: answers, prints, clock), what the core
//! sends goes to the tape-exchange, and what happens to the day's orders becomes rows.

use std::ops::Range;

use alpha_bot::sim::{Book, Sim};
use alpha_bot::types::{
    Act, Coin, Event, Kind, Note, Order, OrderId, Out, Print, Said, Side, Timed, Why, NS_IN_MS,
};
use anyhow::{bail, ensure, Result};

use crate::rows::{Row, RowKind};
use crate::Core;

/// What the rows of one coin carry beside the orders.
pub struct Meta<'a> {
    pub grid: u32,
    pub coin: &'a str,
    pub id: Coin,
    pub step: i64,
    pub lot: i64,
}

struct Sent {
    order: Order,
    /// The send of the entry this order belongs to.
    send_ms: i64,
}

struct Run<'a> {
    meta: Meta<'a>,
    day: Range<i64>,
    /// By order id.
    sent: Vec<(OrderId, Sent)>,
    rows: Vec<Row>,
}

impl Run<'_> {
    fn row(&self, side: Side, kind: RowKind, ms: i64, price: i64, coins: i64, send_ms: i64) -> Row {
        Row {
            grid: self.meta.grid,
            coin: self.meta.coin.to_string(),
            side,
            kind,
            ms,
            price,
            coins,
            attempt: 1,
            send_ms,
            step: self.meta.step,
            lot: self.meta.lot,
            flags: String::new(),
        }
    }

    fn take<B: Book>(&mut self, out: &Out, sim: &mut Sim<B>) -> Result<()> {
        ensure!(!out.spilt, "{}: the core's `Out` spilt", self.meta.coin);
        for act in out.acts() {
            if let Act::Send(o) = *act {
                let entry = self
                    .sent
                    .iter()
                    .rev()
                    .find(|(_, s)| s.order.kind == Kind::Entry && s.order.side == o.side);
                let send_ms = match (o.kind, entry) {
                    (Kind::Entry, _) => o.sig_ms,
                    (_, Some((_, e))) => e.send_ms,
                    _ => bail!("{}: an exit with no entry before it", self.meta.coin),
                };
                if o.kind == Kind::Entry && self.day.contains(&send_ms) {
                    let r = self.row(o.side, RowKind::Send, o.sig_ms, o.px, o.qty, send_ms);
                    self.rows.push(r);
                }
                self.sent.push((o.id, Sent { order: o, send_ms }));
            }
            sim.act(act);
        }
        for note in out.notes() {
            if let Note::Bounce {
                side,
                sig_ms,
                extreme,
                sent: Err(why),
                ..
            } = *note
            {
                if self.day.contains(&sig_ms) {
                    let mut r = self.row(side, RowKind::NoSend, sig_ms, extreme, 0, sig_ms);
                    r.flags = if why == Why::NoRoom {
                        "noroom".to_string()
                    } else {
                        format!("{why:?}")
                    };
                    self.rows.push(r);
                }
            }
        }
        Ok(())
    }

    fn answer<B: Book>(&mut self, ev: &Timed, sim: &Sim<B>) {
        let Event::Answer(a) = ev.ev else {
            return;
        };
        let Some((_, s)) = self.sent.iter().rev().find(|(id, _)| *id == a.id) else {
            return;
        };
        let (o, send_ms) = (s.order, s.send_ms);
        if !self.day.contains(&send_ms) {
            return;
        }
        match a.said {
            Said::Refused => {
                let r = self.row(o.side, RowKind::Refused, send_ms, o.px, o.qty, send_ms);
                self.rows.push(r);
            }
            Said::Filled { px, qty, .. } => {
                let kind = if o.kind == Kind::Entry {
                    RowKind::Fill
                } else {
                    RowKind::Exit
                };
                let mut r = self.row(o.side, kind, a.stamp_ms, px, qty, send_ms);
                if sim.stood_in().contains(&o.id) {
                    r.flags = "stoodin".to_string();
                }
                self.rows.push(r);
            }
            Said::Accepted | Said::Rejected { .. } | Said::Cancelled { .. } => {}
        }
    }
}

/// `prints`: the coin's, in the order of time. The rows are those of the orders whose entry was sent within `day` (ms).
pub fn run_coin<B: Book>(
    core: &mut dyn Core,
    sim: &mut Sim<B>,
    meta: Meta<'_>,
    prints: &[Print],
    day: Range<i64>,
) -> Result<Vec<Row>> {
    sim.set_step(meta.id, meta.step);
    let mut run = Run {
        meta,
        day,
        sent: Vec::new(),
        rows: Vec::new(),
    };
    let mut out = Out::default();
    let mut left = prints;
    let Some(last) = prints.last() else {
        return Ok(run.rows);
    };
    let end = last.t_ms * NS_IN_MS;
    let mut clock = i64::MIN;
    loop {
        let print = left.first().map(|p| p.t_ms * NS_IN_MS);
        let next = [
            print,
            sim.next_heard(),
            core.deadline(),
            sim.deadline().map(|ms| ms * NS_IN_MS),
        ]
        .into_iter()
        .flatten()
        .min();
        let Some(now) = next.filter(|&t| t <= end) else {
            break;
        };
        sim.advance(now.div_euclid(NS_IN_MS));
        if sim.next_heard().is_some_and(|t| t <= now) {
            if let Some(ev) = sim.hear() {
                run.answer(&ev, sim);
                out.clear();
                core.on(&ev, &mut out);
                run.take(&out, sim)?;
            }
        } else if print.is_some_and(|t| t <= now) {
            let t_ms = left.first().map_or(0, |p| p.t_ms);
            let n = left.iter().take_while(|p| p.t_ms == t_ms).count();
            let (ms, rest) = left.split_at(n);
            left = rest;
            sim.tape(ms);
            for &p in ms {
                let ev = Timed {
                    at: now,
                    ev: Event::Print(p),
                };
                out.clear();
                core.on(&ev, &mut out);
                run.take(&out, sim)?;
            }
        } else if let Some(t) = core.deadline().filter(|&t| t <= now) {
            ensure!(t > clock, "the core's deadline {t} does not move");
            clock = t;
            let ev = Timed {
                at: now,
                ev: Event::Clock,
            };
            out.clear();
            core.on(&ev, &mut out);
            run.take(&out, sim)?;
        }
    }
    ensure!(
        !sim.broken,
        "{}: an exit on a coin with no step",
        run.meta.coin
    );
    Ok(run.rows)
}

#[cfg(test)]
mod tests;
