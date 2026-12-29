//! One counting of a book's lots on one grid.
//!
//! An order risks 1 % of the working deposit x the leverage at the stop and is at most that deposit x the leverage; it fills by the
//! engine's own fill cap (the ledger over the $ that traded against it in its second) and by the share of the market. Its exit is
//! priced on the book of that moment at its own size, never under the engine's size.

use std::collections::HashMap;
use std::fmt::Write as _;

use crate::book::{price, priced_beyond, through_tape, Book, MAKER_BPS, TAKER_BPS};
use crate::cap::{e8, CapBook};
use crate::{MAKER, TAKER};

/// The book of one moment as an exit reads it: our own side's and what the tape last said.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quote {
    pub top: f64,
    pub depth: [f64; 14],
    /// the tape's last print, and our own side's
    pub cap: Option<f64>,
    pub own: Option<f64>,
    /// the first book after the moment: an exit past the last band takes it
    pub after: Option<(f64, [f64; 14])>,
}

/// A book whose two sides are the one side the order walks.
fn book(top: f64, depth: [f64; 14]) -> Book {
    Book {
        bid: top,
        ask: top,
        age: 0,
        sgap: -1,
        b: depth,
        a: depth,
    }
}

/// A lot's net as a share of its size: the maker's fee in, the taker's out.
#[must_use]
pub fn net(sd: i8, p_in: f64, px: f64) -> f64 {
    f64::from(sd) * (px - p_in) / p_in - (MAKER_BPS + TAKER_BPS) * 1e-4
}

impl Quote {
    /// The walk's price at our own side's cap for `coins`, and whether part of it lies past the last band.
    #[must_use]
    pub fn own_px(&self, sd: i8, coins: f64) -> (f64, bool) {
        let now = book(self.top, self.depth);
        let mut px = through_tape(&now, sd, coins, self.own, 0.0);
        let beyond = priced_beyond(&now, sd, coins, self.own);
        if let (true, Some((top, depth))) = (beyond, self.after) {
            px = price(&book(top, depth), sd, coins);
            if let Some(t) = self.own {
                px = if sd > 0 { px.min(t) } else { px.max(t) };
            }
        }
        (px, beyond)
    }

    /// The walk's price at the last print's cap (a later sale's).
    fn last_px(&self, sd: i8, coins: f64) -> f64 {
        through_tape(&book(self.top, self.depth), sd, coins, self.cap, 0.0)
    }
}

/// The prints that may fill a waiting order of ours: (ms, coins), in time.
pub type Prints = Vec<(i64, f64)>;

/// The limit at the stop, where it was sent.
#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    /// the market order sent after the wait, at the engine's size: the walk's sale, its time and net. It is what the part no
    /// print filled gets where no later book is stored; never the limit's own price
    pub t: i64,
    pub net: f64,
    pub may: Prints,
    /// at the engine's size the exit's own order took at its arrival: the limit rests only for a lot whose own size is priced
    /// past the stop
    pub at_once: bool,
}

/// The limit that takes a part of the lot.
#[derive(Clone, Debug, PartialEq)]
pub struct Take {
    pub price: f64,
    /// the part it takes; `None` = the setting's (`How::half`)
    pub share: Option<f64>,
    pub quals: Prints,
}

/// What a lot the row takes needs beyond its order.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    /// of the fill, GMT+4, 1 ... 12
    pub month: u32,
    /// the risk set's levers hold
    pub ruled: bool,
    /// the list's own lot; else the still line's
    pub listed: bool,
    /// the engine left it by the stop with no limit of ours resting
    pub how4: bool,
    /// the part of its filled order the row's size rule keeps
    pub scale: f64,
    /// the coins of the other lots of its position leaving at its moment: one order with it
    pub others: f64,
    /// best and worst price of the lot's life, % of the entry
    pub mfe: f64,
    pub mae: f64,
    /// $ of the engine's lot at the tape's exit price
    pub tape: f64,
    pub exit: Option<Quote>,
    /// the sales at the trigger + the flight, and after the limit's wait
    pub early: Option<Quote>,
    pub late: Option<(i64, Quote)>,
    pub stop: Option<Stop>,
    pub take: Option<Take>,
}

/// One order of the book, taken by the row (`body`) or not: an order of the engine's either way.
#[derive(Clone, Debug, PartialEq)]
pub struct Lot {
    pub grid: u32,
    /// the coin's number in the book's list of names
    pub coin: u32,
    pub sd: i8,
    pub t_in: i64,
    pub t_out: i64,
    pub p_in: f64,
    pub stop_px: f64,
    /// the engine's stored result, a share of the size, and its size
    pub net: f64,
    pub size: f64,
    /// the $ that traded against its order in its second, and strictly beyond its price within 100 ms of the fill
    pub usd: f64,
    pub past: f64,
    pub body: Option<Box<Body>>,
}

impl Lot {
    fn sign(&self) -> f64 {
        f64::from(self.sd)
    }

    /// The stop's distance, a share of the entry price.
    fn stop_share(&self) -> f64 {
        (self.stop_px / self.p_in - 1.0).abs()
    }
}

/// The money setting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Money {
    /// every order from the deposit at the start
    Fixed,
    /// «частичный компаунд»: from the grown deposit, at most `cap` $ of our own money in the position (x the leverage on the market)
    Partial { cap: f64 },
    /// «полный компаунд»: from the start and `reinvest` (0 ... 1) of the profit; a loss below the start is taken whole
    Full { reinvest: f64 },
}

/// One counting: the period, the leverage, the money, the deposit at the start, the share of the take, the share of the market
/// (`None` = the engine's fill cap alone).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct How {
    pub period: u32,
    pub lev: f64,
    pub money: Money,
    pub start: f64,
    pub half: f64,
    pub market: Option<f64>,
}

/// The days from 19.12 00:00 UTC (opened by В-380), a period of the check.
pub const WEEK: u32 = 1219;
const WEEK_FROM_MS: i64 = 1_797_638_400_000;

/// Whether a period takes the lot of `month` entered at `t`: 0 all, 2 ... 12 a month, 100 February - July, 101 from October,
/// 102 August - September.
fn holds(period: u32, month: u32, t: i64) -> bool {
    match period {
        0 => true,
        100 => month <= 7,
        101 => month >= 10,
        102 => month == 8 || month == 9,
        WEEK => month == 12 && t >= WEEK_FROM_MS,
        p => month == p,
    }
}

/// (when, $ freed, $ result)
pub type Piece = (i64, f64, f64);

/// One lot as a counting took it.
#[derive(Clone, Copy, Debug)]
pub struct Taken {
    pub at: usize,
    pub size: f64,
    pub pnl: f64,
    pub px: f64,
    pub t_out: i64,
    /// the working deposit its order was sized from
    pub dep: f64,
    /// the $ the take sold, its time, price and the rest's price
    pub take: Option<(f64, i64, f64, f64)>,
    pub beyond: bool,
    /// why the rest left: 0 the engine's exit, 1 the limit at the stop, 2 the limit in part and the market, 3 the market after the
    /// limit's wait, 4 a stop with no limit of ours resting
    pub why: u8,
}

/// How a lot of `size` $ leaves: its pieces and what the page shows of it. `half` is the share of the setting's take, `slice` the
/// part of each print the take and the limit at the stop may have.
fn leave(
    l: &Lot,
    b: &Body,
    (size, others): (f64, f64),
    (half, slice): (f64, f64),
    pieces: &mut Vec<Piece>,
) -> Taken {
    let sd = l.sign();
    let coins = others + size.max(l.size) / l.p_in;
    let (mut left_net, mut px, beyond) = match &b.exit {
        Some(q) => {
            let (px, beyond) = q.own_px(l.sd, coins);
            (net(l.sd, l.p_in, px), px, beyond)
        }
        None => (
            l.net,
            l.p_in * (1.0 + sd * (l.net + (MAKER_BPS + TAKER_BPS) * 1e-4)),
            false,
        ),
    };
    let mut t_out = l.t_out;
    let mut why = if b.how4 { 4 } else { 0 };
    // the exit takes at its arrival only if the price this lot is charged, at its own size, is at the stop or better
    let past = sd * (px - l.stop_px) < -l.stop_px * 1e-9;
    if let Some(s) = b.stop.as_ref().filter(|s| !s.at_once || past) {
        let need = size / l.p_in;
        let (mut got, mut last) = (0.0, s.t);
        for &(at, c) in &s.may {
            // the same share of each print as the take has
            got += c * slice;
            last = at;
            if got >= need {
                break;
            }
        }
        let filled = (got / need).min(1.0);
        why = if filled >= 1.0 {
            1
        } else if filled > 0.0 {
            2
        } else {
            3
        };
        let at_limit = sd * (l.stop_px / l.p_in - 1.0) - MAKER - MAKER * l.stop_px / l.p_in;
        let (mut all, mut when, mut shown) = (at_limit, last, l.stop_px);
        if filled < 1.0 {
            // the rest by the market order, sent after the wait; its walk at the whole lot's size
            let (market, at) = match (&b.early, &b.late) {
                (Some(e), Some((at, q))) => (
                    left_net + net(l.sd, l.p_in, q.last_px(l.sd, coins))
                        - net(l.sd, l.p_in, e.last_px(l.sd, coins)),
                    *at,
                ),
                // the later book alone: the worse of it and the walk's sale
                (None, Some((at, q))) => {
                    (s.net.min(net(l.sd, l.p_in, q.last_px(l.sd, coins))), *at)
                }
                _ => (s.net, s.t),
            };
            all = filled * at_limit + (1.0 - filled) * market;
            when = at;
            shown = filled * l.stop_px
                + (1.0 - filled) * l.p_in * (1.0 + sd * (market + (MAKER_BPS + TAKER_BPS) * 1e-4));
        }
        (left_net, px, t_out) = (all, shown, when);
    }
    let mut taken = 0.0;
    let mut take = None;
    let part = b.take.as_ref().and_then(|t| match t.share {
        Some(share) => Some((t.price, share, &t.quals)),
        None => (half > 0.0).then_some((t.price, half, &t.quals)),
    });
    if let Some((price, share, quals)) = part {
        let mut left = size * share / l.p_in;
        let mut first = None;
        for &(at, c) in quals {
            if left <= 0.0 {
                break;
            }
            let got = (c * slice).min(left);
            left -= got;
            taken += got;
            first.get_or_insert(at);
            pieces.push((
                at,
                got * l.p_in,
                got * sd * (price - l.p_in) - got * (price + l.p_in) * MAKER,
            ));
        }
        take = first.map(|at| (taken * l.p_in, at, price, px));
    }
    let rest = (size - taken * l.p_in).max(0.0);
    pieces.push((t_out, rest, rest * left_net));
    if let Some((_, _, lim, rest_px)) = take {
        let qty = size / l.p_in;
        px = (taken * lim + (qty - taken) * rest_px) / qty;
    }
    Taken {
        at: 0,
        size,
        pnl: 0.0,
        px,
        t_out,
        dep: 0.0,
        take,
        beyond,
        why,
    }
}

/// The pieces of one lot of `size` $ counted alone, as a deposit that takes it would have them: `others` = the coins of its
/// position leaving with it, `half` the share of the setting's take, `slice` the part of each print an exit's limit may have.
#[must_use]
pub fn alone(l: &Lot, size: f64, others: f64, half: f64, slice: f64) -> Vec<Piece> {
    let mut pieces = Vec::new();
    if let Some(b) = &l.body {
        leave(l, b, (size, others), (half, slice), &mut pieces);
    }
    pieces
}

/// $ of the fees of a taken lot.
fn fees(l: &Lot, t: &Taken) -> f64 {
    l.sign() * (t.px - l.p_in) / l.p_in * t.size - t.pnl
}

pub struct Counting {
    pub taken: Vec<Taken>,
    /// every piece of every taken lot
    pub pieces: Vec<Piece>,
    /// when the closed result and the open losses ate the deposit: nothing is taken from then on
    pub dead: Option<i64>,
}

/// A piece still open and the part of its lot's worst loss it carries ($, 0 or less).
struct Open {
    piece: Piece,
    worst: f64,
}

/// What a money rule beyond `How` may change of one order (the size plan, `kb/task/TK-1125/size-plan.md`); `AsSet` changes nothing.
/// `at` is the lot's place in the list.
pub trait Rule {
    /// the leverage of the order of `t_in`, the setting's being `lev`
    fn lev(&mut self, _at: usize, _t_in: i64, lev: f64) -> f64 {
        lev
    }
    /// the working deposit the order is sized from
    fn deposit(&mut self, d: f64) -> f64 {
        d
    }
    /// the order as it goes to the market, $
    fn order(&mut self, _at: usize, _t_in: i64, want: f64) -> f64 {
        want
    }
    /// the $ of the order that stay after the size rules, of the `got` $ the tape could fill
    fn size(&mut self, _at: usize, b: &Body, got: f64) -> f64 {
        got * b.scale
    }
    /// the coins of the other lots of its position leaving at its moment
    fn others(&mut self, _at: usize, b: &Body) -> f64 {
        b.others
    }
    /// a lot was taken; `worst` = its worst $ while open (0 or less), `mine` = its pieces
    fn took(&mut self, _at: usize, _worst: f64, _mine: &[Piece]) {}
    /// a lot was turned away for want of deposit
    fn turned_away(&mut self, _at: usize) {}
}

/// The setting alone, as the page counts it.
pub struct AsSet;

impl Rule for AsSet {}

/// One grid's deposit over the lots of a period. `lots` in the order (grid, fill time, coin).
#[must_use]
pub fn deal(lots: &[Lot], how: &How, grid: u32) -> Counting {
    let order = lots
        .iter()
        .enumerate()
        .filter(|(_, l)| l.grid == grid)
        .map(|(at, _)| (at, 0));
    deal_ruled(lots, order, how, &mut AsSet)
}

/// One deposit over the lots `order` names, in its order, each moved in time by its ms (days drawn again in a new order).
#[must_use]
pub fn deal_ruled<R: Rule>(
    lots: &[Lot],
    order: impl Iterator<Item = (usize, i64)>,
    how: &How,
    rule: &mut R,
) -> Counting {
    let &How {
        period,
        lev: _,
        money,
        start,
        half,
        market,
    } = how;
    let mut out = Counting {
        taken: Vec::new(),
        pieces: Vec::new(),
        dead: None,
    };
    // the engine's fill-cap ledger, a coin
    let mut ledger: HashMap<u32, CapBook> = HashMap::new();
    let mut open: Vec<Open> = Vec::new();
    let mut dep = start;
    for (at, moved) in order {
        let Some(l) = lots.get(at) else { continue };
        let t_in = l.t_in + moved;
        let mut broke = None;
        open.retain(|h| {
            let closed = h.piece.0 <= t_in;
            if closed {
                dep += h.piece.2;
                if dep <= 0.0 && broke.is_none() {
                    broke = Some(h.piece.0);
                }
            }
            !closed
        });
        if dep <= 0.0 {
            out.dead = out.dead.or(broke).or(Some(t_in));
        }
        let d = match money {
            Money::Fixed => start,
            Money::Partial { .. } => dep.max(0.0),
            Money::Full { reinvest } => {
                let profit = dep - start;
                if reinvest < 1.0 && profit > 0.0 {
                    start + reinvest * profit
                } else {
                    dep.max(0.0)
                }
            }
        };
        let d = rule.deposit(d);
        let lev = rule.lev(at, t_in, how.lev);
        let want = (lev * d * 0.01 / (l.stop_share() + MAKER + TAKER)).min(lev * d);
        let want = match money {
            Money::Partial { cap } => want.min(cap * lev),
            _ => want,
        };
        let want = rule.order(at, t_in, want);
        let cap = ledger.entry(l.coin).or_default();
        cap.prune(t_in);
        let got = cap.grant(t_in, e8(l.p_in), l.sd > 0, true, want, l.usd);
        let Some(b) = &l.body else { continue };
        if out.dead.is_some() || !holds(period, b.month, l.t_in) {
            continue;
        }
        let size = rule.size(at, b, got);
        let size = market.map_or(size, |s| size.min(s * l.past));
        let held: f64 = open.iter().map(|h| h.piece.1).sum();
        if size <= 1e-9 {
            continue;
        }
        if held + size > lev * d + 1e-9 {
            rule.turned_away(at);
            continue;
        }
        let from = out.pieces.len();
        let slice = market.unwrap_or(1.0);
        let others = rule.others(at, b);
        let mut t = leave(l, b, (size, others), (half, slice), &mut out.pieces);
        if moved != 0 {
            t.t_out += moved;
            for p in out.pieces.iter_mut().skip(from) {
                p.0 += moved;
            }
        }
        let mine = out.pieces.get(from..).unwrap_or_default();
        (t.at, t.dep, t.pnl) = (at, d, mine.iter().map(|p| p.2).sum());
        let worst = (b.mae / 100.0 * t.size - fees(l, &t)).min(t.pnl).min(0.0);
        open.extend(mine.iter().map(|&piece| Open {
            piece,
            worst: worst * piece.1 / t.size,
        }));
        rule.took(at, worst, mine);
        out.taken.push(t);
        if dep + open.iter().map(|h| h.worst).sum::<f64>() <= 0.0 {
            out.dead = Some(t_in);
        }
    }
    if out.dead.is_none() && dep + open.iter().map(|h| h.piece.2).sum::<f64>() <= 0.0 {
        out.dead = open.iter().map(|h| h.piece.0).max();
    }
    out
}

/// A count as a number.
#[must_use]
pub fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// Risk to reward: the mean $ of a winning lot over the mean $ of a losing one; 0 without both.
#[must_use]
pub fn reward(c: &Counting) -> f64 {
    let (mut won, mut wins, mut lost, mut losses) = (0.0, 0, 0.0, 0);
    for t in &c.taken {
        if t.pnl > 0.0 {
            won += t.pnl;
            wins += 1;
        } else {
            lost -= t.pnl;
            losses += 1;
        }
    }
    if wins == 0 || losses == 0 || lost <= 0.0 {
        return 0.0;
    }
    (won / count(wins)) / (lost / count(losses))
}

/// The largest fall of the closed $, and the largest as a share (%) of `start` + the peak it fell from (`grown`), else of `start`.
#[must_use]
pub fn falls(pieces: &[Piece], start: f64, grown: bool) -> (f64, f64) {
    let mut v: Vec<(i64, f64)> = pieces.iter().map(|p| (p.0, p.2)).collect();
    v.sort_by_key(|x| x.0);
    let (mut cum, mut top, mut dd, mut share) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
    for (_, pnl) in v {
        cum += pnl;
        top = top.max(cum);
        dd = dd.max(top - cum);
        let base = if grown { start + top } else { start };
        share = share.max((top - cum) / base * 100.0);
    }
    (dd, share)
}

/// The largest order of a counting, $.
#[must_use]
pub fn largest(c: &Counting) -> f64 {
    c.taken.iter().map(|t| t.size).fold(0.0, f64::max)
}

/// The lots whose exit reaches past the stored book.
#[must_use]
pub fn past_book(c: &Counting) -> usize {
    c.taken.iter().filter(|t| t.beyond).count()
}

/// A counting as the page reads it. A row: coin, entry ms, long, $ of the order, $ result, exit price, best and worst $, the
/// deposit at the entry, the $ at the tape's price, the exit ms, the take `[ms, price, $, the rest's price]` or null, the list's
/// own (1) or the still line's (0), and why the rest left (`Taken::why`).
#[must_use]
pub fn json(c: &Counting, lots: &[Lot], coins: &[String]) -> String {
    let mut out = format!(
        "{{\"max_order\":{:.2},\"beyond\":{},\"dead\":{},",
        largest(c),
        past_book(c),
        c.dead.is_some()
    );
    if let Some(t) = c.dead {
        let _ = write!(out, "\"dead_at\":{t},");
    }
    out.push_str("\"rows\":[");
    let mut first = true;
    for t in &c.taken {
        let Some((l, b)) = lots.get(t.at).and_then(|l| l.body.as_ref().map(|b| (l, b))) else {
            continue;
        };
        if !std::mem::take(&mut first) {
            out.push(',');
        }
        let fees = fees(l, t);
        let name = usize::try_from(l.coin)
            .ok()
            .and_then(|i| coins.get(i))
            .map_or("", String::as_str);
        let _ = write!(
            out,
            "[\"{name}\",{},{},{:.4},{:.6},{},{:.4},{:.4},{:.2},{:.4},{},",
            l.t_in,
            u8::from(l.sd > 0),
            t.size,
            t.pnl,
            t.px,
            b.mfe / 100.0 * t.size - fees,
            b.mae / 100.0 * t.size - fees,
            t.dep,
            t.size * b.tape / l.size,
            t.t_out,
        );
        match t.take {
            Some((usd, at, px, rest)) => {
                let _ = write!(out, "[{at},{px},{usd:.4},{rest}]");
            }
            None => out.push_str("null"),
        }
        let _ = write!(out, ",{},{}]", u8::from(b.listed), t.why);
    }
    out.push_str("]}");
    out
}
