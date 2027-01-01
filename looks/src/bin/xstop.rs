//! TK-1129 `kb/task/TK-1129/stop-limit.md`, H-658: version 4's entry as a conditional `STOP` order with a limit price that
//! already lies inside the exchange, so the bounce itself puts our limit at the edge. Owner: «Ну в общем идеи чтобы хоть чут
//! снизить очереди есть? Может виды заявок? Ищи что то».
//!
//! `xstop s1|s2|q|r2 OUT FIRST LAST THREADS SYMBOLS ROOTS [TABLES...]` - one piece of days (epoch days, GMT+4): lot tables for
//! `alpha-rows` in OUT/<arm>-x<exit flight>/ and the counts in OUT/count-<piece>.tsv. TABLES (s1) = version 4's stored lot
//! and send tables of 4 ms, for the age of the extreme.
//! `xstop sum COUNTS...` - the pieces' counts added by span of days.
//!
//! Every arm sells by the study readers' one exit model (`xtape`). An order is filled as version 4's is (a later ms with a
//! print past our price and a taker who meets us), refused by the last print at its arrival, and is not sent twice.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use alpha::breakout::xgrid::xcols::date_of_day;
use alpha::wickwalk::num::f64_from_i64;
use alpha_rows::table::{Lot, Sends, Stream, Table};
use anyhow::{bail, Context, Result};

#[path = "../xjoin.rs"]
mod xjoin;
#[path = "../xrobot.rs"]
mod xrobot;
#[path = "../xsplit.rs"]
mod xsplit;
#[path = "../xtape.rs"]
mod xtape;
use xtape::{
    blows, class, colour, dollars, exits, extreme, matching, save, walk, Blow, Entry, Ground, Tape,
    DAY_MS, EXIT_MACD, GRIDS, MAKER, TAKER,
};

/// The MACD of the order's life (spec 12.1).
const LIFE_MACD: (u32, u32, u32) = (6, 52, 21);
const ORDER_MS: i64 = 1_000;
/// The news of a fill, ms.
const NEWS_MS: i64 = 4;
/// At most one change of an order in this many ms.
const SPACING_MS: i64 = 10;
const BOUNCE_MS: i64 = 600_000;
/// The exits' flights of every arm, ms.
const EXITS: [i64; 2] = [4, 8];
/// S1: how long after its print an order is alive; how long after the touch its limit is in the book.
const ALIVE: [i64; 2] = [7, 15];
const AFTER: [i64; 3] = [0, 2, 11];
/// The ordinary send's flight, where no stop served the bounce.
const FLIGHTS: [i64; 2] = [4, 11];
/// S2: points before the level at which it is sent (x 10), its order's alive time and the cancel's.
const AHEAD: [i64; 2] = [10, 19];
const AHEAD_ALIVE: i64 = 7;
const CANCEL: [i64; 2] = [7, 15];
/// S2's levels, x 10 %: 5, 5.5 ... 20.
const LEVEL_FIRST: i64 = 50;
const LEVEL_STEP: i64 = 5;
const LEVELS: i64 = 31;

/// The one fill the count removes by hand (spec 0.3): a broken print of BABYUSDT on 5 June.
fn broken(coin: &str, fill: i64) -> bool {
    coin == "BABYUSDT" && (fill - 1_780_651_800_842).abs() <= 1_500
}

/// The price has come 2 % back from the extreme `x` (whole numbers: exactly 2 % counts).
fn back(p: i64, x: i64, sd: i8) -> bool {
    if sd > 0 {
        p * 100 >= x * 102
    } else {
        p * 100 <= x * 98
    }
}

fn beyond(p: i64, x: i64, sd: i8) -> bool {
    if sd > 0 {
        p < x
    } else {
        p > x
    }
}

/// Version 4's limit, 0.05 % short of the extreme, on the step, rounded towards it.
fn edge(x: f64, step: i64, sd: i8) -> f64 {
    let st = f64_from_i64(step.max(1));
    if sd > 0 {
        (x * 1.000_5 / st + 1e-9).floor() * st
    } else {
        (x * 0.999_5 / st - 1e-9).ceil() * st
    }
}

/// A limit in the book from `arrive`.
enum Fill {
    Refused,
    Unfilled,
    /// (ms, the first print past our price)
    At(i64, usize),
}

fn find_fill(tape: &Tape, level: f64, arrive: i64, until: i64, sd: i8) -> Fill {
    let sgn = f64::from(sd);
    let after = tape.at(arrive + 1);
    if after == 0 || sgn * (tape.px(after - 1) - level) <= 0.0 {
        return Fill::Refused;
    }
    let sold = sd > 0;
    let mut k = after;
    while k < tape.t.len() && tape.ms(k) <= until {
        let ms = tape.ms(k);
        let mut end = k;
        let (mut past, mut met) = (None, false);
        while end < tape.t.len() && tape.ms(end) == ms {
            if past.is_none() && sgn * (tape.px(end) - level) < 0.0 {
                past = Some(end);
            }
            met |= tape.maker(end) == sold && sgn * (tape.px(end) - level) <= 0.0;
            end += 1;
        }
        if let (Some(x), true) = (past, met) {
            return Fill::At(ms, x);
        }
        k = end;
    }
    Fill::Unfilled
}

/// The fill is over 1 % past the stick's final end (the furthest price before 2 % back, a minute at most).
fn flying(tape: &Tape, j: usize, x: usize, level: f64, sd: i8) -> bool {
    let fill = tape.ms(x);
    let mut last = extreme(tape, j, x, sd);
    let mut m = x;
    while m < tape.t.len() && tape.ms(m) <= fill + 60_000 {
        let p = tape.e8(m);
        if beyond(p, last, sd) {
            last = p;
        }
        if back(p, last, sd) {
            break;
        }
        m += 1;
    }
    f64::from(sd) * (level - f64_from_i64(last)) > 0.01 * f64_from_i64(last)
}

/// Version 4's bounce: the first ms after the blow's print that ends 2 % back with no new extreme after the print that was.
#[derive(Clone, Copy)]
struct Bounce {
    /// the last print of the ms
    k: usize,
    t: i64,
    ext: i64,
    ext_ms: i64,
}

/// The extreme of the prints `j..=i` and the ms of the print that first made it.
fn extreme_at(tape: &Tape, j: usize, i: usize, sd: i8) -> (i64, i64) {
    let x = extreme(tape, j, i, sd);
    let at = (j..=i).find(|&k| tape.e8(k) == x).unwrap_or(j);
    (x, tape.ms(at))
}

fn bounce(tape: &Tape, b: Blow) -> Option<Bounce> {
    let (mut ext, mut ext_ms) = extreme_at(tape, b.j, b.i, b.sd);
    let t5 = tape.ms(b.i);
    let mut seen = false;
    let mut k = b.i + 1;
    // the blow's own ms may end in the bounce
    while k < tape.t.len() && tape.ms(k) <= t5 + BOUNCE_MS {
        let p = tape.e8(k);
        if beyond(p, ext, b.sd) {
            (ext, ext_ms, seen) = (p, tape.ms(k), false);
        } else if back(p, ext, b.sd) {
            seen = true;
        }
        if tape.ms(k + 1) != tape.ms(k) {
            if seen && back(p, ext, b.sd) {
                return Some(Bounce {
                    k,
                    t: tape.ms(k),
                    ext,
                    ext_ms,
                });
            }
            seen = false;
        }
        k += 1;
    }
    None
}

/// What is kept of a stick: the ends of the order's life and the colour exits' decisions, both costly.
struct Stick<'a> {
    tape: &'a Tape,
    b: Blow,
    rp: f64,
    step: i64,
    still: bool,
    coin: &'a str,
    ends: HashMap<(i64, i64), i64>,
    exits: HashMap<(i64, i64), i64>,
}

impl Stick<'_> {
    /// The last ms of an order's life for an extreme of `ext_ms`, on the grid's bars.
    fn end(&mut self, ext_ms: i64, off: i64) -> i64 {
        let (tape, sd) = (self.tape, f64::from(self.b.sd));
        *self
            .ends
            .entry((ext_ms, off))
            .or_insert_with(|| colour(tape, ext_ms, sd, off, LIFE_MACD) + NEWS_MS)
    }

    /// The order's $ filled at print `x`: 5 $ at the stop, 500 at most, the takers who met us.
    fn entry(&self, level: f64, sent_ext: f64, send: i64, arrive: i64, x: usize) -> Entry {
        let sd = f64::from(self.b.sd);
        let s = (0.25 * (sent_ext / self.rp - 1.0).abs()).clamp(0.003, 0.05);
        let fill = self.tape.ms(x);
        let size = (5.0 / (s + MAKER + TAKER)).min(500.0).min(matching(
            self.tape,
            fill,
            self.b.sd > 0,
            level,
            sd,
        ));
        Entry {
            sd: self.b.sd,
            send,
            arrive,
            fill,
            from: x,
            p_in: level,
            size,
            s,
            still: self.still,
            fee_in: MAKER,
        }
    }

    /// The lot of one grid at both exits' flights, and its $.
    fn sell(&mut self, e: &Entry, grid: u32, off: i64) -> [(Lot, f64); 2] {
        let (tape, sd) = (self.tape, f64::from(e.sd));
        let decide = *self
            .exits
            .entry((e.fill, off))
            .or_insert_with(|| colour(tape, e.fill, sd, off, EXIT_MACD));
        EXITS.map(|x| {
            let lot = exits(
                tape,
                e,
                Ground { step: self.step, x },
                self.coin,
                grid,
                decide,
            );
            let usd = dollars(&lot);
            (lot, usd)
        })
    }
}

#[derive(Default)]
struct Out {
    /// (arm, exit flight) -> lots
    lots: BTreeMap<(String, i64), Vec<Lot>>,
    /// a count's key -> (count, $ at exit 4, $ at exit 8)
    said: BTreeMap<String, (u64, f64, f64)>,
    /// round 2: an arm's worst fall of one stick, $
    worst: BTreeMap<String, f64>,
    /// round 2: (g, alive) -> the ms of every order sent
    sent: BTreeMap<(i64, i64), Vec<i64>>,
}

impl Out {
    fn say(&mut self, key: String) {
        self.said.entry(key).or_default().0 += 1;
    }

    /// A grid's lot into the arm's tables; its $ are a quarter of the four grids' mean.
    fn lot(&mut self, arm: &str, src: &str, fly: bool, sd: i8, sold: [(Lot, f64); 2]) {
        let said = self
            .said
            .entry(format!(
                "fill\t{arm}\t{}\t{src}\t{}",
                side(sd),
                u8::from(fly)
            ))
            .or_default();
        said.0 += 1;
        for ((lot, usd), x) in sold.into_iter().zip(EXITS) {
            if x == EXITS[0] {
                said.1 += usd / 4.0;
            } else {
                said.2 += usd / 4.0;
            }
            self.lots.entry((arm.to_owned(), x)).or_default().push(lot);
        }
    }

    /// One limit sent at `send`, in the book at `arrive`, for an extreme `ext`: every grid's lot.
    /// `at`: the send's ms and the ms the limit is in the book; `of`: the extreme it answers and the ms that made it.
    fn limit(&mut self, st: &mut Stick, arm: &str, src: &str, at: (i64, i64), of: (f64, i64)) {
        let ((send, arrive), (ext, ext_ms)) = (at, of);
        let (tape, sd) = (st.tape, st.b.sd);
        let level = edge(ext, st.step, sd);
        let found = find_fill(tape, level, arrive, arrive + ORDER_MS, sd);
        let (fill, x) = match found {
            Fill::Refused => return self.say(format!("refused\t{arm}\t{}\t{src}", side(sd))),
            Fill::Unfilled => return self.say(format!("unfilled\t{arm}\t{}\t{src}", side(sd))),
            Fill::At(fill, x) => (fill, x),
        };
        let fly = flying(tape, st.b.j, x, level, sd);
        let e = st.entry(level, ext, send, arrive, x);
        if e.size < 5.0 || broken(st.coin, fill) {
            return;
        }
        for (grid, off) in GRIDS {
            if fill <= st.end(ext_ms.max(st.tape.ms(st.b.i)), off) {
                let sold = st.sell(&e, grid, off);
                self.lot(arm, src, fly, sd, sold);
            }
        }
    }
}

fn side(sd: i8) -> &'static str {
    if sd > 0 {
        "long"
    } else {
        "short"
    }
}

/// A conditional order on its way or standing: alive after `accept`, for the extreme `ext`.
#[derive(Clone, Copy)]
struct Order {
    accept: i64,
    ext: i64,
    ext_ms: i64,
}

/// S1's stops alive `place` ms after their print: the order the touching print fired, if one did before version 4's bounce.
fn plain(tape: &Tape, b: Blow, v: Bounce, place: i64) -> Option<(i64, Order)> {
    let (mut ext, mut ext_ms) = extreme_at(tape, b.j, b.i, b.sd);
    let t5 = tape.ms(b.i);
    let mut pending = vec![Order {
        accept: t5 + place,
        ext,
        ext_ms,
    }];
    let (mut live, mut sent, mut dirty) = (None::<Order>, t5, false);
    for k in b.i + 1..=v.k {
        let (t, p) = (tape.ms(k), tape.e8(k));
        // the change held back by the spacing leaves with the extreme known then
        if dirty && sent + SPACING_MS < t {
            sent += SPACING_MS;
            dirty = false;
            pending.push(Order {
                accept: sent + place,
                ext,
                ext_ms,
            });
        }
        // an order is taken if its trigger is still ahead of the price; the old one is cancelled then
        while pending.first().is_some_and(|o| o.accept < t) {
            let o = pending.remove(0);
            let at = tape.at(o.accept + 1).saturating_sub(1);
            if !back(tape.e8(at), o.ext, b.sd) {
                live = Some(o);
            }
        }
        if beyond(p, ext, b.sd) {
            (ext, ext_ms) = (p, t);
            if t >= sent + SPACING_MS {
                sent = t;
                dirty = false;
                pending.push(Order {
                    accept: t + place,
                    ext,
                    ext_ms,
                });
            } else {
                dirty = true;
            }
        } else if back(p, ext, b.sd) {
            if let Some(o) = live.filter(|o| back(p, o.ext, b.sd)) {
                return Some((t, o));
            }
        }
    }
    None
}

fn s1(st: &mut Stick, out: &mut Out) {
    let (tape, b) = (st.tape, st.b);
    let Some(v) = bounce(tape, b) else {
        return out.say(format!("stick\t{}\tno bounce", side(b.sd)));
    };
    // a bounce after the order's life sends nothing (the grids differ by a bar's edge: the first grid's)
    let off0 = GRIDS.first().map_or(0, |g| g.1);
    // the life starts at the blow's print where the extreme is older (spec 12.2)
    let t5 = tape.ms(b.i);
    let dead = v.t > st.end(v.ext_ms.max(t5), off0);
    for f in FLIGHTS {
        if !dead {
            out.limit(
                st,
                &format!("m-{f}"),
                "send",
                (v.t, v.t + f),
                (f64_from_i64(v.ext), v.ext_ms),
            );
        }
    }
    for place in ALIVE {
        let fired = plain(tape, b, v, place).filter(|(t, o)| *t <= st.end(o.ext_ms.max(t5), off0));
        let how = match (&fired, dead) {
            (Some((t, _)), _) if *t < v.t => "stop before v4",
            (Some(_), _) => "stop",
            (None, false) => "send",
            (None, true) => "dead",
        };
        out.say(format!("plain\t{place}\t{}\t{how}", side(b.sd)));
        for d in AFTER {
            for f in FLIGHTS {
                let arm = format!("s1-{place}-{d}-{f}");
                if let Some((t, o)) = fired {
                    out.limit(
                        st,
                        &arm,
                        "stop",
                        (t, t + d),
                        (f64_from_i64(o.ext), o.ext_ms),
                    );
                } else if !dead {
                    out.limit(
                        st,
                        &arm,
                        "send",
                        (v.t, v.t + f),
                        (f64_from_i64(v.ext), v.ext_ms),
                    );
                }
            }
        }
    }
}

/// S2's control: version 4's ordinary send with its limit on the deepest S2 level the extreme reached, so that a shallower
/// price is told from a shorter wait.
fn grid(st: &mut Stick, out: &mut Out) {
    let (tape, b, rp) = (st.tape, st.b, st.rp);
    let Some(v) = bounce(tape, b) else {
        return out.say(format!("stick\t{}\tno bounce", side(b.sd)));
    };
    let off0 = GRIDS.first().map_or(0, |g| g.1);
    if v.t > st.end(v.ext_ms.max(tape.ms(b.i)), off0) {
        return;
    }
    let depth = f64::from(b.sd) * (rp - f64_from_i64(v.ext)) / rp * 1_000.0;
    let d = (0..LEVELS)
        .map(|n| LEVEL_FIRST + n * LEVEL_STEP)
        .take_while(|&d| f64_from_i64(d) <= depth + 1e-9)
        .last()
        .unwrap_or(LEVEL_FIRST);
    let e_d = level_price(rp, d, b.sd);
    for f in FLIGHTS {
        out.limit(
            st,
            &format!("q-{f}"),
            "send",
            (v.t, v.t + f),
            (e_d, v.ext_ms),
        );
    }
}

/// S2's level: waiting until `ready`, on its way, standing, or spent.
#[derive(Clone, Copy)]
enum Level {
    Idle(i64),
    Sent(i64),
    Live,
    Spent,
}

/// A limit of S2 that a trigger or the bounce put in the book, and until when it may fill.
struct Rest {
    d: i64,
    fired: i64,
    arrive: i64,
    cancel: i64,
    level: f64,
    ext: f64,
    src: &'static str,
    /// the ms its wave-end life starts from
    life: Option<i64>,
    /// (ms, print) of its fill on the tape, cancel aside
    fill: Option<(i64, usize)>,
}

fn level_price(rp: f64, d: i64, sd: i8) -> f64 {
    rp * (1.0 - f64::from(sd) * f64_from_i64(d) / 1_000.0)
}

/// Every limit S2 puts in the book on one stick, for sends `g` points / 10 ahead, book after `after` ms, cancel in `cancel`.
fn ahead(st: &mut Stick, v: Bounce, g: i64, after: i64, cancel: i64, flight: i64) -> Vec<Rest> {
    let (tape, b, rp) = (st.tape, st.b, st.rp);
    let sd = f64::from(b.sd);
    let off0 = GRIDS.first().map_or(0, |g| g.1);
    let mut levels: Vec<Level> = (0..LEVELS).map(|_| Level::Idle(i64::MIN)).collect();
    let mut rests: Vec<Rest> = Vec::new();
    // the reached level nearest to the extreme keeps its limit
    let mut kept: Option<usize> = None;
    let (mut ext, mut ext_ms) = extreme_at(tape, b.j, b.j, b.sd);
    let t5 = tape.ms(b.i);
    for k in b.j + 1..tape.t.len() {
        let (t, p) = (tape.ms(k), tape.e8(k));
        if t > v.t + ORDER_MS {
            break;
        }
        let price = f64_from_i64(p);
        for (n, slot) in (0..LEVELS).zip(levels.iter_mut()) {
            let d = LEVEL_FIRST + n * LEVEL_STEP;
            let e_d = level_price(rp, d, b.sd);
            let touched = |p: f64| sd * (p - e_d * (1.0 + sd * 0.02)) >= -e_d * 1e-12;
            match *slot {
                Level::Sent(accept) if accept < t => {
                    // -2021: the price is at the trigger already
                    *slot = if touched(tape.px(k - 1)) {
                        Level::Idle(accept)
                    } else {
                        Level::Live
                    };
                }
                _ => {}
            }
            if !matches!(*slot, Level::Live) || !touched(price) {
                continue;
            }
            if t > t5 && t > st.end(ext_ms.max(t5), off0) {
                *slot = Level::Idle(t + SPACING_MS);
                continue;
            }
            let reached = sd * (f64_from_i64(ext) - e_d) <= e_d * 1e-12;
            let level = edge(e_d, st.step, b.sd);
            let arrive = t + after;
            let fill = match find_fill(tape, level, arrive, arrive + ORDER_MS, b.sd) {
                Fill::At(ms, x) => Some((ms, x)),
                _ => None,
            };
            let mut until = arrive + cancel;
            let mut keep = false;
            if reached && kept.and_then(|i| rests.get(i)).is_none_or(|r| d > r.d) {
                if let Some(r) = kept.and_then(|i| rests.get_mut(i)) {
                    r.cancel = r.arrive.max(t) + cancel;
                }
                (keep, until) = (true, i64::MAX);
                kept = Some(rests.len());
            }
            *slot = if keep {
                Level::Spent
            } else {
                Level::Idle(until)
            };
            rests.push(Rest {
                d,
                fired: t,
                arrive,
                cancel: until,
                level,
                ext: e_d,
                src: if reached { "reached" } else { "unreached" },
                // before the blow's print the order has no life rule but its one second
                life: (t >= t5).then_some(ext_ms.max(t5)),
                fill,
            });
        }
        if beyond(p, ext, b.sd) {
            (ext, ext_ms) = (p, t);
        }
        // the sends: the price within g of the level and its trigger still ahead
        let fall = sd * (rp - price) / rp * 1_000.0;
        for (n, slot) in (0..LEVELS).zip(levels.iter_mut()) {
            let d = LEVEL_FIRST + n * LEVEL_STEP;
            let e_d = level_price(rp, d, b.sd);
            if let Level::Idle(ready) = *slot {
                if t >= ready
                    && t <= v.t
                    && fall >= f64_from_i64(d - g) - 1e-9
                    && sd * (price - e_d * (1.0 + sd * 0.02)) < 0.0
                {
                    *slot = Level::Sent(t + AHEAD_ALIVE);
                }
            }
        }
        // version 4's bounce with no level standing or fired at or under the extreme: the ordinary send
        if k == v.k {
            let depth = sd * (rp - f64_from_i64(v.ext)) / rp * 1_000.0;
            let served = (0..LEVELS).zip(levels.iter()).any(|(n, s)| {
                f64_from_i64(LEVEL_FIRST + n * LEVEL_STEP) <= depth + 1e-9
                    && matches!(s, Level::Live | Level::Spent)
            });
            if !served && v.t <= st.end(v.ext_ms.max(t5), off0) {
                let level = edge(f64_from_i64(v.ext), st.step, b.sd);
                let arrive = v.t + flight;
                let fill = match find_fill(tape, level, arrive, arrive + ORDER_MS, b.sd) {
                    Fill::At(ms, x) => Some((ms, x)),
                    _ => None,
                };
                rests.push(Rest {
                    d: 0,
                    fired: v.t,
                    arrive,
                    cancel: i64::MAX,
                    level,
                    ext: f64_from_i64(v.ext),
                    src: "send",
                    life: Some(v.ext_ms.max(t5)),
                    fill,
                });
            }
        }
    }
    rests
}

fn s2(st: &mut Stick, out: &mut Out) {
    let (tape, b) = (st.tape, st.b);
    let Some(v) = bounce(tape, b) else {
        return out.say(format!("stick\t{}\tno bounce", side(b.sd)));
    };
    for g in AHEAD {
        for after in AFTER {
            for cancel in CANCEL {
                for flight in FLIGHTS {
                    let arm = format!("s2-{g}-{after}-{cancel}-{flight}");
                    let mut rests = ahead(st, v, g, after, cancel, flight);
                    rests.retain(|r| r.fill.is_some_and(|(ms, _)| ms <= r.cancel));
                    rests.sort_by_key(|r| r.fill.map_or(i64::MAX, |f| f.0));
                    for (grid, off) in GRIDS {
                        let (mut total, mut first) = (0.0, None::<i64>);
                        for r in &rests {
                            let Some((fill, x)) = r.fill else { continue };
                            if broken(st.coin, fill)
                                || r.life.is_some_and(|l| fill > st.end(l, off))
                            {
                                continue;
                            }
                            // after the first fill the others are cancelled, and no new one is sent
                            if first.is_some_and(|f| {
                                r.fired > f + NEWS_MS || fill > f + NEWS_MS + cancel
                            }) {
                                continue;
                            }
                            let mut e = st.entry(r.level, r.ext, r.fired, r.arrive, x);
                            e.size = e.size.min(500.0 - total);
                            if e.size < 5.0 {
                                continue;
                            }
                            total += e.size;
                            first.get_or_insert(fill);
                            let fly = flying(tape, b.j, x, r.level, b.sd);
                            let sold = st.sell(&e, grid, off);
                            out.lot(&arm, r.src, fly, b.sd, sold);
                        }
                    }
                }
            }
        }
    }
}

/// Item 1: version 4's stored orders of 4 ms: (is a filled lot, coin, side, send ms).
type Seen = (bool, i8, i64);

/// The age of the extreme at the first print 2 % back from it, for an order version 4 sent at `send`.
fn age(tape: &Tape, five: &[Blow], sd: i8, send: i64) -> Option<i64> {
    let k = five.partition_point(|b| tape.ms(b.i) <= send);
    let b = five
        .get(..k)?
        .iter()
        .rev()
        .find(|b| b.sd == sd && send - tape.ms(b.i) <= 120_000)?;
    let upto = tape.at(send + 1).checked_sub(1)?;
    let x = extreme(tape, b.j, upto, sd);
    let at = (b.j..=upto).find(|&k| tape.e8(k) == x)?;
    let touch = (at.max(b.i) + 1..tape.t.len()).find(|&k| back(tape.e8(k), x, sd))?;
    Some(tape.ms(touch) - tape.ms(at))
}

struct Job<'a> {
    mode: &'a str,
    roots: Vec<PathBuf>,
    first: i64,
    last: i64,
    seen: &'a HashMap<String, Vec<Seen>>,
}

impl Job<'_> {
    fn mine(&self, t: i64) -> bool {
        (self.first..=self.last).contains(&(t + 4 * 3_600_000).div_euclid(DAY_MS))
    }

    fn coin(&self, coin: &str, out: &mut Out) {
        let seen = self.seen.get(coin).map(Vec::as_slice).unwrap_or_default();
        let mut quiet = [None; 2];
        let mut blocks = HashMap::new();
        walk(
            &self.roots,
            coin,
            (self.first - 1, self.last),
            |d, tape, (from, to), step| {
                let five = blows(tape, from, to, 5, &mut quiet);
                // the walk reads a day before the piece: an order is counted in its own piece only
                for &(lot, sd, send) in seen
                    .iter()
                    .filter(|s| s.2.div_euclid(DAY_MS) == d && self.mine(s.2))
                {
                    let kind = if lot { "filled" } else { "sends" };
                    let ms = age(tape, &five, sd, send).map_or(-1, |a| a.min(1_000));
                    out.say(format!("age\t{kind}\t{}\t{ms}", side(sd)));
                }
                if self.mode == "r2" {
                    let mine = |t| self.mine(t);
                    return xrobot::day(
                        coin,
                        tape,
                        (from, to),
                        step,
                        &five,
                        mine,
                        &mut blocks,
                        out,
                    );
                }
                for &b in &five {
                    let t5 = tape.ms(b.i);
                    if !self.mine(t5) {
                        continue;
                    }
                    let level = tape.px(b.j) * (1.0 - f64::from(b.sd) * 0.05);
                    let (listed, still) = class(tape, t5, level, step, b.sd);
                    if !listed && !still {
                        continue;
                    }
                    out.say(format!("stick\t{}\tseen", side(b.sd)));
                    let mut st = Stick {
                        tape,
                        b,
                        rp: tape.px(b.j),
                        step: step.max(1),
                        still: !listed,
                        coin,
                        ends: HashMap::new(),
                        exits: HashMap::new(),
                    };
                    match self.mode {
                        "s1" => s1(&mut st, out),
                        "s2" => s2(&mut st, out),
                        _ => grid(&mut st, out),
                    }
                }
            },
        );
    }
}

/// Version 4's sends and filled lots of the stored tables, one a stick's send (the four grids send together).
fn stored(tables: &[String]) -> Result<HashMap<String, Vec<Seen>>> {
    let mut by: HashMap<String, Vec<Seen>> = HashMap::new();
    for path in tables {
        let file = Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .context("a table's name")?;
        if file.starts_with("sends-") {
            for o in Sends::read(Path::new(path))?.orders {
                if o.stream == Stream::V4 {
                    by.entry(o.coin).or_default().push((false, o.sd, o.send));
                }
            }
        } else {
            for l in Table::read(Path::new(path))?.lots {
                if l.stream == Stream::V4 {
                    by.entry(l.coin).or_default().push((true, l.sd, l.send));
                }
            }
        }
    }
    for v in by.values_mut() {
        v.sort_unstable();
        v.dedup();
    }
    Ok(by)
}

fn run(mode: &str, a: &[String]) -> Result<()> {
    let [out, first, last, threads, symbols, roots, tables @ ..] = a else {
        bail!("usage: xstop s1|s2 OUT FIRST LAST THREADS SYMBOLS ROOTS [TABLES...]");
    };
    let out_dir = PathBuf::from(out);
    let (first, last): (i64, i64) = (first.parse()?, last.parse()?);
    let threads: usize = threads.parse()?;
    let symbols = std::fs::read_to_string(symbols).context("symbols")?;
    let mut coins: Vec<&str> = symbols
        .split([',', '\n', ' '])
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "LYNUSDT")
        .collect();
    coins.sort_unstable();
    coins.dedup();
    let seen = stored(tables)?;
    let job = Job {
        mode,
        roots: roots.split(',').map(PathBuf::from).collect(),
        first,
        last,
        seen: &seen,
    };
    let (next, all) = (AtomicUsize::new(0), Mutex::new(Vec::<(usize, Out)>::new()));
    std::thread::scope(|scope| {
        for _ in 0..threads.max(1) {
            scope.spawn(|| loop {
                let n = next.fetch_add(1, Ordering::Relaxed);
                let Some(coin) = coins.get(n) else { break };
                let mut out = Out::default();
                job.coin(coin, &mut out);
                if let Ok(mut v) = all.lock() {
                    v.push((n, out));
                }
            });
        }
    });
    let mut parts = all
        .into_inner()
        .map_err(|_| anyhow::anyhow!("a thread died"))?;
    parts.sort_by_key(|p| p.0);
    anyhow::ensure!(parts.len() == coins.len(), "a coin is missing");
    let mut sum = Out::default();
    for (_, p) in parts {
        for (k, v) in p.said {
            let s = sum.said.entry(k).or_default();
            *s = (s.0 + v.0, s.1 + v.1, s.2 + v.2);
        }
        for (k, v) in p.lots {
            sum.lots.entry(k).or_default().extend(v);
        }
        for (k, v) in p.worst {
            let w = sum.worst.entry(k).or_default();
            *w = w.min(v);
        }
        for (k, v) in p.sent {
            sum.sent.entry(k).or_default().extend(v);
        }
    }
    let ground = format!("{}_{}", date_of_day(first), date_of_day(last));
    let mut text = String::new();
    for (k, v) in &sum.said {
        let _ = writeln!(text, "{ground}\t{k}\t{}\t{}\t{}", v.0, v.1, v.2);
    }
    std::fs::create_dir_all(&out_dir)?;
    std::fs::write(out_dir.join(format!("count-{mode}-{ground}.tsv")), text)?;
    if mode == "r2" {
        let worst: String = sum
            .worst
            .iter()
            .map(|(arm, usd)| format!("{ground}\t{arm}\t{usd}\n"))
            .collect();
        std::fs::write(out_dir.join(format!("worst-{ground}.tsv")), worst)?;
        let orders = xrobot::orders(&mut sum.sent);
        std::fs::write(out_dir.join(format!("orders-{ground}.tsv")), orders)?;
    }
    for ((arm, x), lots) in sum.lots {
        let t = Table {
            ground: ground.clone(),
            first,
            days: usize::try_from(last - first + 1)?,
            flight: 4,
            lots,
            books: true,
        };
        save(&t, &out_dir.join(format!("{arm}-x{x}")))?;
    }
    Ok(())
}

/// The span of days a piece (its first day's `YYYY-MM-DD`) belongs to.
fn span(ground: &str) -> &'static str {
    match ground.get(..10).unwrap_or_default() {
        d if d < "2026-08-01" => "feb-jul",
        d if d < "2026-10-01" => "aug-sep",
        d if d < "2026-12-19" => "oct-18dec",
        _ => "late-dec",
    }
}

fn sum(files: &[String]) -> Result<()> {
    let mut by: BTreeMap<String, (u64, f64, f64)> = BTreeMap::new();
    for path in files {
        for line in std::fs::read_to_string(path)
            .with_context(|| path.clone())?
            .lines()
        {
            let cols: Vec<&str> = line.split('\t').collect();
            let [ground, key @ .., n, a, b] = cols.as_slice() else {
                bail!("{path}: {line}");
            };
            let s = by
                .entry(format!("{}\t{}", span(ground), key.join("\t")))
                .or_default();
            *s = (
                s.0 + n.parse::<u64>()?,
                s.1 + a.parse::<f64>()?,
                s.2 + b.parse::<f64>()?,
            );
        }
    }
    for (k, v) in by {
        println!("{k}\t{}\t{:.1}\t{:.1}", v.0, v.1, v.2);
    }
    Ok(())
}

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.split_first() {
        Some((mode, rest)) if ["s1", "s2", "q", "r2"].contains(&mode.as_str()) => run(mode, rest),
        Some((word, rest)) if word == "sum" => sum(rest),
        Some((word, rest)) if word == "split" => xsplit::split(rest),
        Some((word, rest)) if word == "scale" => xsplit::scale(rest),
        Some((word, rest)) if word == "join" => xjoin::join(rest),
        Some((word, rest)) if word == "ratio" => xjoin::ratio(rest),
        _ => bail!("xstop s1|s2|sum ..."),
    }
}

#[cfg(test)]
#[path = "../xstop_tests.rs"]
mod tests;
