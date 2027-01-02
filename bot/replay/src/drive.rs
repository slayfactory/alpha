//! One coin of one day: the prints and the answers go to the core in the order of time (at one time: answers, prints, clock), what the core
//! sends goes to the tape-exchange, and what happens to the day's orders becomes rows.

use std::ops::Range;
use std::time::{Duration, Instant};

use alpha_bot::exits::Exit;
use alpha_bot::sim::Sim;
use alpha_bot::types::{
    Act, Coin, Event, Kind, Note, Order, OrderId, Out, Print, Said, Side, Timed, Why, E8, NS_IN_MS,
};
use anyhow::{bail, ensure, Result};

use crate::rows::{fixed, Row, RowKind};
use crate::tape::Walk;
use crate::Core;

/// Clock events one time may ask for: a coin each, and the exits that wait for one bar.
const CLOCKS_AT_ONCE: u32 = 10_000;

/// What the rows of one coin carry beside the orders. A coin's place in the list is its [`Coin`].
#[derive(Clone, Debug)]
pub struct Meta {
    pub coin: String,
    pub step: i64,
    pub lot: i64,
}

/// The wall time the loop spends on each second of tape.
#[derive(Debug, Default)]
pub struct Watch {
    /// (second of the tape, events in it, wall)
    pub seconds: Vec<(i64, u64, Duration)>,
}

struct Sent {
    order: Order,
    /// The send of the entry this order belongs to.
    send_ms: i64,
    /// Why the core sold, of a market exit.
    why: Option<Exit>,
}

struct Run<'a> {
    grid: u32,
    metas: &'a [Meta],
    day: Range<i64>,
    /// By order id.
    sent: Vec<(OrderId, Sent)>,
    /// (entry, $ of a closed piece)
    closed: Vec<(OrderId, i64)>,
    tape: &'a [Print],
    /// The print the core is on.
    at: Option<usize>,
    rows: Vec<Row>,
}

impl Run<'_> {
    fn name(&self, coin: Coin) -> &str {
        self.metas
            .get(usize::from(coin.0))
            .map_or("?", |m| m.coin.as_str())
    }

    #[allow(clippy::too_many_arguments, reason = "one row's own fields")]
    fn row(
        &self,
        coin: Coin,
        side: Side,
        kind: RowKind,
        ms: i64,
        price: i64,
        coins: i64,
        send_ms: i64,
    ) -> Row {
        let meta = self.metas.get(usize::from(coin.0));
        Row {
            grid: self.grid,
            coin: self.name(coin).to_string(),
            side,
            kind,
            ms,
            price,
            coins,
            attempt: 1,
            send_ms,
            step: meta.map_or(0, |m| m.step),
            lot: meta.map_or(0, |m| m.lot),
            usd: 0,
            flags: String::new(),
        }
    }

    fn take<B: Walk>(&mut self, out: &Out, sim: &mut Sim<B>, core: &dyn Core) -> Result<()> {
        ensure!(!out.spilt, "the core's `Out` spilt");
        for act in out.acts() {
            if let Act::Send(o) = *act {
                let entry = self.sent.iter().rev().find(|(_, s)| {
                    s.order.kind == Kind::Entry && s.order.coin == o.coin && s.order.side == o.side
                });
                let send_ms = match (o.kind, entry) {
                    (Kind::Entry, _) => o.sig_ms,
                    (_, Some((_, e))) => e.send_ms,
                    _ => bail!("{}: an exit with no entry before it", self.name(o.coin)),
                };
                if o.kind == Kind::Entry && self.day.contains(&send_ms) {
                    let r = self.row(
                        o.coin,
                        o.side,
                        RowKind::Send,
                        o.sig_ms,
                        o.px,
                        o.qty,
                        send_ms,
                    );
                    self.rows.push(r);
                }
                let why = (o.kind == Kind::Market)
                    .then(|| core.closing(o.coin, o.side))
                    .flatten();
                let sent = Sent {
                    order: o,
                    send_ms,
                    why,
                };
                self.sent.push((o.id, sent));
            }
            sim.act(act);
        }
        for note in out.notes() {
            match *note {
                Note::Bounce {
                    coin,
                    side,
                    sig_ms,
                    extreme,
                    sent: Err(why),
                    ..
                } if self.day.contains(&sig_ms) => {
                    let kind = RowKind::NoSend;
                    let mut r = self.row(coin, side, kind, sig_ms, extreme, 0, sig_ms);
                    r.flags = if why == Why::NoRoom {
                        "noroom".to_string()
                    } else {
                        format!("{why:?}")
                    };
                    self.rows.push(r);
                }
                Note::Bounce {
                    coin,
                    side,
                    reference,
                    extreme,
                    sent: Ok(id),
                    ..
                } => {
                    self.blow(id, reference, extreme);
                    self.border(id, coin, side, reference, extreme);
                }
                // Loud in the table: a row of its own, outside the comparison.
                Note::Alarm { coin, what } => {
                    let ms = self
                        .at
                        .and_then(|at| self.tape.get(at))
                        .map_or(0, |p| p.t_ms);
                    let mut r = self.row(coin, Side::Long, RowKind::NoSend, ms, 0, 0, 0);
                    r.flags = format!("alarm:{what:?}").replace(' ', "");
                    self.rows.push(r);
                }
                Note::Closed { entry, usd, .. } => self.closed.push((entry, usd)),
                Note::Sized { id, full, .. } => self.full_size(id, full, sim),
                _ => {}
            }
        }
        Ok(())
    }

    /// The order's coins at the size of 8.1, before the brake and the book (the engine's stored sends hold that one).
    fn full_size<B: Walk>(&mut self, entry: OrderId, full: i64, sim: &mut Sim<B>) {
        let Some((_, s)) = self.sent.iter().rev().find(|(id, _)| *id == entry) else {
            return;
        };
        let (o, send_ms) = (s.order, s.send_ms);
        let lot = self
            .metas
            .get(usize::from(o.coin.0))
            .map_or(1, |m| m.lot.max(1));
        let coins = i128::from(full) * i128::from(E8) / i128::from(o.px.max(1));
        let coins = i64::try_from(coins / i128::from(lot) * i128::from(lot)).unwrap_or(0);
        sim.book.whole(o.side, coins);
        self.flag(o.coin, o.side, send_ms, &format!("full:{}", fixed(coins)));
    }

    /// The blow of the send: the live record names it by these, the order's price is not the blow's.
    fn blow(&mut self, entry: OrderId, reference: i64, extreme: i64) {
        if let Some((_, s)) = self.sent.iter().rev().find(|(id, _)| *id == entry) {
            let (o, send_ms) = (s.order, s.send_ms);
            let words = format!("ref:{} ext:{}", fixed(reference), fixed(extreme));
            self.flag(o.coin, o.side, send_ms, &words);
        }
    }

    fn flag(&mut self, coin: Coin, side: Side, send_ms: i64, word: &str) {
        let name = self.name(coin).to_string();
        let row = self.rows.iter_mut().rev().find(|r| {
            r.kind == RowKind::Send && r.send_ms == send_ms && r.side == side && r.coin == name
        });
        if let Some(r) = row {
            if !r.flags.is_empty() {
                r.flags.push(' ');
            }
            r.flags.push_str(word);
        }
    }

    /// A send that stands on a border to the price step, where the engine's `f64` may miss it (spec R1): `on2` = the send's ms reached
    /// exactly 2 % off the extreme and no further, `on5` = the first print 5 % off the reference is exactly 5 % off.
    fn border(&mut self, entry: OrderId, coin: Coin, side: Side, reference: i64, extreme: i64) {
        let Some((_, s)) = self.sent.iter().rev().find(|(id, _)| *id == entry) else {
            return;
        };
        let send_ms = s.send_ms;
        let Some(upto) = self.at.and_then(|at| self.tape.get(..=at)) else {
            return;
        };
        let back = upto.iter().rev().filter(|p| p.coin == coin);
        // The bounce is judged at the next ms: its best print is the one that reached furthest.
        let best = back
            .clone()
            .skip_while(|p| p.t_ms > send_ms)
            .take_while(|p| p.t_ms == send_ms)
            .map(|p| (p.px - extreme) * side.sign())
            .max();
        let on2 = best.is_some_and(|move_| move_ * 50 == extreme);
        let mut first = 0;
        for p in back {
            let off = (reference - p.px) * side.sign();
            if off <= 0 {
                break;
            }
            if off * 20 >= reference {
                first = off;
            }
        }
        if on2 {
            self.flag(coin, side, send_ms, "on2");
        }
        if first * 20 == reference {
            self.flag(coin, side, send_ms, "on5");
        }
    }

    /// Each lot's closed $ goes to the first fill row of its send.
    fn money(&mut self) {
        for &(entry, usd) in &self.closed {
            let Some((_, s)) = self.sent.iter().find(|(id, _)| *id == entry) else {
                continue;
            };
            let coin = self
                .metas
                .get(usize::from(s.order.coin.0))
                .map_or("?", |m| m.coin.as_str());
            let row = self.rows.iter_mut().find(|r| {
                r.kind == RowKind::Fill
                    && r.send_ms == s.send_ms
                    && r.side == s.order.side
                    && r.coin == coin
            });
            if let Some(r) = row {
                r.usd += usd;
            }
        }
    }

    fn answer<B: Walk>(&mut self, ev: &Timed, sim: &mut Sim<B>) {
        let Event::Answer(a) = ev.ev else {
            return;
        };
        let Some((_, s)) = self.sent.iter().rev().find(|(id, _)| *id == a.id) else {
            return;
        };
        let (o, send_ms, why) = (s.order, s.send_ms, s.why);
        if !self.day.contains(&send_ms) {
            return;
        }
        match a.said {
            Said::Refused => {
                let kind = RowKind::Refused;
                let r = self.row(o.coin, o.side, kind, send_ms, o.px, o.qty, send_ms);
                self.rows.push(r);
            }
            Said::Filled { px, qty, .. } => {
                let kind = if o.kind == Kind::Entry {
                    RowKind::Fill
                } else {
                    RowKind::Exit
                };
                let mut r = self.row(o.coin, o.side, kind, a.stamp_ms, px, qty, send_ms);
                if kind == RowKind::Exit {
                    let mut flags = match o.kind {
                        Kind::Take => "take",
                        Kind::StopLimit => "limit",
                        Kind::OwnStop => "own",
                        // the live log's words
                        Kind::Entry | Kind::Market => match why {
                            Some(Exit::Colour) => "market colour",
                            Some(Exit::Silence) => "market silence",
                            Some(Exit::Stop) => "market stop",
                            None => "market",
                        },
                    }
                    .to_string();
                    if sim.stood_in().contains(&o.id) {
                        flags += " stoodin";
                    }
                    r.flags = flags;
                }
                self.rows.push(r);
            }
            Said::Accepted
            | Said::Rejected { .. }
            | Said::Cancelled { .. }
            | Said::State { .. }
            | Said::Unknown
            | Said::Triggered => {}
        }
    }
}

/// `prints`: of all the coins of `metas`, in the order of time, those of one coin in one millisecond together. The rows are those of the
/// orders whose entry was sent within `day` (ms).
pub fn run<B: Walk>(
    core: &mut dyn Core,
    sim: &mut Sim<B>,
    grid: u32,
    metas: &[Meta],
    prints: &[Print],
    day: Range<i64>,
    mut watch: Option<&mut Watch>,
) -> Result<Vec<Row>> {
    for (i, m) in metas.iter().enumerate() {
        sim.set_step(Coin(u16::try_from(i)?), m.step);
    }
    let mut run = Run {
        grid,
        metas,
        day,
        sent: Vec::new(),
        closed: Vec::new(),
        tape: prints,
        at: None,
        rows: Vec::new(),
    };
    let mut out = Out::default();
    let mut left = prints;
    let Some(last) = prints.last() else {
        return Ok(run.rows);
    };
    let end = last.t_ms * NS_IN_MS;
    let (mut now, mut clocks) = (i64::MIN, 0);
    let mut second = (i64::MIN, 0u64, Instant::now());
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
        let Some(next) = next.filter(|&t| t <= end) else {
            break;
        };
        // A deadline may lie behind: the time does not go back.
        if next > now {
            now = next;
            clocks = 0;
        }
        if let Some(w) = watch.as_deref_mut() {
            let s = now.div_euclid(1_000 * NS_IN_MS);
            if s != second.0 {
                if second.0 != i64::MIN {
                    w.seconds.push((second.0, second.1, second.2.elapsed()));
                }
                second = (s, 0, Instant::now());
            }
        }
        sim.advance(now.div_euclid(NS_IN_MS));
        if sim.next_heard().is_some_and(|t| t <= now) {
            if let Some(ev) = sim.hear() {
                run.answer(&ev, sim);
                out.clear();
                core.on(ev, &mut out);
                run.take(&out, sim, core)?;
                second.1 += 1;
            }
        } else if print.is_some_and(|t| t <= now) {
            let Some(&Print { coin, t_ms, .. }) = left.first() else {
                break;
            };
            let n = left
                .iter()
                .take_while(|p| p.t_ms == t_ms && p.coin == coin)
                .count();
            let (ms, rest) = left.split_at(n);
            let before = prints.len() - left.len();
            left = rest;
            sim.tape(ms);
            for (k, &p) in ms.iter().enumerate() {
                run.at = Some(before + k);
                let ev = Timed {
                    at: now,
                    ev: Event::Print(p),
                };
                out.clear();
                core.on(ev, &mut out);
                run.take(&out, sim, core)?;
                second.1 += 1;
            }
        } else if core.deadline().is_some_and(|t| t <= now) {
            clocks += 1;
            ensure!(
                clocks <= CLOCKS_AT_ONCE,
                "the core's deadline does not move"
            );
            let ev = Timed {
                at: now,
                ev: Event::Clock,
            };
            out.clear();
            core.on(ev, &mut out);
            run.take(&out, sim, core)?;
            second.1 += 1;
        }
    }
    if let Some(w) = watch {
        w.seconds.push((second.0, second.1, second.2.elapsed()));
    }
    ensure!(!sim.broken, "an exit on a coin with no step");
    run.money();
    Ok(run.rows)
}

#[cfg(test)]
mod tests;
