//! TK-1129 `kb/task/TK-1129/late-exits.md`: round 3's lots (version 4, the crowd's door) when our news is late, and the cures.
//! Owner: «Надо просчитать риски роста бекпрешура и других метрик расширяющих ртт и как их либо избежать либо частично
//! нивелировать хотяб». Late news delays what needs it: the MACD colour's sale, the market sale of the stop limit's rest after
//! 100 ms, our own stop (today's bot), the word of a fill and of a rejection. The stop standing on the exchange is not late.
//!
//! `xdoor late OUT FIRST LAST THREADS SYMBOLS ROOTS STOPS E4... -- E11...` (the arguments of `run`): lot tables in OUT/<arm>/
//! and OUT/late-<piece>.tsv. `xdoor late-sum late-*.tsv` - by arm, span and side: lots, $, the worst lot, and the lots whose stop
//! did not stand yet or was not filled.
//!
//! Arms: `own<ms>[a|b]` our own sale as the stop, `ex<ms>[a|b]` the exchange's limit stop; `a` = news late always, `b` = only in
//! busy minutes (sends on 5 coins and more). On `ex`, busy minutes: `noent<ms>` no entry in them, `entry<ms>` the entry of them
//! sent late too (the prints' model), `sell<M>-<ms>` the lot sold at once when the news has been late for M ms, `rest<R>-<ms>` the
//! MACD's sale as a limit at the decision's price for R ms. `own0` / `ex0` = round 3's `own` / `rules` (the control).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use alpha::wickwalk::num::f64_from_i64;
use alpha_rows::table::{Exit, Lot, Stream, Table};
use anyhow::{bail, Context, Result};

use super::maker::{self, Maker, Met};
use super::parts::{self, Parts};
use super::{
    date_of_day, dollars, each, engine, span, stops, Bounce, Door, Entry, Job, Out, Sale, Stick,
    DAY_MS, DOOR, GRIDS, MAKER, OURS, REST_MS, TAKER, VENUE, WORD_MS,
};

#[cfg(test)]
#[path = "late_tests.rs"]
mod tests;

const MINUTE_MS: i64 = 60_000;
/// A busy minute has sends on this many coins and more (`queues.md`'s `busy=5`).
const BUSY_COINS: usize = 5;
/// A stick's order that filled later than this is not counted among a minute's sends (`alpha-rows`' `LIFE`).
const STICK_LIFE_MS: i64 = 20;
const LATE: [i64; 4] = [16, 65, 250, 1_000];
const AT_ONCE: [i64; 3] = [0, 1_000, 5_000];
const REST: [i64; 2] = [1_000, 10_000];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Cure {
    Nothing,
    NoEntry,
    Entry,
    /// the lot sold at once when the news has been late this long
    Sell(i64),
    /// the MACD's sale as a limit resting this long
    Rest(i64),
    /// no lateness of the stop: it stands from the start and its rest is sold at the calm door
    Free,
    /// the MACD's sale asks a maker's price first (`xdoor/maker.rs`)
    Maker(Maker),
    /// every colour lot filled at that price at once, and the base plus 1 bp: the measures of the ceiling
    Ceiling,
    Bp,
    /// the MACD's sale in parts (`xdoor/parts.rs`)
    Parts(Parts),
    /// H-662 and the dead line: where the stop on the exchange stands and how long our own sale of a touch does not come
    Far(Far),
}

/// `bps` of the price beyond the level (0 = at the level); `silent` ms our own sale of a touch is late.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Far {
    pub bps: i64,
    pub silent: i64,
}

/// A stop on the exchange stands this long after the signal (live `NEW` stamps 5 - 53 ms, middle about 9).
const STAND_MS: i64 = 9;

/// When our program, its line dead, hears again: `heard` on a dead-line arm, else it holds nothing back.
fn dead_till(a: &Late, heard: i64) -> i64 {
    match a.cure {
        Cure::Far(f) if f.silent > 0 => heard,
        _ => 0,
    }
}

/// When the stop on the exchange of a lot stands: the exact 11 ms pass stamps its send 3 ms after the signal (its wait is 8).
fn stands(e: &Entry) -> i64 {
    let signal = if e.arrive - e.send == 8 {
        e.send - 3
    } else {
        e.send
    };
    signal + STAND_MS
}
/// What a reader's lot says of its exit in `market.t`, read by `xdoor anchor`: the stop on the exchange sold at its level (the
/// price is the level's: no engine difference); or it closed the lot lower (only a worse difference is the engine's).
pub(super) const AT_LEVEL: i64 = -1;
pub(super) const BELOW: i64 = -2;
/// A net this close under the level's is the level's.
const NEAR: f64 = 2e-5;

pub(super) struct Late {
    pub name: String,
    pub exchange: bool,
    pub ms: i64,
    pub busy_only: bool,
    pub cure: Cure,
    /// the exchange's own fees instead of ours
    pub venue: bool,
}

fn arms() -> Vec<Late> {
    let arm = |name: String, exchange, ms, busy_only, cure| Late {
        name,
        exchange,
        ms,
        busy_only,
        cure,
        venue: false,
    };
    // the two controls first: they are every other arm's base
    let mut out = vec![
        arm("own0".into(), false, 0, false, Cure::Nothing),
        arm("ex0".into(), true, 0, false, Cure::Nothing),
        arm("entry0".into(), true, 0, true, Cure::Entry),
    ];
    for ms in LATE {
        for (stop, exchange) in [("own", false), ("ex", true)] {
            for (scope, busy) in [("a", false), ("b", true)] {
                let name = format!("{stop}{ms}{scope}");
                out.push(arm(name, exchange, ms, busy, Cure::Nothing));
            }
        }
        out.push(arm(format!("noent{ms}"), true, ms, true, Cure::NoEntry));
        out.push(arm(format!("entry{ms}"), true, ms, true, Cure::Entry));
        for m in AT_ONCE {
            out.push(arm(format!("sell{m}-{ms}"), true, ms, true, Cure::Sell(m)));
        }
        for r in REST {
            out.push(arm(format!("rest{r}-{ms}"), true, ms, true, Cure::Rest(r)));
        }
    }
    out
}

/// (arm, day, coin, side, send)
pub type Sent = (String, i64, String, i8, i64);

/// The lots of a class: how many, their $, the same lots' $ with no lateness, the worst one.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Class {
    n: u32,
    usd: f64,
    base: f64,
    worst: f64,
}

impl Class {
    fn lot(&mut self, usd: f64, base: f64) {
        self.n += 1;
        self.usd += usd;
        self.base += base;
        self.worst = self.worst.min(usd);
    }

    fn add(&mut self, o: &Class) {
        self.n += o.n;
        self.usd += o.usd;
        self.base += o.base;
        self.worst = self.worst.min(o.worst);
    }
}

/// What a send's lots made: all of them, those whose stop did not stand yet, those whose stop limit was not filled.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Made {
    all: Class,
    rejected: Class,
    unfilled: Class,
}

impl Made {
    pub fn add(&mut self, o: &Made) {
        self.all.add(&o.all);
        self.rejected.add(&o.rejected);
        self.unfilled.add(&o.unfilled);
    }
}

/// A lot's exit and what it met.
pub(super) struct Left {
    pub(super) exit: Exit,
    stopped: bool,
    rejected: bool,
    unfilled: bool,
    /// `AT_LEVEL` / `BELOW` where the stop on the exchange closed it, else 0
    flag: i64,
    /// what a maker's price met, on the arms that ask one
    pub(super) met: Met,
}

impl Left {
    /// A lot sold at `t` for `net`.
    pub(super) fn at(t: i64, net: f64, stopped: bool, unfilled: bool) -> Self {
        Left {
            exit: Exit { t, net },
            stopped,
            rejected: false,
            unfilled,
            flag: 0,
            met: Met::default(),
        }
    }
}

/// The arms and the busy minutes (UTC ms / 60 000).
pub struct Plan {
    pub(super) arms: Vec<Late>,
    pub(super) busy: HashSet<i64>,
    pub(super) door: Door,
}

/// The minutes with sends on `BUSY_COINS` coins and more, by the 4 ms lots of every stream.
pub(super) fn busy_minutes<'a>(lots: impl Iterator<Item = &'a Lot>) -> HashSet<i64> {
    let mut by: HashMap<i64, HashSet<&str>> = HashMap::new();
    for l in lots.filter(|l| l.stream == Stream::V4 || l.wait() <= STICK_LIFE_MS) {
        by.entry(l.send.div_euclid(MINUTE_MS))
            .or_default()
            .insert(l.coin.as_str());
    }
    by.into_iter()
        .filter(|x| x.1.len() >= BUSY_COINS)
        .map(|x| x.0)
        .collect()
}

impl Plan {
    fn is_busy(&self, t: i64) -> bool {
        self.busy.contains(&t.div_euclid(MINUTE_MS))
    }

    /// How late our news of the moment `t` is, ms.
    fn late(&self, a: &Late, t: i64) -> i64 {
        if a.busy_only && !self.is_busy(t) {
            0
        } else {
            a.ms
        }
    }

    /// A stop's order in the book at `arrive` (`Sale::stop` without the exchange's second stop): the market sale of the limit's
    /// rest is sent 100 ms after the arrival, as late as the news. True: the limit did not fill the lot.
    fn stop(&self, a: &Late, sale: &Sale, arrive: i64) -> (Exit, bool) {
        self.stop_at(a, sale, sale.level(), arrive, 0)
    }

    /// `stop` of an order at `level`; our program, silent till `hears`, does not take the limit's rest before that.
    fn stop_at(&self, a: &Late, sale: &Sale, level: f64, arrive: i64, hears: i64) -> (Exit, bool) {
        let sd = f64::from(sale.e.sd);
        let (t, price) = sale.market(arrive, 1.0);
        if sd * (price - sd * 2.0 * sale.step - level) >= 0.0 {
            let net = sale.net(price, TAKER);
            return (Exit { t, net }, false);
        }
        let send = arrive + REST_MS;
        // the limit rests until our late market sale takes the rest
        let until = (send + self.late(a, send)).max(hears);
        let (share, last) = sale.limit(level, arrive, until);
        let (mut when, mut rest) = (last, 0.0);
        if share < 1.0 {
            let way = if a.cure == Cure::Free {
                self.door.calm
            } else {
                self.door.wait(sale.tape, send.max(hears))
            };
            let (t, price) = sale.market(until + way, 1.0 - share);
            when = t;
            rest = sale.net(price, TAKER);
        }
        let exit = Exit {
            t: when,
            net: share * sale.net(level, MAKER) + (1.0 - share) * rest,
        };
        (exit, share < 1.0)
    }

    /// The stop resting on the exchange at `level`, fired by the print before `arrive`: it sells at the level where the print
    /// behind it is at or over the level, never at that print (the bid is at the level or under it right after the touch).
    fn exchange_stop(
        &self,
        a: &Late,
        sale: &Sale,
        level: f64,
        arrive: i64,
        hears: i64,
    ) -> (Exit, bool, i64) {
        let (x, unfilled) = self.stop_at(a, sale, level, arrive, hears);
        let paid = sale.net(level, MAKER);
        if x.net >= paid - NEAR {
            (Exit { t: x.t, net: paid }, unfilled, AT_LEVEL)
        } else {
            (x, unfilled, BELOW)
        }
    }

    /// H-662: our own sale of the touch as it is, the stop on the exchange `bps` beyond the level; whichever sells first.
    fn far_stop(&self, a: &Late, sale: &Sale, bps: i64, heard: i64) -> (Exit, bool, i64) {
        let (own, unfilled) = self.own_stop(a, sale, heard);
        let (tape, e) = (sale.tape, sale.e);
        let far =
            sale.level() * (1.0 - f64::from(e.sd) * alpha::wickwalk::num::f64_from_i64(bps) * 1e-4);
        let stands = stands(e);
        // through it before it stands or before we hold the lot: the exchange refuses the order
        let held = stands.max(e.fill);
        if sale.touch(tape.at(e.send), far, held).is_some() {
            return (own, unfilled, 0);
        }
        match sale.touch(tape.at(held + 1), far, own.t - 1) {
            Some(i) => self.exchange_stop(a, sale, far, tape.ms(i) + 1, dead_till(a, heard)),
            None => (own, unfilled, 0),
        }
    }

    /// `stop` with its news on time: the sale of a lot and whether the limit did not fill it.
    pub(super) fn stop_exit(&self, sale: &Sale, arrive: i64) -> (Exit, bool) {
        let on_time = Late {
            name: String::new(),
            exchange: true,
            ms: 0,
            busy_only: false,
            cure: Cure::Nothing,
            venue: false,
        };
        let (x, unfilled, _) = self.exchange_stop(&on_time, sale, sale.level(), arrive, 0);
        (x, unfilled)
    }

    /// Our own market sale of a touch at `t` (today's stop), not sent before the fill's news nor before `first`.
    fn own_stop(&self, a: &Late, sale: &Sale, first: i64) -> (Exit, bool) {
        let (tape, e) = (sale.tape, sale.e);
        let told = e.fill + self.door.wait(tape, e.fill) + self.late(a, e.fill);
        let send = first.max(told);
        self.stop(a, sale, send + self.door.wait(tape, send))
    }

    /// The MACD colour's decision as we hear of it.
    fn colour_sale(&self, a: &Late, sale: &Sale) -> Left {
        let (tape, decide) = (sale.tape, sale.decide);
        let send = decide + self.late(a, decide);
        let arrive = send + self.door.wait(tape, send);
        match a.cure {
            Cure::Maker(m) => {
                let from = sale.e.fill + 2 * self.door.wait(tape, sale.e.fill);
                let (left, met) = maker::exit(self, sale, m, from);
                return Left { met, ..left };
            }
            Cure::Ceiling => {
                let (left, met) = maker::ceiling(self, sale);
                return Left { met, ..left };
            }
            Cure::Parts(p) => return parts::exit(self, sale, p),
            _ => {}
        }
        if let Cure::Rest(r) = a.cure {
            if self.late(a, decide) > 0 {
                return self.rest(a, sale, arrive, r);
            }
        }
        let (t, price) = sale.market(arrive, 1.0);
        let bp = if a.cure == Cure::Bp { 1e-4 } else { 0.0 };
        Left::at(t, sale.net(price, TAKER) + bp, false, false)
    }

    /// A limit at the decision's price, in the book at `arrive` for `r` ms; the stop stays; what is left goes by market.
    fn rest(&self, a: &Late, sale: &Sale, arrive: i64, r: i64) -> Left {
        let (tape, sd) = (sale.tape, f64::from(sale.e.sd));
        let price = tape.px(tape.at(sale.decide).saturating_sub(1));
        let there = tape.px(tape.at(arrive + 1).saturating_sub(1));
        let left = Left::at;
        // the market is already at our price: the limit takes
        if sd * (there - price) >= 0.0 {
            let (t, p) = sale.market(arrive, 1.0);
            return left(t, sale.net(p, TAKER), false, false);
        }
        let until = arrive + r;
        let stop = sale.touch(tape.at(arrive), sale.level(), until);
        let end = stop.map_or(until, |i| tape.ms(i));
        let (share, last) = sale.limit(price, arrive, end);
        let made = share * sale.net(price, MAKER);
        if share >= 1.0 {
            return left(last, made, false, false);
        }
        match stop {
            Some(i) => {
                let t = tape.ms(i);
                let (exit, unfilled) = if a.exchange {
                    let (x, u, _) = self.exchange_stop(a, sale, sale.level(), t + 1, 0);
                    (x, u)
                } else {
                    self.own_stop(a, sale, t + self.late(a, t))
                };
                left(exit.t, made + (1.0 - share) * exit.net, true, unfilled)
            }
            None => {
                let send = until + self.late(a, until);
                let (t, p) = sale.market(send + self.door.wait(tape, send), 1.0 - share);
                let net = made + (1.0 - share) * sale.net(p, TAKER);
                left(t, net, false, false)
            }
        }
    }

    /// The lot sold by version 4's exits with arm `a`'s news.
    fn left(&self, a: &Late, sale: &Sale) -> Left {
        let (tape, e, level) = (sale.tape, sale.e, sale.level());
        let far = match a.cure {
            Cure::Far(f) => f,
            _ => Far::default(),
        };
        let stands = stands(e);
        // the stop goes behind the entry; touched before the fill it is rejected
        let early = (a.exchange && a.cure != Cure::Free)
            .then(|| {
                (tape.at(stands)..tape.at(e.fill))
                    .find(|&i| f64::from(e.sd) * (tape.px(i) - level) <= level * 1e-12)
            })
            .flatten();
        // a standing stop may still be touched while the late MACD sale is on its way
        let until = if a.exchange && early.is_none() {
            sale.decide + self.late(a, sale.decide)
        } else {
            sale.decide
        };
        let mut out = match sale.touch(e.from, level, until) {
            None => self.colour_sale(a, sale),
            Some(at) => {
                let t = tape.ms(at);
                let heard = t + self.late(a, t) + far.silent;
                let own = |first: i64| {
                    let (x, unfilled) = self.own_stop(a, sale, first);
                    (x, unfilled, 0)
                };
                let (exit, unfilled, flag) = match (a.exchange, early) {
                    (false, _) => own(heard),
                    (true, _) if far.bps > 0 => self.far_stop(a, sale, far.bps, heard),
                    (true, Some(i)) => {
                        let word = tape.ms(i);
                        let word = word + WORD_MS + self.late(a, word);
                        own(heard.max(word))
                    }
                    // touched before the stop stands: our own sale
                    (true, None) if t <= stands && a.cure != Cure::Free => own(heard),
                    (true, None) => self.exchange_stop(a, sale, level, t + 1, dead_till(a, heard)),
                };
                Left {
                    rejected: early.is_some(),
                    flag,
                    ..Left::at(exit.t, exit.net, true, unfilled)
                }
            }
        };
        if let Cure::Sell(m) = a.cure {
            if let Some(arrive) = self.at_once(a, sale, out.exit.t, m) {
                let (t, price) = sale.market(arrive, 1.0);
                out = Left::at(t, sale.net(price, TAKER), false, false);
            }
        }
        out
    }

    /// When the sale «the news is late» is in the book: the first late moment of the lot's life, heard late, and `m` ms more, the
    /// news still late then; `None`: no such moment before the lot is gone at `gone`.
    fn at_once(&self, a: &Late, sale: &Sale, gone: i64, m: i64) -> Option<i64> {
        if a.ms <= 0 {
            return None;
        }
        let fill = sale.e.fill;
        let from = if self.is_busy(fill) {
            fill
        } else {
            (fill.div_euclid(MINUTE_MS) + 1..=gone.div_euclid(MINUTE_MS))
                .find(|x| self.busy.contains(x))?
                * MINUTE_MS
        };
        if self.late(a, from + m) == 0 {
            return None;
        }
        let heard = from + a.ms + m;
        let arrive = heard + self.door.wait(sale.tape, heard);
        (arrive < gone).then_some(arrive)
    }

    pub(super) fn lot(&self, a: &Late, sale: &Sale, coin: &str, grid: u32) -> (Lot, Left) {
        let fees = if a.venue { VENUE } else { OURS };
        let sale = &Sale { fees, ..*sale };
        let (tape, e) = (sale.tape, sale.e);
        let left = self.left(a, sale);
        let from = e.fill + 2 * self.door.wait(tape, e.fill) + self.late(a, e.fill);
        let (mut price, share, quals) = sale.take(from, left.exit.t);
        // the take's $ are charged our maker fee on both legs (`Lot::pieces`): the difference goes in its price
        if share > 0.0 {
            price -= f64::from(e.sd) * (fees.0 - MAKER) * (price + e.p_in);
        }
        let lot = Lot {
            stream: Stream::V4,
            grid,
            coin: coin.to_owned(),
            sd: e.sd,
            send: e.send,
            arrive: e.arrive,
            fill: e.fill,
            line: e.still,
            size: e.size,
            p_in: e.p_in / super::E8,
            price: price / super::E8,
            share,
            limit: left.exit,
            market: match left.flag {
                0 => left.exit,
                mark => Exit {
                    t: mark,
                    net: left.exit.net,
                },
            },
            quals,
            walk: None,
            book: true,
        };
        (lot, left)
    }

    /// One filled entry on one grid into each arm `takes`; `base` = what `own0` and `ex0` made of the same lot.
    fn record(
        &self,
        st: &mut Stick,
        e: &Entry,
        grid: (u32, i64),
        takes: impl Fn(&Late) -> bool,
        out: &mut Out,
    ) {
        let decide = st.decide(e.fill, grid.1);
        let sale = Sale {
            tape: st.tape,
            e,
            step: f64_from_i64(st.step),
            decide,
            fees: OURS,
        };
        let mut base = [0.0; 2];
        for a in &self.arms {
            let control = a.ms == 0 && a.cure == Cure::Nothing;
            if !control && !takes(a) {
                continue;
            }
            let (lot, left) = self.lot(a, &sale, st.coin, grid.0);
            let usd = dollars(&lot);
            let was = usize::from(a.exchange);
            if control {
                if let Some(x) = base.get_mut(was) {
                    *x = usd;
                }
            }
            // a control is computed for the base even where the entry is not its own (a model entry of a busy minute)
            if !takes(a) {
                continue;
            }
            let was = base.get(was).copied().unwrap_or(0.0);
            let key = (
                a.name.clone(),
                e.send.div_euclid(DAY_MS),
                st.coin.to_owned(),
                e.sd,
                e.send,
            );
            let made = out.sends.entry(key).or_default();
            made.all.lot(usd, was);
            if left.rejected && left.stopped {
                made.rejected.lot(usd, was);
            }
            if left.unfilled && !left.rejected {
                made.unfilled.lot(usd, was);
            }
            out.lots.entry(a.name.clone()).or_default().push(lot);
        }
    }

    /// A lot of round 3's set `h`: every arm takes it but those that treat a busy minute's entry their own way.
    pub fn sell(&self, st: &mut Stick, e: &Entry, grid: (u32, i64), out: &mut Out) {
        let busy = self.is_busy(e.send);
        let takes = |a: &Late| !(busy && matches!(a.cure, Cure::Entry | Cure::NoEntry));
        self.record(st, e, grid, takes, out);
    }

    /// A send of the prints' model: round 3's stand-in of a crowded send (`stand`), and in a busy minute the late entries.
    pub(super) fn model(&self, st: &mut Stick, v: Bounce, stand: bool, out: &mut Out) {
        let from = v.ext_ms.max(st.tape.ms(st.b.i));
        if stand {
            if let Some(e) = st.model(v, v.t + 11) {
                for (grid, off) in GRIDS {
                    if e.fill <= st.end(from, off) {
                        self.sell(st, &e, (grid, off), out);
                    }
                }
            }
        }
        if !self.is_busy(v.t) {
            return;
        }
        for a in self.arms.iter().filter(|a| a.cure == Cure::Entry) {
            let send = v.t + a.ms;
            let Some(mut e) = st.model(v, send + self.door.wait(st.tape, send)) else {
                continue;
            };
            e.send = send;
            for (grid, off) in GRIDS {
                if send <= st.end(from, off) && e.fill <= st.end(from, off) {
                    self.record(st, &e, (grid, off), |x| x.name == a.name, out);
                }
            }
        }
    }
}

const COLUMNS: usize = 12;

pub fn write(out_dir: &Path, ground: &str, sends: &BTreeMap<Sent, Made>) -> Result<()> {
    if sends.is_empty() {
        return Ok(());
    }
    let mut text = String::new();
    for ((arm, day, coin, sd, send), made) in sends {
        let _ = write!(text, "{arm}\t{}\t{coin}\t{sd}\t{send}", date_of_day(*day));
        for c in [made.all, made.rejected, made.unfilled] {
            let _ = write!(
                text,
                "\t{}\t{:.4}\t{:.4}\t{:.4}",
                c.n, c.usd, c.base, c.worst
            );
        }
        text.push('\n');
    }
    std::fs::write(out_dir.join(format!("late-{ground}.tsv")), text)?;
    Ok(())
}

pub fn run(a: &[String]) -> Result<()> {
    let [out, first, last, threads, symbols, roots, stops_path, tables @ ..] = a else {
        bail!("usage: xdoor late OUT FIRST LAST THREADS SYMBOLS ROOTS STOPS E4... -- E11...");
    };
    let symbols = std::fs::read_to_string(symbols).context("symbols")?;
    let mut coins: Vec<&str> = symbols
        .split([',', '\n', ' '])
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "LYNUSDT")
        .collect();
    coins.sort_unstable();
    coins.dedup();
    let cut = tables.iter().position(|s| s == "--").context("no --")?;
    let (four, eleven) = tables.split_at(cut);
    let eleven = eleven.get(1..).unwrap_or_default();
    let mut lots = Vec::new();
    for path in four {
        lots.extend(Table::read(Path::new(path))?.lots);
    }
    let plan = Plan {
        arms: arms(),
        busy: busy_minutes(lots.iter()),
        door: DOOR,
    };
    println!("busy minutes\t{}", plan.busy.len());
    let engine = engine(four, eleven)?;
    let job = Job {
        roots: roots.split(',').map(PathBuf::from).collect(),
        first: first.parse()?,
        last: last.parse()?,
        engine: &engine,
        stops: &stops(stops_path)?,
        exact: !eleven.is_empty(),
        late: Some(&plan),
    };
    let span = (job.first, job.last);
    let one = |coin: &str, out: &mut Out| job.coin(coin, out);
    each(span, &coins, threads.parse()?, &PathBuf::from(out), one)
}

/// (arm, span, side) -> sends, and what they made
type Sums = BTreeMap<(String, &'static str, &'static str), (u32, Made)>;

fn add(by: &mut Sums, line: &str) -> Result<()> {
    let f: Vec<&str> = line.split('\t').collect();
    let [arm, date, _, sd, _, nums @ ..] = f.as_slice() else {
        bail!("a short line: {line}");
    };
    anyhow::ensure!(nums.len() == COLUMNS, "not {COLUMNS} numbers: {line}");
    let mut classes = nums.chunks(4).map(|c| -> Result<Class> {
        let get = |i: usize| c.get(i).copied().context("short");
        Ok(Class {
            n: get(0)?.parse()?,
            usd: get(1)?.parse()?,
            base: get(2)?.parse()?,
            worst: get(3)?.parse()?,
        })
    });
    let mut next = || classes.next().context("short")?;
    let made = Made {
        all: next()?,
        rejected: next()?,
        unfilled: next()?,
    };
    let side = if *sd == "1" { "long" } else { "short" };
    let own_span = span(date);
    for sp in ["year", own_span] {
        for s in ["all", side] {
            let row = by.entry(((*arm).to_owned(), sp, s)).or_default();
            row.0 += 1;
            row.1.add(&made);
        }
    }
    Ok(())
}

/// A quarter of the four grids' lots and $; the worst lot is one lot's.
pub fn sum(files: &[String]) -> Result<()> {
    let mut by = Sums::new();
    for path in files {
        for line in std::fs::read_to_string(path)
            .with_context(|| path.clone())?
            .lines()
        {
            add(&mut by, line)?;
        }
    }
    println!("arm\tspan\tside\tsends\tlots\tusd\tworst\trej_lots\trej_usd\trej_base\trej_worst\tunf_lots\tunf_usd\tunf_base\tunf_worst");
    for ((arm, sp, side), (sends, made)) in by {
        let q = |x: f64| x / 4.0;
        let n = |c: Class| q(f64::from(c.n));
        let mut text = format!(
            "{arm}\t{sp}\t{side}\t{sends}\t{:.1}\t{:.1}\t{:.2}",
            n(made.all),
            q(made.all.usd),
            made.all.worst
        );
        for c in [made.rejected, made.unfilled] {
            let _ = write!(
                text,
                "\t{:.2}\t{:.1}\t{:.1}\t{:.2}",
                n(c),
                q(c.usd),
                q(c.base),
                c.worst
            );
        }
        println!("{text}");
    }
    Ok(())
}
