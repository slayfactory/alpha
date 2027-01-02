//! TK-1129 H-666 (`kb/task/TK-1129/entry-early.md`, PS-1585): version 4's entry at a smaller give-back from the extreme, or a
//! limit further from it, on the real door. Owner: «попробуй поменять размер от 1 с небольшим шагом».
//!
//! A cell is the scenario `e<give-back, bp>d<distance, bp>` of `xdoor money` (`w6`: a crowded send waits 6 ms). Every cell,
//! today's `e200d5` included, is the prints' model of the send: the blow, the give-back, a post-only limit on the step, one
//! second of life; refused at arrival, it is sent again (spec 6.5). The exits are `money`'s, the exchange's stop at its level.
//! Lots: OUT/<cell>-lim-v4/. Counts: `cell name side|all month|all sent|refused|filled|flying`.

use alpha::breakout::xgrid::xcols::date_of_day;
use alpha::wickwalk::num::f64_from_i64;
use alpha_rows::table::{Lot, Stream};

use super::super::xtape::Tape;
use super::super::{
    beyond, extreme, extreme_at, find_fill, Blow, Entry, Out, Sale, Stick, BOUNCE_MS, DAY_MS, E8,
    GRIDS, MAKER, OURS, TAKER, WORD_MS,
};
use super::{Money, Scenario};

#[cfg(test)]
#[path = "entry_tests.rs"]
mod tests;

/// The give-backs of the cross, bp (200 = today's 2 %).
pub(super) const BACKS: [i64; 5] = [100, 125, 150, 175, 200];
/// The limit's distances from the extreme, bp (5 = today's 0.05 %).
pub(super) const DISTANCES: [i64; 4] = [5, 10, 20, 30];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Cell {
    /// the price's way back from the extreme that sends the order, bp of the extreme
    pub(super) back: i64,
    /// how far from the extreme, towards the price, the limit stands, bp of the extreme
    pub(super) distance: i64,
}

/// The price `p` has come `g` bp back from the extreme `x`.
fn back_by(p: i64, x: i64, sd: i8, g: i64) -> bool {
    if sd > 0 {
        p * 10_000 >= x * (10_000 + g)
    } else {
        p * 10_000 <= x * (10_000 - g)
    }
}

/// The limit `bp` from the extreme `x` towards the price, on the step, rounded towards the extreme (`edge` at 5 bp).
fn limit_at(x: f64, step: i64, sd: i8, bp: i64) -> f64 {
    let st = f64_from_i64(step.max(1));
    let moved = x * (1.0 + f64::from(sd) * f64_from_i64(bp) / 10_000.0);
    if sd > 0 {
        (moved / st + 1e-9).floor() * st
    } else {
        (moved / st - 1e-9).ceil() * st
    }
}

/// When to send and the extreme the order goes to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Send {
    t: i64,
    ext: i64,
    ext_ms: i64,
}

/// The sends a stick offers, in time: a ms that ends `g` bp back with no new extreme after it (spec 4.2); after a refusal
/// heard at `news`, at once if such a ms has ended since the latest extreme, else at the next one (6.5).
struct Sends<'a> {
    tape: &'a Tape,
    sd: i8,
    g: i64,
    k: usize,
    until: i64,
    ext: i64,
    ext_ms: i64,
    ended: bool,
}

impl<'a> Sends<'a> {
    fn new(tape: &'a Tape, b: Blow, g: i64) -> Self {
        let (ext, ext_ms) = extreme_at(tape, b.j, b.i, b.sd);
        Sends {
            tape,
            sd: b.sd,
            g,
            k: b.i + 1,
            until: tape.ms(b.i) + BOUNCE_MS,
            ext,
            ext_ms,
            ended: false,
        }
    }

    fn here(&self, t: i64) -> Send {
        Send {
            t,
            ext: self.ext,
            ext_ms: self.ext_ms,
        }
    }

    /// The first send at or after `news` (`i64::MIN`: the stick's first).
    fn next(&mut self, news: i64) -> Option<Send> {
        let (tape, sd) = (self.tape, self.sd);
        while self.k < tape.t.len() && tape.ms(self.k) <= self.until {
            let ms = tape.ms(self.k);
            if self.ended && ms > news && news > i64::MIN {
                return Some(self.here(news));
            }
            let mut seen = false;
            while self.k < tape.t.len() && tape.ms(self.k) == ms {
                let p = tape.e8(self.k);
                if beyond(p, self.ext, sd) {
                    (self.ext, self.ext_ms, self.ended, seen) = (p, ms, false, false);
                } else if back_by(p, self.ext, sd, self.g) {
                    seen = true;
                }
                self.k += 1;
            }
            let last = tape.e8(self.k - 1);
            if seen && back_by(last, self.ext, sd, self.g) {
                self.ended = true;
                if ms >= news {
                    return Some(self.here(ms));
                }
            }
        }
        (self.ended && news > i64::MIN && news <= self.until).then(|| self.here(news))
    }
}

/// A lot filled mid-stick: the price went over 1 % past our `level` before it came 2 % back (`xstop`'s `flying`).
fn flying(tape: &Tape, j: usize, x: usize, level: f64, sd: i8) -> bool {
    let fill = tape.ms(x);
    let mut last = extreme(tape, j, x, sd);
    let mut m = x;
    while m < tape.t.len() && tape.ms(m) <= fill + 60_000 {
        let p = tape.e8(m);
        if beyond(p, last, sd) {
            last = p;
        }
        if back_by(p, last, sd, 200) {
            break;
        }
        m += 1;
    }
    f64::from(sd) * (level - f64_from_i64(last)) > 0.01 * f64_from_i64(last)
}

/// What became of one send.
enum Sent {
    Refused,
    Unfilled,
    /// the fill's print, the limit's price
    Filled(usize, f64),
}

fn sent(tape: &Tape, level: f64, arrive: i64, sd: i8) -> Sent {
    let after = tape.at(arrive + 1);
    if after == 0 || f64::from(sd) * (tape.px(after - 1) - level) <= 0.0 {
        return Sent::Refused;
    }
    match find_fill(tape, level, arrive, sd) {
        Some(x) => Sent::Filled(x, level),
        None => Sent::Unfilled,
    }
}

/// The order of a fill: 5 $ at the stop (a quarter of the blow), 500 at most, the takers who met us; under 5 $ is no order.
fn entry(st: &Stick, s: Send, arrive: i64, x: usize, level: f64) -> Option<Entry> {
    let (tape, sd) = (st.tape, st.b.sd);
    let share = st.share_of(f64_from_i64(s.ext));
    let fill = tape.ms(x);
    let size = (5.0 / (share + MAKER + TAKER))
        .min(500.0)
        .min(super::super::matching(
            tape,
            fill,
            sd > 0,
            level,
            f64::from(sd),
        ));
    // the one fill the count removes by hand (spec 0.3): a broken print of BABYUSDT on 5 June
    let broken = st.coin == "BABYUSDT" && (fill - 1_780_651_800_842).abs() <= 1_500;
    (size >= 5.0 && !broken).then_some(Entry {
        sd,
        send: s.t,
        arrive,
        fill,
        from: x,
        p_in: level,
        size,
        s: share,
        still: st.still,
        fee_in: MAKER,
    })
}

impl Money<'_> {
    /// Version 4's stick in every cell.
    pub(super) fn cells(&self, st: &mut Stick, out: &mut Out) {
        for s in self.scenarios {
            if let Some(c) = s.cell {
                self.cell(s, c, st, out);
            }
        }
    }

    fn cell(&self, s: &Scenario, c: Cell, st: &mut Stick, out: &mut Out) {
        let (tape, sd) = (st.tape, st.b.sd);
        let mut sends = Sends::new(tape, st.b, c.back);
        let Some(mut send) = sends.next(i64::MIN) else {
            return;
        };
        if !self.mine(send.t) {
            return;
        }
        let side = if sd > 0 { "long" } else { "short" };
        let month = date_of_day((send.t + 4 * 3_600_000).div_euclid(DAY_MS));
        let month = month.get(..7).unwrap_or(&month).to_owned();
        let name = s.name.as_str();
        let say = |out: &mut Out, what: &str| {
            for side in [side, "all"] {
                for month in [month.as_str(), "all"] {
                    out.say(&format!("cell\t{name}\t{side}\t{month}\t{what}"), 1);
                }
            }
        };
        let t5 = tape.ms(st.b.i);
        let off0 = GRIDS.first().map_or(0, |g| g.1);
        loop {
            let from = send.ext_ms.max(t5);
            if send.t > st.end(from, off0) {
                return;
            }
            let arrive = send.t + s.entry.wait(tape, send.t);
            let level = limit_at(f64_from_i64(send.ext), st.step, sd, c.distance);
            say(out, "sent");
            match sent(tape, level, arrive, sd) {
                Sent::Refused => {
                    say(out, "refused");
                    let Some(again) = sends.next(arrive + WORD_MS) else {
                        return;
                    };
                    send = again;
                }
                Sent::Unfilled => return,
                Sent::Filled(x, level) => {
                    say(out, "filled");
                    let Some(e) = entry(st, send, arrive, x, level) else {
                        return;
                    };
                    if flying(tape, st.b.j, x, level, sd) {
                        say(out, "flying");
                    }
                    for (grid, off) in GRIDS {
                        if e.fill <= st.end(from, off) {
                            for lot in sell(s, st, &e, (grid, off)) {
                                let key = format!("{}-lim-v4", s.name);
                                out.lots.entry(key).or_default().push(lot);
                            }
                        }
                    }
                    return;
                }
            }
        }
    }
}

/// The lot of one grid by each arm of the cell (one: the exchange's stop at its level).
fn sell(s: &Scenario, st: &mut Stick, e: &Entry, grid: (u32, i64)) -> Vec<Lot> {
    let decide = st.decide(e.fill, grid.1);
    let sale = Sale {
        tape: st.tape,
        e,
        step: f64_from_i64(st.step),
        decide,
        fees: OURS,
    };
    s.plan
        .arms
        .iter()
        .map(|arm| {
            let (mut lot, _) = s.plan.lot(arm, &sale, st.coin, grid.0);
            lot.stream = Stream::V4;
            debug_assert!((lot.p_in - e.p_in / E8).abs() < 1e-12);
            lot
        })
        .collect()
}
