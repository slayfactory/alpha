//! TK-1129 `kb/task/TK-1129/money-by-ms.md`: the money of version 4 and of C (version 4 + the 3 - 5 % sticks, `spec.md`) by
//! segment and by lever, every scenario a set of lot tables for `alpha-rows`. Owner: «над посмотреть сколько реально очередь
//! задержки и все прочее и вытащить попробовать максимальный профил».
//!
//! `xdoor money OUT FIRST LAST THREADS SYMBOLS ROOTS STOPS DOOR E3... -- E4... -- E11...`; DOOR = `calm,crowd,prints` (round 3:
//! `4,11,294`). E3 / E4 = the stored engine lot tables of every stream at 3 / 4 ms, E11 = version 4's exact 11 ms pass.
//! A send takes the stored lot of its wait where a table of it holds its stream (3, 4 ms; 11 ms version 4 only), else the prints'
//! model sent that wait ahead. OUT/<scenario>-<own|lim>-<v4|c|sticks>/ = the lots; OUT/ctl-<stored|walk>-<v4|c|sticks>/ = the
//! stored 4 ms lots as stored and re-sold by this reader's exits at a flat 4 ms. DOOR may end in `:name,name` to count those
//! scenarios only. `near10` / `near20`: a crowded send placed 10 / 20 bps nearer the market (read against `hm`). `maker`, counted
//! only when named: `door`'s entries, the colour exit by a maker's price first (`xdoor/maker.rs`). `parts` /
//! `partshalf`, the same entries (all; the crowded ones halved) with the colour sale in parts (`xdoor/parts.rs`). `e<bp>d<bp>`
//! (`w6`), counted only when named: version 4's entry at another give-back and distance (`xdoor/entry.rs`, H-666).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use alpha::wickwalk::num::f64_from_i64;
use alpha_rows::table::{Lot, Stream, Table};
use anyhow::{bail, ensure, Context, Result};

use super::gap::{self, Walks};
use super::late::{busy_minutes, Cure, Far, Late, Plan};
use super::maker::Maker;
use super::parts::Parts;
use super::{
    blows, bounce, class, each, stops, walk, Blow, Door, Entry, Out, Sale, Stick, Stops, BOUNCE_MS,
    CROWD, DAY_MS, GRIDS, OURS,
};

#[path = "entry.rs"]
mod entry;

#[cfg(test)]
#[path = "money_tests.rs"]
mod tests;

/// A stick's order is at most this many $ (`caps=300`), version 4's 500.
const STICK_CAP: f64 = 300.0;
const CAP: f64 = 500.0;
/// The news' lateness of the scenarios `late65b` / `late65a`.
const LATE_MS: i64 = 65;

/// What a crowded send does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Crowd {
    Send,
    Skip,
    Half,
}

struct Scenario {
    name: String,
    /// the wait of the entry: calm, crowded
    entry: Door,
    /// the exact 11 ms pass is taken where the piece has it
    exact: bool,
    crowd: Crowd,
    /// a crowded send is placed this many bps nearer the market than the strategy's price (the prints' model)
    near: i64,
    plan: Plan,
    /// `xdoor/entry.rs`: its own send, never a stored lot
    cell: Option<entry::Cell>,
}

/// The scenarios of a door `d`.
fn scenarios(d: Door, busy: &HashSet<i64>) -> Vec<Scenario> {
    let one = |name: &str,
               entry: Door,
               exit: Door,
               exact: bool,
               crowd: Crowd,
               arms: &[&str],
               (ms, busy_only, cure): (i64, bool, Cure)| {
        let arm = |exits: &&str| Late {
            name: (*exits).to_owned(),
            exchange: *exits == "lim",
            ms,
            busy_only,
            cure,
            venue: false,
        };
        Scenario {
            name: name.to_owned(),
            entry,
            exact,
            crowd,
            near: 0,
            cell: None,
            plan: Plan {
                arms: arms.iter().map(arm).collect(),
                busy: busy.clone(),
                door: exit,
            },
        }
    };
    let now = (0, false, Cure::Nothing);
    let both: &[&str] = &["own", "lim"];
    let lim: &[&str] = &["lim"];
    let waits = |calm, crowd| Door { calm, crowd, ..d };
    let none = waits(d.calm, d.calm);
    let faster = waits(d.calm - 1, d.crowd - 1);
    let halved = waits(d.calm, (d.calm + d.crowd) / 2);
    let late = (LATE_MS, false, Cure::Nothing);
    let busy_late = (LATE_MS, true, Cure::Nothing);
    let free = (0, false, Cure::Free);
    let nearer = |bps: i64| Scenario {
        near: bps,
        ..one(&format!("near{bps}"), d, d, false, Crowd::Send, both, now)
    };
    let maker = Scenario {
        name: "maker".to_owned(),
        entry: d,
        exact: true,
        crowd: Crowd::Send,
        near: 0,
        cell: None,
        plan: Plan {
            arms: maker_arms(),
            busy: busy.clone(),
            door: d,
        },
    };
    let cut = |name: &str, how: Crowd| Scenario {
        name: name.to_owned(),
        entry: d,
        exact: true,
        crowd: how,
        near: 0,
        cell: None,
        plan: Plan {
            arms: parts_arms(),
            busy: busy.clone(),
            door: d,
        },
    };
    let stop = |name: &str, how: Crowd, crowd: i64| {
        let door = Door { crowd, ..d };
        Scenario {
            name: name.to_owned(),
            entry: door,
            exact: crowd == d.crowd,
            crowd: how,
            near: 0,
            cell: None,
            plan: Plan {
                arms: stop_arms(),
                busy: busy.clone(),
                door,
            },
        }
    };
    let mut all = vec![
        maker,
        stop("stop", Crowd::Send, d.crowd),
        stop("stophalf", Crowd::Half, d.crowd),
        stop("stop6", Crowd::Send, CROWD_DUMMIES_MS),
        stop("stophalf6", Crowd::Half, CROWD_DUMMIES_MS),
        cut("parts", Crowd::Send),
        cut("partshalf", Crowd::Half),
        nearer(10),
        nearer(20),
        one("door", d, d, true, Crowd::Send, both, now),
        one("hm", d, d, false, Crowd::Send, both, now),
        one("q0", none, d, true, Crowd::Send, lim, now),
        one("ms3", faster, faster, false, Crowd::Send, lim, now),
        one("free", d, d, true, Crowd::Send, lim, free),
        one("late65b", d, d, true, Crowd::Send, lim, busy_late),
        one("late65a", d, d, true, Crowd::Send, lim, late),
        one("halfwait", halved, halved, false, Crowd::Send, lim, now),
        one("skip", d, d, true, Crowd::Skip, both, now),
        one("half", d, d, true, Crowd::Half, both, now),
    ];
    // H-666's cells, counted only when named; `w6`: the crowd waits as long as the first day's dummies
    for (tail, crowd) in [("", d.crowd), ("w6", CROWD_DUMMIES_MS)] {
        let door = Door { crowd, ..d };
        for back in entry::BACKS {
            for distance in entry::DISTANCES {
                let name = format!("e{back}d{distance}{tail}");
                all.push(Scenario {
                    cell: Some(entry::Cell { back, distance }),
                    ..one(&name, door, door, false, Crowd::Send, lim, now)
                });
            }
        }
    }
    all
}

/// The arms of the scenario `maker`: the two of `door`, the two measures of the ceiling, the registered cells (`t` = at our best
/// price, `n` = a step nearer the other side, `a` = a print AT the price fills) and the exchange's fees (`fx`).
fn maker_arms() -> Vec<Late> {
    let arm = |name: &str, exchange: bool, cure: Cure, venue: bool| Late {
        name: name.to_owned(),
        exchange,
        ms: 0,
        busy_only: false,
        cure,
        venue,
    };
    let mut arms = vec![
        arm("own", false, Cure::Nothing, false),
        arm("lim", true, Cure::Nothing, false),
        arm("up1", true, Cure::Bp, false),
        arm("ceil", true, Cure::Ceiling, false),
    ];
    for ms in [100, 50, 250] {
        for (letter, nearer, at_price) in [("t", 0, false), ("n", 1, false), ("a", 0, true)] {
            let m = Maker {
                ms,
                nearer,
                at_price,
            };
            arms.push(arm(&format!("{letter}{ms}"), true, Cure::Maker(m), false));
        }
    }
    let main = Maker {
        ms: 100,
        nearer: 0,
        at_price: false,
    };
    arms.push(arm("limfx", true, Cure::Nothing, true));
    arms.push(arm("t100fx", true, Cure::Maker(main), true));
    arms
}

/// The arms of the scenarios `parts` / `partshalf`: today's sale, two halves and three thirds 50 / 100 / 250 ms apart, and
/// parts by the last second's prints (`pv`).
fn parts_arms() -> Vec<Late> {
    let arm = |name: String, cure: Cure| Late {
        name,
        exchange: true,
        ms: 0,
        busy_only: false,
        cure,
        venue: false,
    };
    // `own`: the stop as our own sale - the anchor reads from it which lots the exchange's stop closed
    let own = Late {
        exchange: false,
        ..arm("own".to_owned(), Cure::Nothing)
    };
    let mut arms = vec![own, arm("lim".to_owned(), Cure::Nothing)];
    for gap in [100, 50, 250] {
        for n in [2, 3] {
            arms.push(arm(format!("p{n}g{gap}"), Cure::Parts(Parts { n, gap })));
        }
    }
    arms.push(arm("pv".to_owned(), Cure::Parts(Parts { n: 0, gap: 100 })));
    arms
}

/// The crowd's wait the first day's dummies answer (5 - 6 ms), shown beside the door's.
const CROWD_DUMMIES_MS: i64 = 6;

/// The arms of the scenarios `stop*` (H-662 and the dead line): no stop on the exchange (`own`), the stop at the level (`lim`),
/// 0.25 / 0.5 / 1 % beyond it; `...s1` / `...s10`: our own sale of a touch does not come for 1 / 10 s.
fn stop_arms() -> Vec<Late> {
    let arm = |name: String, exchange: bool, bps: i64, silent: i64| Late {
        name,
        exchange,
        ms: 0,
        busy_only: false,
        cure: if bps == 0 && silent == 0 {
            Cure::Nothing
        } else {
            Cure::Far(Far { bps, silent })
        },
        venue: false,
    };
    let mut arms = vec![
        arm("own".to_owned(), false, 0, 0),
        arm("lim".to_owned(), true, 0, 0),
    ];
    for bps in [25, 50, 100] {
        arms.push(arm(format!("far{bps}"), true, bps, 0));
    }
    for (tail, silent) in [("s1", 1_000), ("s10", 10_000)] {
        arms.push(arm(format!("own{tail}"), false, 0, silent));
        arms.push(arm(format!("lim{tail}"), true, 0, silent));
        arms.push(arm(format!("far50{tail}"), true, 50, silent));
    }
    arms
}

/// A stored engine lot and the wait it was walked at.
type Stored = HashMap<String, Vec<(i64, Lot)>>;

struct Money<'a> {
    roots: Vec<PathBuf>,
    first: i64,
    last: i64,
    stored: &'a Stored,
    stops: &'a Stops,
    door: Door,
    /// the piece has the exact 11 ms pass
    exact: bool,
    scenarios: &'a [Scenario],
    /// the stored lots as they are, and re-sold by `own` at a flat 4 ms
    control: Plan,
    /// `xdoor gap`: the engine's walk rows; each stored 4 ms lot is split against this reader's
    gap: Option<&'a Walks>,
}

/// The stored tables' waits: 3 and 4 ms hold every stream, 11 ms version 4 only.
fn stored_wait(wait: i64, v4: bool, exact: bool) -> bool {
    wait == 3 || wait == 4 || (wait == 11 && v4 && exact)
}

/// A halved order: half of what the ceiling lets it be.
fn halved(size: f64, v4: bool) -> f64 {
    size.min(if v4 { CAP } else { STICK_CAP }) / 2.0
}

fn name_of(stream: Stream) -> &'static str {
    match stream {
        Stream::V4 => "v4",
        Stream::S => "s",
        Stream::C => "c",
    }
}

/// The sets a lot is of: C holds every stream.
fn sets(stream: Stream) -> [&'static str; 2] {
    if stream == Stream::V4 {
        ["v4", "c"]
    } else {
        ["sticks", "c"]
    }
}

fn push(out: &mut Out, head: &str, lot: &Lot) {
    for set in sets(lot.stream) {
        out.lots
            .entry(format!("{head}-{set}"))
            .or_default()
            .push(lot.clone());
    }
}

impl Money<'_> {
    fn mine(&self, t: i64) -> bool {
        (self.first..=self.last).contains(&(t + 4 * 3_600_000).div_euclid(DAY_MS))
    }

    /// One filled entry into a scenario: its lever, then its exits.
    fn record(
        s: &Scenario,
        st: &mut Stick,
        e: &Entry,
        grid: (u32, i64),
        stream: Stream,
        signal: i64,
        out: &mut Out,
    ) {
        let v4 = stream == Stream::V4;
        let mut size = e.size;
        if s.entry.prints < usize::MAX && s.entry.crowded(st.tape, signal) {
            match s.crowd {
                Crowd::Send => {}
                Crowd::Skip => return,
                Crowd::Half => size = halved(size, v4),
            }
        }
        let e = Entry { size, ..e.clone() };
        let decide = st.decide(e.fill, grid.1);
        let sale = Sale {
            tape: st.tape,
            e: &e,
            step: f64_from_i64(st.step),
            decide,
            fees: OURS,
        };
        // the scenario `maker` counts what its colour lots met, against today's sale at the decision
        let colour = (s.name == "maker").then(|| {
            let found = sale.touch(e.from, sale.level(), decide);
            let sent = decide + s.plan.door.wait(st.tape, decide);
            (found.is_none(), sale.market(sent, 1.0).1)
        });
        for arm in &s.plan.arms {
            let (mut lot, left) = s.plan.lot(arm, &sale, st.coin, grid.0);
            lot.stream = stream;
            push(out, &format!("{}-{}", s.name, arm.name), &lot);
            if let Some((colour, base)) = colour {
                let side = if e.sd > 0 { "long" } else { "short" };
                for set in sets(stream) {
                    let key = format!("{}\t{set}\t{side}", arm.name);
                    let tally = out.tally.entry(key).or_default();
                    tally.lots += 1.0;
                    if colour {
                        tally.colour_lot(&sale, &left.met, base);
                    }
                }
            }
        }
    }

    /// A stored 4 ms lot as stored, and re-sold by our own sale at a flat 4 ms: how far this reader's exits are from the engine's.
    fn control(&self, st: &mut Stick, l: &Lot, e: &Entry, off: i64, out: &mut Out) {
        let decide = st.decide(e.fill, off);
        if let Some(walks) = self.gap {
            let line = gap::record(&self.control, st, l, e, decide, walks);
            out.notes.push(line);
            return;
        }
        push(out, "ctl-stored", l);
        let sale = Sale {
            tape: st.tape,
            e,
            step: f64_from_i64(st.step),
            decide,
            fees: OURS,
        };
        if let Some(own) = self.control.arms.first() {
            let (mut lot, _) = self.control.lot(own, &sale, st.coin, l.grid);
            lot.stream = l.stream;
            push(out, "ctl-walk", &lot);
        }
        // the same send with the limit stop (the anchor itself reads the engine against `ctl-walk`, our own sale)
        let lim = Late {
            name: "lim".to_owned(),
            exchange: true,
            ms: 0,
            busy_only: false,
            cure: Cure::Nothing,
            venue: false,
        };
        let (mut lot, _) = self.control.lot(&lim, &sale, st.coin, l.grid);
        lot.stream = l.stream;
        push(out, "ctl-lim", &lot);
    }

    /// The stored lots of one stick: sent from its blow to the side's next one.
    fn stored_lots(&self, st: &mut Stick, mine: &[(i64, Lot)], out: &mut Out) {
        let tape = st.tape;
        for (wait, l) in mine {
            let signal = l.arrive - wait;
            let v4 = l.stream == Stream::V4;
            let stop = self
                .stops
                .get(&(l.coin.clone(), l.sd, l.arrive))
                .copied()
                .filter(|_| *wait == 4 && v4);
            let e = st.engine(l, stop);
            let off = GRIDS.iter().find(|g| g.0 == l.grid).map_or(0, |g| g.1);
            if *wait == 4 {
                self.control(st, l, &e, off, out);
                let crowded = self.door.crowded(tape, signal);
                out.say(
                    &format!("stored 4 ms lot\t{}\t{}", name_of(l.stream), label(crowded)),
                    1,
                );
            }
            for s in self.scenarios.iter().filter(|s| s.cell.is_none()) {
                let crowded = s.entry.crowded(tape, signal);
                let want = if crowded { s.entry.crowd } else { s.entry.calm };
                // a nearer price is not in any stored table: the model's send takes it
                let moved = crowded && s.near > 0;
                if !moved && want == *wait && stored_wait(want, v4, s.exact && self.exact) {
                    Self::record(s, st, &e, (l.grid, off), l.stream, signal, out);
                }
            }
        }
    }

    /// The prints' model's send of the stick, for the waits no stored table holds.
    fn model(&self, st: &mut Stick, v4: bool, out: &mut Out) {
        let tape = st.tape;
        let Some(v) = bounce(tape, st.b) else { return };
        if !self.mine(v.t) {
            return;
        }
        // a 3 % stick is version 4's blow once the extreme is 5 % away at the send
        if !v4 && (f64_from_i64(v.ext) / st.rp - 1.0).abs() >= 0.05 {
            return;
        }
        let t5 = tape.ms(st.b.i);
        let from = v.ext_ms.max(t5);
        let off0 = GRIDS.first().map_or(0, |g| g.1);
        if v.t > st.end(from, off0) {
            return;
        }
        let stream = match (v4, st.still) {
            (true, _) => Stream::V4,
            (false, false) => Stream::S,
            (false, true) => Stream::C,
        };
        let crowded = self.door.crowded(tape, v.t);
        out.say(&format!("send\t{}\t{}", name_of(stream), label(crowded)), 1);
        for s in self.scenarios.iter().filter(|s| s.cell.is_none()) {
            let slow = s.entry.crowded(tape, v.t);
            let want = if slow { s.entry.crowd } else { s.entry.calm };
            let bps = if slow { s.near } else { 0 };
            if bps == 0 && stored_wait(want, v4, s.exact && self.exact) {
                continue;
            }
            let Some(e) = st.near(v, v.t + want, bps) else {
                continue;
            };
            for (grid, off) in GRIDS {
                if e.fill <= st.end(from, off) {
                    Self::record(s, st, &e, (grid, off), stream, v.t, out);
                }
            }
        }
    }

    fn coin(&self, coin: &str, out: &mut Out) {
        let stored = self.stored.get(coin).map(Vec::as_slice).unwrap_or_default();
        let mut used = vec![false; stored.len()];
        let (mut quiet5, mut quiet3) = ([None; 2], [None; 2]);
        walk(
            &self.roots,
            coin,
            (self.first - 1, self.last),
            |_, tape, (from, to), step| {
                let five = blows(tape, from, to, 5, &mut quiet5);
                let three = blows(tape, from, to, 3, &mut quiet3);
                for (all, v4, pct) in [(&five, true, 0.05), (&three, false, 0.03)] {
                    for (k, &b) in all.iter().enumerate() {
                        let t = tape.ms(b.i);
                        let mut st = stick(tape, b, step, coin);
                        let end = all
                            .iter()
                            .skip(k + 1)
                            .find(|x| x.sd == b.sd)
                            .map_or(i64::MAX, |x| tape.ms(x.i))
                            .min(t + BOUNCE_MS);
                        let mut mine = Vec::new();
                        for ((wait, l), used) in stored.iter().zip(used.iter_mut()) {
                            let signal = l.arrive - wait;
                            if !*used
                                && (l.stream == Stream::V4) == v4
                                && l.sd == b.sd
                                && (t..end).contains(&signal)
                                && self.mine(l.send)
                            {
                                *used = true;
                                mine.push((*wait, l.clone()));
                            }
                        }
                        self.stored_lots(&mut st, &mine, out);
                        let level = tape.px(b.j) * (1.0 - f64::from(b.sd) * pct);
                        let (listed, still) = class(tape, t, level, step, b.sd);
                        if listed || still {
                            st.still = !listed;
                            self.model(&mut st, v4, out);
                            if v4 {
                                self.cells(&mut st, out);
                            }
                        }
                    }
                }
            },
        );
        for ((wait, l), used) in stored.iter().zip(&used) {
            if !used && self.mine(l.send) {
                out.say(
                    &format!(
                        "stored lot outside every stick\t{}\t{wait}",
                        name_of(l.stream)
                    ),
                    1,
                );
            }
        }
    }
}

fn label(crowded: bool) -> &'static str {
    if crowded {
        "crowded"
    } else {
        "calm"
    }
}

fn stick<'a>(tape: &'a super::xtape::Tape, b: Blow, step: i64, coin: &'a str) -> Stick<'a> {
    Stick {
        tape,
        b,
        rp: tape.px(b.j),
        step: step.max(1),
        still: false,
        coin,
        ends: HashMap::new(),
        exits: HashMap::new(),
    }
}

/// `xdoor gap OUT FIRST LAST THREADS SYMBOLS ROOTS STOPS WALKS E4...` (`xdoor/gap.rs`): the stored 4 ms lots alone.
pub fn gap(a: &[String]) -> Result<()> {
    let [out, first, last, threads, symbols, roots, stops_path, walk_files, four @ ..] = a else {
        bail!("usage: xdoor gap OUT FIRST LAST THREADS SYMBOLS ROOTS STOPS WALK,WALK... E4...");
    };
    let symbols = std::fs::read_to_string(symbols).context("symbols")?;
    let mut coins: Vec<&str> = symbols
        .split([',', '\n', ' '])
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "LYNUSDT")
        .collect();
    coins.sort_unstable();
    coins.dedup();
    let mut tables = vec!["--".to_owned()];
    tables.extend(four.iter().cloned());
    tables.push("--".to_owned());
    let (stored, busy, _) = read(&tables)?;
    let walks = gap::walks(walk_files)?;
    let flat = Door {
        calm: 4,
        crowd: 4,
        prints: CROWD,
    };
    let control = Plan {
        arms: Vec::new(),
        busy,
        door: flat,
    };
    let job = Money {
        roots: roots.split(',').map(PathBuf::from).collect(),
        first: first.parse()?,
        last: last.parse()?,
        stored: &stored,
        stops: &stops(stops_path)?,
        door: flat,
        exact: false,
        scenarios: &[],
        control,
        gap: Some(&walks),
    };
    let span = (job.first, job.last);
    let one = |coin: &str, out: &mut Out| job.coin(coin, out);
    each(span, &coins, threads.parse()?, &PathBuf::from(out), one)
}

/// `calm,crowd,prints`.
fn parse_door(s: &str) -> Result<Door> {
    let f: Vec<&str> = s.split(',').collect();
    let [calm, crowd, prints] = f.as_slice() else {
        bail!("DOOR = calm,crowd,prints (round 3: 4,11,{CROWD})");
    };
    let door = Door {
        calm: calm.parse()?,
        crowd: crowd.parse()?,
        prints: prints.parse()?,
    };
    ensure!(
        door.calm >= 1 && door.crowd >= door.calm,
        "DOOR: 1 <= calm <= crowd"
    );
    Ok(door)
}

/// The three lists of tables, by their wait: E3 -- E4 -- E11.
fn read(tables: &[String]) -> Result<(Stored, HashSet<i64>, bool)> {
    let lists: Vec<&[String]> = tables.split(|s| s == "--").collect();
    let [three, four, eleven] = lists.as_slice() else {
        bail!("the tables: E3... -- E4... -- E11...");
    };
    let mut by: Stored = HashMap::new();
    let mut at_four = Vec::new();
    for (wait, files) in [(3, three), (4, four), (11, eleven)] {
        for path in files.iter() {
            for l in Table::read(Path::new(path))?.lots {
                if wait == 4 {
                    at_four.push(l.clone());
                }
                if wait != 11 || l.stream == Stream::V4 {
                    by.entry(l.coin.clone()).or_default().push((wait, l));
                }
            }
        }
    }
    ensure!(!at_four.is_empty(), "no 4 ms lot");
    Ok((by, busy_minutes(at_four.iter()), !eleven.is_empty()))
}

/// Counts of the pieces' `count-*.tsv` lines (`ground key... n`) added up by key, for the year and for the ground's span.
fn add(by: &mut BTreeMap<(String, &'static str), u64>, line: &str) -> Result<()> {
    let (ground, rest) = line.split_once('\t').context("a short line")?;
    let (key, n) = rest.rsplit_once('\t').context("a short line")?;
    for sp in ["year", super::span(ground)] {
        *by.entry((key.to_owned(), sp)).or_default() += n.parse::<u64>()?;
    }
    Ok(())
}

pub fn sum(files: &[String]) -> Result<()> {
    let mut by = BTreeMap::new();
    for path in files {
        for line in std::fs::read_to_string(path)
            .with_context(|| path.clone())?
            .lines()
        {
            add(&mut by, line)?;
        }
    }
    for ((key, sp), n) in by {
        println!("{key}\t{sp}\t{n}");
    }
    Ok(())
}

pub fn run(a: &[String]) -> Result<()> {
    let [out, first, last, threads, symbols, roots, stops_path, door, tables @ ..] = a else {
        bail!("usage: xdoor money OUT FIRST LAST THREADS SYMBOLS ROOTS STOPS DOOR E3... -- E4... -- E11...");
    };
    let symbols = std::fs::read_to_string(symbols).context("symbols")?;
    let mut coins: Vec<&str> = symbols
        .split([',', '\n', ' '])
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "LYNUSDT")
        .collect();
    coins.sort_unstable();
    coins.dedup();
    let (door, only) = match door.split_once(':') {
        Some((d, names)) => (parse_door(d)?, names.split(',').collect::<Vec<_>>()),
        None => (parse_door(door)?, Vec::new()),
    };
    let (stored, busy, exact) = read(tables)?;
    // the exact pass is of 11 ms: another crowd's wait takes the model
    let exact = exact && door.crowd == 11;
    let mut scenarios = scenarios(door, &busy);
    if only.is_empty() {
        scenarios.retain(|s| {
            !["maker", "parts", "partshalf"].contains(&s.name.as_str())
                && !s.name.starts_with("stop")
                && s.cell.is_none()
        });
    } else {
        scenarios.retain(|s| only.contains(&s.name.as_str()));
        ensure!(
            scenarios.len() == only.len(),
            "DOOR:names - an unknown scenario"
        );
    }
    let flat = Door {
        calm: 4,
        crowd: 4,
        prints: door.prints,
    };
    let control = Plan {
        arms: vec![Late {
            name: "own".to_owned(),
            exchange: false,
            ms: 0,
            busy_only: false,
            cure: Cure::Nothing,
            venue: false,
        }],
        busy,
        door: flat,
    };
    let job = Money {
        roots: roots.split(',').map(PathBuf::from).collect(),
        first: first.parse()?,
        last: last.parse()?,
        stored: &stored,
        stops: &stops(stops_path)?,
        door,
        exact,
        scenarios: &scenarios,
        control,
        gap: None,
    };
    let span = (job.first, job.last);
    let one = |coin: &str, out: &mut Out| job.coin(coin, out);
    each(span, &coins, threads.parse()?, &PathBuf::from(out), one)
}
