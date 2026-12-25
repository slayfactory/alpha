//! One entry order against one exit row, print by print. Prices are read from the tape; the lot's own exit is the live rule's walked one
//! (`net`), so a row changes a lot only by what its own orders fill before that exit.
//!
//! * The sell (the exit: a sell limit for a bought lot, mirrored for a short one) is filled by a print strictly beyond its price by a
//!   taker of the right side, no more than the printed $.
//! * Sold before the entry filled = a position of its own: covered by the entry order's fill, or stopped (as far above the sell as the
//!   lot's stop is below the entry), or closed by market when the entry order dies. A stop takes the entry order back.
//! * The sell is never larger than the entry, so the two together never exceed the order's size.

use super::orders::{Order, MAKER, TAKER};
use super::prints::Print;

/// The flight of an order, ms.
pub const FLIGHT: i64 = 4;
/// The move our way after which the stop goes to the entry.
const ARM: f64 = 0.02;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Live,
    /// the sell goes out after the fill and stands `d` ms after it
    After(i64),
    /// the sell goes out when the price is back within `a` of the order's price; `None` = with the entry order
    Pre(Option<f64>),
}

#[derive(Clone, Copy, PartialEq)]
pub enum Take {
    Pct(f64),
    /// half of the largest 1-s move of the stick
    HalfMove,
}

#[derive(Clone, Copy)]
pub struct Row {
    pub kind: Kind,
    pub take: Take,
    pub share: f64,
    pub stop_to_entry: bool,
}

#[derive(Clone, Copy)]
pub struct Mode {
    /// price steps a print must be beyond the sell
    pub steps: f64,
    /// the share of a printed size that is ours
    pub ours: f64,
    /// ms of flight of both orders
    pub flight: i64,
    /// a sell without a buy is closed by market at once, not left to the entry order
    pub market: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Out {
    pub pnl: f64,
    /// money was in the market
    pub position: bool,
    /// the sell went out at all
    pub sent: bool,
    /// the sell stood before the fill's ms
    pub stood: bool,
    /// $ (at the entry price) sold before the entry filled
    pub naked: f64,
    /// the result of that part
    pub naked_pnl: f64,
    pub naked_stopped: bool,
    /// a filled order that no longer fills with the longer flight
    pub dropped: bool,
    /// no print to close at inside the window: closed at the last one
    pub no_print: bool,
}

/// The print that filled the entry: the first of its ms, by a taker of the other side, strictly through the price.
pub fn fill_at(o: &Order, x: &[Print]) -> usize {
    let from = x.partition_point(|p| p.t < o.t_gone);
    x.iter()
        .enumerate()
        .skip(from)
        .take_while(|(_, p)| p.t <= o.t_gone)
        .find(|(_, p)| p.bm == (o.sd > 0.0) && o.sd * (p.p - o.price) < 0.0)
        .map_or(from, |(i, _)| i)
}

pub fn limit(o: &Order, take: Take) -> f64 {
    let k = match take {
        Take::Pct(k) => k,
        Take::HalfMove => o.max1s / 2.0,
    } / 100.0;
    let steps = o.price * (1.0 + o.sd * k) / o.step;
    let whole = if o.sd > 0.0 {
        (steps - 1e-6).ceil()
    } else {
        (steps + 1e-6).floor()
    };
    whole * o.step
}

/// The close by market of side `buy_taker`: the first print of that side from `t` on, at the worst of its ms.
fn market(o: &Order, x: &[Print], t: i64, sell: bool) -> Option<(usize, i64, f64)> {
    // closing a short (sell = false) is a buy: the taker side of the sell's filler, price worst = highest in the trade's direction
    let want = if sell { o.sd > 0.0 } else { o.sd < 0.0 };
    let from = x.partition_point(|p| p.t < t);
    let (i, first) = x
        .iter()
        .enumerate()
        .skip(from)
        .find(|(_, p)| p.bm == want)?;
    let worse = if sell { -o.sd } else { o.sd };
    let px = x
        .iter()
        .skip(i)
        .take_while(|p| p.t == first.t)
        .filter(|p| p.bm == want)
        .map(|p| p.p)
        .fold(first.p, |a, b| if worse * (b - a) > 0.0 { b } else { a });
    Some((i, first.t, px))
}

struct Sell {
    lim: f64,
    stand: i64,
    /// coins still to sell
    left: f64,
}

impl Sell {
    /// The coins print `p` gives the sell.
    fn filled_by(&self, o: &Order, m: &Mode, p: &Print) -> f64 {
        let beyond = o.sd * (p.p - self.lim) >= o.step * (m.steps - 1e-6);
        if p.t < self.stand || p.bm != (o.sd < 0.0) || !beyond {
            return 0.0;
        }
        (p.usd / p.p * m.ours).min(self.left)
    }
}

/// The stop moved to the entry once the price was `ARM` our way: (the trigger's time, the exit's time, the exit price).
fn stop_at_entry(o: &Order, x: &[Print], i_fill: usize, f: i64) -> Option<(i64, i64, f64)> {
    let mut armed: Option<i64> = None;
    for p in x.iter().skip(i_fill + 1).take_while(|p| p.t <= o.t_out - f) {
        let g = o.sd * (p.p / o.price - 1.0);
        match armed {
            None if p.bm == (o.sd < 0.0) && g >= ARM => armed = Some(p.t + f),
            Some(t) if p.t >= t && g <= 0.0 => {
                let (_, te, px) = market(o, x, p.t + f, true)?;
                return (te <= o.t_out).then_some((p.t, te, px));
            }
            _ => {}
        }
    }
    None
}

/// A filled order that now arrives after its fill print (`flight` over 4 ms). Price already through at the arrival: the post-only
/// order is rejected, it never rests (dead at the arrival). Else it rests, and the first print through its price after the arrival,
/// before the lot's exit, fills it: the lot keeps its stored result (an approximation, the exit is not walked again).
fn arrive(o: &Order, x: &[Print], i_fill: usize, f: i64) -> Option<(Order, usize)> {
    let there = o.t_send + f;
    if !o.filled || f <= FLIGHT || o.t_gone >= there {
        return None;
    }
    let from = x.partition_point(|p| p.t < there);
    let through = |p: &Print| o.sd * (p.p - o.price) < 0.0;
    let rejected = from
        .checked_sub(1)
        .and_then(|i| x.get(i))
        .is_some_and(through);
    let later = (!rejected)
        .then(|| {
            x.iter()
                .enumerate()
                .skip(from.max(i_fill))
                .take_while(|(_, p)| p.t < o.t_out)
                .find(|(_, p)| p.bm == (o.sd > 0.0) && through(p))
        })
        .flatten();
    let mut new = o.clone();
    Some(match later {
        Some((j, p)) => {
            new.t_gone = p.t;
            (new, j)
        }
        None => {
            new.filled = false;
            new.t_gone = if rejected { there + FLIGHT } else { o.t_out };
            (new, x.len())
        }
    })
}

pub fn run(o: &Order, x: &[Print], i_fill: usize, row: &Row, m: &Mode) -> Out {
    match arrive(o, x, i_fill, m.flight) {
        Some((new, j)) => Out {
            dropped: !new.filled,
            ..play(&new, x, j, row, m)
        },
        None => play(o, x, i_fill, row, m),
    }
}

#[allow(clippy::too_many_lines)]
fn play(o: &Order, x: &[Print], i_fill: usize, row: &Row, m: &Mode) -> Out {
    let mut out = Out::default();
    let f = m.flight;
    let size = o.usd;
    if row.kind == Kind::Live {
        if o.filled {
            (out.pnl, out.position) = (o.live, true);
        }
        return out;
    }
    let lim = limit(o, row.take);
    let last_entry = if o.filled { i_fill } else { x.len() };
    // the sell's time in the book
    let stand = match row.kind {
        Kind::Live => return out,
        Kind::After(d) => o
            .filled
            .then_some(o.t_gone + if f > FLIGHT { d.max(f) } else { d }),
        Kind::Pre(None) => Some(o.t_send + f),
        Kind::Pre(Some(a)) => {
            let until = if o.filled {
                o.t_gone
            } else {
                o.t_gone + f - FLIGHT - 1
            };
            x.iter()
                .take(last_entry.saturating_add(1))
                .skip_while(|p| p.t < o.t_send)
                .take_while(|p| p.t <= until)
                .find(|p| o.sd * (p.p / o.price - 1.0) <= a + 1e-12)
                .map(|p| p.t + f)
        }
    };
    let Some(stand) = stand else {
        if o.filled {
            (out.pnl, out.position) = (o.live, true);
        }
        return out;
    };
    let mut sell = Sell {
        lim,
        stand,
        left: size * row.share / o.price,
    };
    out.sent = true;
    out.stood = o.filled && stand < o.t_gone;

    // before the entry fills: what the sell gets is a position without a buy
    let cancel = o.t_gone + f - FLIGHT;
    let stop_px = lim * (1.0 + o.sd * o.stop);
    let mut sold = 0.0;
    let mut first: Option<i64> = None;
    // the cover: (price, fee share), None = the entry order
    let mut cover: Option<(f64, f64)> = None;
    if matches!(row.kind, Kind::Pre(_)) {
        for (i, p) in x.iter().enumerate() {
            if p.t < stand {
                continue;
            }
            if (o.filled && i >= i_fill) || (!o.filled && p.t >= cancel) {
                break;
            }
            if let Some(t1) = first {
                if m.market && p.t >= t1 + f {
                    break;
                }
                if !m.market && p.t >= t1 + f && o.sd * (p.p - stop_px) >= 0.0 {
                    if let Some((j, _, px)) = market(o, x, p.t + f, false) {
                        if !o.filled || j < i_fill {
                            (cover, out.naked_stopped) = (Some((px, TAKER)), true);
                        }
                    }
                    break;
                }
            }
            let coins = sell.filled_by(o, m, p);
            if coins > 0.0 {
                sold += coins;
                sell.left -= coins;
                first.get_or_insert(p.t);
            }
        }
    }
    if let Some(t1) = first {
        let at = match () {
            () if m.market => Some(t1 + f),
            () if cover.is_none() && !o.filled => Some(cancel),
            () => None,
        };
        if let Some(t) = at {
            let px = market(o, x, t, false).map(|c| c.2).unwrap_or_else(|| {
                out.no_print = true;
                x.last().map_or(lim, |p| p.p)
            });
            cover = Some((px, TAKER));
        }
        let (c, fee) = cover.unwrap_or((o.price, MAKER));
        out.naked = sold * o.price;
        out.naked_pnl = sold * o.sd * (lim - c) - sold * (lim * MAKER + c * fee);
        out.pnl += out.naked_pnl;
        out.position = true;
    }
    // the lot itself: none for an order never filled, or one the stop of the naked sell took back
    if !o.filled || out.naked_stopped {
        return out;
    }
    out.position = true;
    let mut long = size;
    if sold > 0.0 {
        if m.market {
            sell.left = 0.0;
        } else {
            long = (size - sold * o.price).max(0.0);
        }
    }
    let mut rest = o.net;
    let mut until = o.t_out - f;
    if row.stop_to_entry {
        if let Some((_, te, px)) = stop_at_entry(o, x, i_fill, f) {
            rest = o.sd * (px / o.price - 1.0) - MAKER - TAKER;
            until = te - 1;
        }
    }
    sell.left = sell.left.min(long / o.price);
    let mut got = 0.0;
    for p in x.iter().skip(i_fill + 1).take_while(|p| p.t <= until) {
        if sell.left <= 0.0 {
            break;
        }
        let coins = sell.filled_by(o, m, p);
        got += coins;
        sell.left -= coins;
    }
    out.pnl += got * o.sd * (lim - o.price) - got * (lim + o.price) * MAKER
        + (long - got * o.price).max(0.0) * rest;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(filled: bool) -> Order {
        Order {
            grid: 0,
            month: "2026-10".into(),
            coin: "AAAUSDT".into(),
            sd: 1.0,
            t_send: 0,
            t_gone: 100,
            price: 100.0,
            step: 0.001,
            max1s: 6.0,
            fine: true,
            filled,
            usd: 200.0,
            stop: 0.015,
            net: -0.015,
            live: -3.0,
            t_out: 500,
        }
    }

    fn print(t: i64, p: f64, bm: bool) -> Print {
        Print { t, p, usd: 1e6, bm }
    }

    const BASE: Mode = Mode {
        steps: 1.0,
        ours: 1.0,
        flight: FLIGHT,
        market: false,
    };

    fn row(kind: Kind) -> Row {
        Row {
            kind,
            take: Take::Pct(2.0),
            share: 1.0,
            stop_to_entry: false,
        }
    }

    #[test]
    fn a_take_sent_after_the_fill_is_late_for_the_flash_a_standing_one_is_not() {
        let o = order(true);
        let x = [
            print(10, 100.5, false),
            print(100, 99.999, true),
            print(101, 102.5, false),
        ];
        let i = fill_at(&o, &x);
        assert_eq!(i, 1);
        let late = run(&o, &x, i, &row(Kind::After(4)), &BASE);
        assert!((late.pnl - -3.0).abs() < 1e-9);
        let ahead = run(&o, &x, i, &row(Kind::Pre(Some(0.01))), &BASE);
        assert!(ahead.stood && ahead.naked <= 0.0);
        assert!(
            (ahead.pnl - 2.0 * (2.0 - 202.0 * MAKER)).abs() < 1e-9,
            "{}",
            ahead.pnl
        );
    }

    #[test]
    fn a_sell_without_a_buy_is_covered_by_the_entry_stopped_or_closed_at_the_orders_death() {
        // filled: sold at 102 before the fill, bought back by the entry at 100
        let o = order(true);
        let x = [
            print(20, 100.2, false),
            print(30, 102.5, false),
            print(100, 99.999, true),
        ];
        let got = run(&o, &x, fill_at(&o, &x), &row(Kind::Pre(Some(0.005))), &BASE);
        assert!((got.naked - 200.0).abs() < 1e-9 && !got.naked_stopped);
        assert!(
            (got.pnl - 2.0 * (2.0 - 202.0 * MAKER)).abs() < 1e-9,
            "{}",
            got.pnl
        );
        // never filled: closed by a taker buy when the order dies
        let o = order(false);
        let x = [
            print(20, 100.2, false),
            print(30, 102.5, false),
            print(100, 101.0, false),
        ];
        let got = run(&o, &x, 0, &row(Kind::Pre(Some(0.005))), &BASE);
        assert!((got.pnl - 2.0 * (1.0 - 102.0 * MAKER - 101.0 * TAKER)).abs() < 1e-9);
        // never filled, the price runs on: the stop 1.5 % above the sell
        let x = [
            print(20, 100.2, false),
            print(30, 102.5, false),
            print(40, 103.6, false),
            print(45, 103.8, false),
        ];
        let got = run(&o, &x, 0, &row(Kind::Pre(Some(0.005))), &BASE);
        assert!(got.naked_stopped);
        assert!((got.pnl - 2.0 * (-1.8 - 102.0 * MAKER - 103.8 * TAKER)).abs() < 1e-9);
    }
}
