//! The verifier's spoils (`tk1129-verifier-2027-01-01-replay.md`) over stored rows: one spoiled copy at a time through the two
//! comparisons; a spoil is found when more is unexplained than on the clean copy; a lot's spoil not found says by how many $ the
//! lot's sales moved. No engine run.

use std::collections::BTreeSet;

use alpha_bot::types::{Side, E8};
use anyhow::{ensure, Result};

use crate::live::{
    compare_engine, compare_replay, made, made_by, Harm, Kept, Money, Record, Verdict,
};
use crate::rows::{diff, Row, RowKind, Tape};

type Spoil = fn(&Row) -> Vec<Row>;

fn with(r: &Row, f: impl FnOnce(&mut Row)) -> Vec<Row> {
    let mut r = r.clone();
    f(&mut r);
    vec![r]
}

fn scaled(r: &mut Row, num: i64, den: i64) {
    let lot = r.lot.max(1);
    r.coins = (r.coins * num / den / lot * lot).max(lot);
}

const ROW_SPOILS: [(&str, Spoil); 16] = [
    ("side", |r| {
        with(r, |r| {
            r.side = if r.side == Side::Long {
                Side::Short
            } else {
                Side::Long
            };
        })
    }),
    ("coin", |r| with(r, |r| r.coin = "OTHERUSDT".to_string())),
    ("price +1 step", |r| with(r, |r| r.price += r.step)),
    ("price -1 step", |r| with(r, |r| r.price -= r.step)),
    ("price -1 %", |r| with(r, |r| r.price = r.price / 100 * 99)),
    ("ms +1", |r| with(r, |r| r.ms += 1)),
    ("ms -1", |r| with(r, |r| r.ms -= 1)),
    ("ms +5", |r| with(r, |r| r.ms += 5)),
    ("ms -5", |r| with(r, |r| r.ms -= 5)),
    ("ms +50", |r| with(r, |r| r.ms += 50)),
    ("ms -50", |r| with(r, |r| r.ms -= 50)),
    ("ms +5000", |r| with(r, |r| r.ms += 5_000)),
    ("coins /2", |r| with(r, |r| scaled(r, 1, 2))),
    ("coins x2", |r| with(r, |r| scaled(r, 2, 1))),
    ("doubled", |r| vec![r.clone(), r.clone()]),
    ("gone", |_| Vec::new()),
];

const WORDS: [&str; 9] = [
    "Busy",
    "NoRoom",
    "Off",
    "NotOurs",
    "NotTraded",
    "TooSmall",
    "Late",
    "WaveOver",
    "Blind",
];

#[derive(Default)]
struct Found {
    found: usize,
    of: usize,
    missed: Vec<String>,
    /// The most $ a missed spoil moved, 1e-8.
    worst: i64,
}

impl Found {
    fn add(&mut self, hit: bool, what: impl FnOnce() -> String) {
        self.of += 1;
        if hit {
            self.found += 1;
        } else if self.missed.len() < 4 {
            self.missed.push(what());
        }
    }

    fn say(&self, name: &str) {
        let worst = match self.worst {
            0 => String::new(),
            w => format!(", the worst not found moved {} $", crate::rows::fixed(w)),
        };
        println!("{name}\t{} of {}{worst}", self.found, self.of);
        for m in &self.missed {
            println!("\tnot found: {m}");
        }
    }
}

fn at(r: &Row) -> String {
    format!("{} {:?} ms {} {}", r.coin, r.side, r.ms, r.flags)
}

/// The bot's rows of a lot, spoiled together.
type LotSpoil = fn(Vec<Row>) -> Vec<Row>;

fn exits(rows: Vec<Row>, f: impl Fn(&mut Row)) -> Vec<Row> {
    let each = |mut r: Row| {
        if r.kind == RowKind::Exit {
            f(&mut r);
        }
        r
    };
    rows.into_iter().map(each).collect()
}

fn refused_as(rows: Vec<Row>, word: &str) -> Vec<Row> {
    rows.into_iter()
        .filter(|r| !matches!(r.kind, RowKind::Fill | RowKind::Exit))
        .map(|mut r| {
            if r.kind == RowKind::Send {
                r.kind = RowKind::NoSend;
                r.flags = word.to_string();
            }
            r
        })
        .collect()
}

/// A stop's sale (limit or market, not the take) `parts` of 1 000 farther from the entry; negative = nearer.
fn stop_moved(rows: Vec<Row>, parts: i64) -> Vec<Row> {
    exits(rows, |r| {
        if !r.has("take") {
            r.price -= r.price / 1_000 * parts * r.side.sign();
        }
    })
}

/// What the lot's sales bring, $ in 1e-8, a short's counted against it.
fn sold(rows: &[Row]) -> i64 {
    let sales = rows.iter().filter(|r| r.kind == RowKind::Exit);
    sales
        .map(|r| r.side.sign() * crate::rows::usd(r.price, r.coins))
        .sum()
}

const LOT_SPOILS: [(&str, LotSpoil); 20] = [
    ("lot all sold 1 ms after the fill", |mut l| {
        let fill = l.iter().find(|r| r.kind == RowKind::Fill).map(|r| r.ms);
        for r in &mut l {
            if r.kind == RowKind::Exit {
                r.ms = fill.map_or(r.ms, |f| f + 1);
            }
        }
        l
    }),
    ("lot exits +1 ms", |l| exits(l, |r| r.ms += 1)),
    ("lot exits +5 ms", |l| exits(l, |r| r.ms += 5)),
    ("lot exits +20 ms", |l| exits(l, |r| r.ms += 20)),
    ("lot exits +200 ms", |l| exits(l, |r| r.ms += 200)),
    ("lot exits -5 ms", |l| exits(l, |r| r.ms -= 5)),
    ("lot stop 0.2 % farther", |l| stop_moved(l, 2)),
    ("lot stop 0.5 % farther", |l| stop_moved(l, 5)),
    ("lot stop 2 % farther", |l| stop_moved(l, 20)),
    ("lot stop 0.5 % nearer", |l| stop_moved(l, -5)),
    ("lot exits 0.2 % worse", |l| {
        exits(l, |r| r.price -= r.price / 1_000 * 2 * r.side.sign())
    }),
    ("lot never closed", |l| {
        l.into_iter().filter(|r| r.kind != RowKind::Exit).collect()
    }),
    ("lot with no fill and no exit", |l| {
        l.into_iter()
            .filter(|r| !matches!(r.kind, RowKind::Fill | RowKind::Exit))
            .collect()
    }),
    ("lot exits +8 ms", |l| exits(l, |r| r.ms += 8)),
    ("lot exits half the coins", |l| {
        exits(l, |r| scaled(r, 1, 2))
    }),
    ("lot fill and exits half", |mut l| {
        for r in &mut l {
            if matches!(r.kind, RowKind::Fill | RowKind::Exit) {
                scaled(r, 1, 2);
            }
        }
        l
    }),
    ("lot exits 1 % worse", |l| {
        exits(l, |r| r.price -= r.price / 100 * r.side.sign())
    }),
    ("lot's send marked noroom", |l| refused_as(l, "noroom")),
    ("lot's send marked NotTraded", |l| {
        refused_as(l, "NotTraded")
    }),
    ("lot's send marked Busy", |l| refused_as(l, "Busy")),
];

fn rows_spoiled(engine: &[Row], bot: &[Row], tape: &mut dyn Tape) -> Result<()> {
    let base = diff(engine, bot, tape)?.other.len();
    println!("== replay vs engine, clean: {base} unexplained");
    let mut hit =
        |spoiled: &[Row]| diff(engine, spoiled, tape).map_or(true, |r| r.other.len() > base);
    for kind in [RowKind::Send, RowKind::Fill, RowKind::Exit] {
        for (name, f) in ROW_SPOILS {
            let mut found = Found::default();
            for (i, r) in bot.iter().enumerate().filter(|x| x.1.kind == kind) {
                let mut spoiled = bot.to_vec();
                spoiled.splice(i..=i, f(r));
                found.add(hit(&spoiled), || at(r));
            }
            found.say(&format!("{kind:?} {name}"));
        }
    }
    let lots: BTreeSet<(String, bool, i64)> = bot
        .iter()
        .filter(|r| r.kind == RowKind::Fill)
        .map(|r| (r.coin.clone(), r.side == Side::Short, r.send_ms))
        .collect();
    for (name, f) in LOT_SPOILS {
        let mut found = Found::default();
        for (coin, short, send) in &lots {
            let of = |r: &Row| {
                r.coin == *coin && (r.side == Side::Short) == *short && r.send_ms == *send
            };
            let (lot, mut rest): (Vec<Row>, Vec<Row>) = bot.iter().cloned().partition(of);
            let before = sold(&lot);
            let spoiled = f(lot);
            let moved = (sold(&spoiled) - before).abs();
            rest.extend(spoiled);
            let hit = hit(&rest);
            if !hit {
                found.worst = found.worst.max(moved);
            }
            found.add(hit, || format!("{coin} send {send}"));
        }
        found.say(name);
    }
    Ok(())
}

/// The record a program that agreed with the replay all day would have written.
fn record(bot: &[Row], day: i64) -> Result<Record> {
    let none = Harm {
        drop: usize::MAX,
        spoil: usize::MAX,
        hour: 48,
    };
    let (sends, events, rows) = made(bot, day, none);
    Record::read(&[sends], &[events], &[rows])
}

/// The program that never keeps the 500 $ and the one that does; then the order's price of every send moved a step, and the
/// rows of the sends taken away.
fn room_and_price(day: i64, bot: &[Row], tape: &mut dyn Tape) -> Result<()> {
    let none = Harm {
        drop: usize::MAX,
        spoil: usize::MAX,
        hour: 48,
    };
    for (name, keeps) in [("keeps the room", true), ("never keeps the room", false)] {
        let (sends, events, rows) = made_by(bot, day, none, keeps);
        let r = Record::read(&[sends], &[events], &[rows])?;
        let out = compare_replay(bot, &r, day, tape, Some(Money { order_usd: None }));
        println!(
            "a program that {name}: {} live sends, room tried and sent over {:?}, {} unexplained",
            r.sends.len(),
            out.room,
            out.unexplained()
        );
    }
    let clean = record(bot, day)?;
    let base = compare_replay(bot, &clean, day, tape, None).unexplained();
    let n = clean.sends.len();
    for (name, by) in [("one step up", 1), ("one step down", -1), ("no rows", 0)] {
        let mut r = record(bot, day)?;
        if by == 0 {
            r.rows.clear();
        }
        for x in &mut r.rows {
            x.price += by * x.step;
        }
        let more = compare_replay(bot, &r, day, tape, None).unexplained() - base;
        println!("the order's price, {name}: {more} of {n} sends unexplained");
    }
    let mut found = 0;
    for i in 0..n {
        let mut r = record(bot, day)?;
        r.rows.remove(i);
        found += usize::from(compare_replay(bot, &r, day, tape, None).unexplained() > base);
    }
    println!("one send's row taken out: {found} of {n} found");
    Ok(())
}

fn live_spoiled(day: i64, engine: &[Row], bot: &[Row], tape: &mut dyn Tape) -> Result<()> {
    let mut judge = |r: &Record| {
        let replay = compare_replay(bot, r, day, tape, None).unexplained();
        (
            replay,
            compare_engine(engine, bot, r, tape, None).unexplained(),
        )
    };
    let clean = record(bot, day)?;
    let base = judge(&clean);
    println!(
        "== the live record, clean: {} unexplained beside our replay, {} beside the engine",
        base.0, base.1
    );
    let n = clean.sends.len();
    ensure!(n > 0, "a day with no send");
    for word in WORDS {
        let mut r = record(bot, day)?;
        let sends = std::mem::take(&mut r.sends);
        r.kept.extend(sends.iter().map(|s| Kept {
            side: s.side,
            ms: s.ms,
            extreme: s.extreme,
            why: word.to_string(),
        }));
        let (replay, engine) = judge(&r);
        println!(
            "all {n} sends refused as {word}: unexplained {} beside our replay, {} beside the engine",
            replay - base.0,
            engine - base.1
        );
    }
    let step = |coin: &str| {
        let row = bot.iter().find(|r| r.coin == coin);
        row.map_or(E8 / 100_000_000, |r| r.step)
    };
    let kinds = [
        "side",
        "coin",
        "price +1 step",
        "price -1 step",
        "ms +1",
        "ms -1",
        "ms +5",
        "ms -5",
        "ms +50",
        "ms -50",
        "doubled",
        "gone",
        "size /2",
    ];
    for (k, name) in kinds.iter().enumerate() {
        let (mut replay, mut engine) = (Found::default(), Found::default());
        for i in 0..n {
            let mut r = record(bot, day)?;
            let Some(mut s) = r.sends.get(i).cloned() else {
                continue;
            };
            let label = format!("{} {:?} ms {}", s.coin, s.side, s.ms);
            match k {
                0 => {
                    s.side = if s.side == Side::Long {
                        Side::Short
                    } else {
                        Side::Long
                    }
                }
                1 => s.coin = "OTHERUSDT".to_string(),
                2 => s.extreme += step(&s.coin),
                3 => s.extreme -= step(&s.coin),
                4 => s.ms += 1,
                5 => s.ms -= 1,
                6 => s.ms += 5,
                7 => s.ms -= 5,
                8 => s.ms += 50,
                9 => s.ms -= 50,
                12 => s.full = s.full.map(|f| f / 2),
                _ => {}
            }
            match k {
                10 => r.sends.push(s),
                11 => {
                    r.sends.remove(i);
                }
                _ => {
                    if let Some(slot) = r.sends.get_mut(i) {
                        *slot = s;
                    }
                }
            }
            let got = judge(&r);
            replay.add(got.0 > base.0, || label.clone());
            engine.add(got.1 > base.1, || label);
        }
        replay.say(&format!("live send {name}, beside our replay"));
        engine.say(&format!("live send {name}, beside the engine"));
    }
    Ok(())
}

/// Sends made as the backtest's, while the record says the program could not have sent.
fn while_deaf(day: i64, bot: &[Row], tape: &mut dyn Tape) -> Result<()> {
    let midnight = day * 86_400_000;
    let none = Harm {
        drop: usize::MAX,
        spoil: usize::MAX,
        hour: 48,
    };
    let (sends, events, rows) = made(bot, day, none);
    let clean = Record::read(
        std::slice::from_ref(&sends),
        std::slice::from_ref(&events),
        std::slice::from_ref(&rows),
    )?;
    let base = compare_replay(bot, &clean, day, tape, None).unexplained();
    let Some(t) = clean.sends.get(clean.sends.len() / 2).map(|s| s.ms) else {
        return Ok(());
    };
    let cut = |from: i64, to: i64| {
        let mut out =
            format!("{from}000000\tunit stopped\tx\n{to}000000\tstart\tpid 9 commit made\n");
        for line in events.lines() {
            let ms = line
                .split_once('\t')
                .and_then(|l| l.0.parse::<i64>().ok())
                .map_or(midnight, |ns| ns / 1_000_000);
            if !(from..to).contains(&ms) {
                out += line;
                out.push('\n');
            }
        }
        out
    };
    for (name, events) in [
        ("down", cut(t - 600_000, t + 600_000)),
        ("warming up", cut(t - 900_000, t - 300_000)),
    ] {
        let r = Record::read(
            std::slice::from_ref(&sends),
            &[events],
            std::slice::from_ref(&rows),
        )?;
        let more = compare_replay(bot, &r, day, tape, None)
            .unexplained()
            .saturating_sub(base);
        println!("sends equal to the backtest's, made while {name}: {more} unexplained");
    }
    Ok(())
}

const HOLE_SPOILS: [&str; 10] = [
    "as the archive has it (every one must be proven)",
    "from id shifted by one",
    "from ms shifted by one",
    "from price shifted by a step",
    "to id shifted by one",
    "to ms shifted by one",
    "to price shifted by a step",
    "span doubled",
    "no id between in the archive",
    "the line on another coin",
];

/// A hole claimed over every send of the day and the send gone: only the claim the archive holds may take it out of the count.
/// The archive is made from the store's prints.
fn holes_claimed(day: i64, bot: &[Row], tape: &mut dyn Tape) -> Result<()> {
    let midnight = day * 86_400_000;
    let none = Harm {
        drop: usize::MAX,
        spoil: usize::MAX,
        hour: 48,
    };
    let (sends, events, _) = made(bot, day, none);
    let head: String = sends.lines().take(1).collect();
    let clean = Record::read(&[sends], std::slice::from_ref(&events), &[])?;
    let mut claims = Vec::new();
    for s in &clean.sends {
        let run = tape.run_up(&s.coin, s.ms);
        let step = bot
            .iter()
            .find(|r| r.coin == s.coin && r.kind == RowKind::Send)
            .map_or(1, |r| r.step.max(1));
        match (run.first(), run.last()) {
            (Some(&from), Some(&to)) if to.0 > from.0 + 1 && to.1 > from.1 => {
                claims.push((s.coin.clone(), from, to, step, run));
            }
            _ => {}
        }
    }
    let n = claims.len();
    for (k, name) in HOLE_SPOILS.iter().enumerate() {
        let mut lines = events.clone();
        for (i, (coin, from, to, step, run)) in claims.iter().enumerate() {
            let (mut from, mut to) = (*from, *to);
            let mut coin = coin.as_str();
            match k {
                1 => from.0 += 1,
                2 => from.1 += 1,
                3 => from.2 += step,
                4 => to.0 += 1,
                5 => to.1 += 1,
                6 => to.2 += step,
                7 => to.1 += to.1 - from.1,
                8 => from = run.iter().rev().nth(1).copied().unwrap_or(from),
                9 => {
                    let others = claims.iter().cycle().skip(i + 1).take(n);
                    let other = others.map(|c| c.0.as_str()).find(|c| *c != coin);
                    coin = other.unwrap_or("BTCUSDT");
                }
                _ => {}
            }
            lines += &format!(
                "{}000000\thole\t{coin} from={} from_ms={} from_px={} to={} to_ms={} to_px={} lost={}\n",
                midnight + i64::try_from(i).unwrap_or(0),
                from.0,
                from.1,
                from.2,
                to.0,
                to.1,
                to.2,
                to.0 - from.0 - 1
            );
        }
        let mut r = Record::read(std::slice::from_ref(&head), &[lines], &[])?;
        for (coin, .., run) in &claims {
            let text: String = run
                .iter()
                .map(|&(id, ms, px)| format!("{id},{},1,1,{ms},true\n", crate::rows::fixed(px)))
                .collect();
            r.archive(coin, &text)?;
        }
        let out = compare_replay(bot, &r, day, tape, None);
        let proven = out.count(|v| *v == Verdict::Deaf("hole proven".to_string()));
        println!(
            "{n} holes claimed, sends gone, {name}: {proven} hole proven, {} unexplained",
            out.unexplained()
        );
    }
    Ok(())
}

/// No send made all day, and the record's own words why: each has to be proved outside it.
fn all_gone(day: i64, bot: &[Row], tape: &mut dyn Tape) -> Result<()> {
    let midnight = day * 86_400_000;
    let none = Harm {
        drop: usize::MAX,
        spoil: usize::MAX,
        hour: 48,
    };
    let (sends, events, _) = made(bot, day, none);
    let head: String = sends.lines().take(1).collect();
    let clean = Record::read(&[sends], std::slice::from_ref(&events), &[])?;
    let n = clean.sends.len();
    let coins: BTreeSet<&str> = bot
        .iter()
        .filter(|r| r.kind == RowKind::Send)
        .map(|r| r.coin.as_str())
        .collect();
    let every = |step: i64, line: &dyn Fn(i64) -> String| {
        let mut out = String::new();
        for k in 0..86_400_000 / step {
            out += &format!("{}000000\t{}\n", midnight + k * step, line(k));
        }
        out
    };
    let claims = [
        (
            "a silence every 15 min",
            every(900_000, &|k| {
                format!("coins\tCensus {{ silences: {} }}", k + 1)
            }),
        ),
        (
            "a hole line a coin every 15 min",
            every(900_000, &|_| {
                let lines: Vec<String> = coins
                    .iter()
                    .map(|c| format!("hole\t{c}\t3 ids lost"))
                    .collect();
                lines.join(&format!("\n{midnight}000000\t"))
            }),
        ),
        (
            "no coin open each minute",
            every(60_000, &|_| {
                "coins\tCensus { coins: 500, minutes: 0, open: 0, silences: 0 }".to_string()
            }),
        ),
    ];
    for (name, claim) in claims {
        let r = Record::read(
            std::slice::from_ref(&head),
            &[format!("{events}{claim}")],
            &[],
        )?;
        let out = compare_replay(bot, &r, day, tape, None);
        println!(
            "all {n} sends gone, {name}: {} unexplained",
            out.unexplained()
        );
    }
    let money = Some(Money { order_usd: None });
    for name in ["no size line", "sent ten times", "sent half"] {
        let mut r = record(bot, day)?;
        for s in &mut r.sends {
            match name {
                "no size line" => (s.full, s.sent) = (None, None),
                "sent ten times" => s.sent = s.sent.map(|v| v * 10),
                _ => s.sent = s.sent.map(|v| v / 2),
            }
        }
        let out = compare_replay(bot, &r, day, tape, money);
        println!(
            "all {n} sends, {name}, money asked: {} unexplained",
            out.unexplained()
        );
    }
    first_lot_stuck(day, bot, tape)
}

/// The first lot never closes and every later send is refused `NoRoom`.
fn first_lot_stuck(day: i64, bot: &[Row], tape: &mut dyn Tape) -> Result<()> {
    let Some(first) = bot.iter().find(|r| r.kind == RowKind::Fill) else {
        return Ok(());
    };
    let mut r = record(bot, day)?;
    r.rows = bot
        .iter()
        .filter(|x| {
            let stuck = x.coin == first.coin && x.send_ms == first.send_ms;
            matches!(x.kind, RowKind::Send | RowKind::Fill | RowKind::Exit)
                && x.send_ms <= first.send_ms
                && !(stuck && x.kind == RowKind::Exit)
        })
        .cloned()
        .collect();
    let (kept, later): (Vec<_>, Vec<_>) = std::mem::take(&mut r.sends)
        .into_iter()
        .partition(|s| s.ms <= first.send_ms);
    r.sends = kept;
    r.kept.extend(later.iter().map(|s| Kept {
        side: s.side,
        ms: s.ms,
        extreme: s.extreme,
        why: "NoRoom".to_string(),
    }));
    let out = compare_replay(bot, &r, day, tape, None);
    let n = later.len();
    println!(
        "first lot never closed, {n} later sends refused NoRoom: {} unexplained",
        out.unexplained()
    );
    Ok(())
}

pub fn run(day: i64, engine: &[Row], bot: &[Row], tape: &mut dyn Tape) -> Result<()> {
    rows_spoiled(engine, bot, tape)?;
    live_spoiled(day, engine, bot, tape)?;
    while_deaf(day, bot, tape)?;
    all_gone(day, bot, tape)?;
    holes_claimed(day, bot, tape)?;
    room_and_price(day, bot, tape)
}
