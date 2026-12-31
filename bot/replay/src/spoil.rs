//! The verifier's spoils (`tk1129-verifier-2027-01-01-replay.md`) over stored rows: one spoiled copy at a time through the two
//! comparisons; a spoil is found when more is unexplained than on the clean copy. No engine run.

use std::collections::BTreeSet;

use alpha_bot::types::{Side, E8};
use anyhow::{ensure, Result};

use crate::live::{compare_engine, compare_replay, made, Harm, Kept, Record};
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
    ("coin", |r| with(r, |r| r.coin = "BTCUSDT".to_string())),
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
        println!("{name}\t{} of {}", self.found, self.of);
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

const LOT_SPOILS: [(&str, LotSpoil); 9] = [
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
            rest.extend(f(lot));
            found.add(hit(&rest), || format!("{coin} send {send}"));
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
    let (sends, events) = made(bot, day, none);
    Record::read(&[sends], &[events], &[])
}

fn live_spoiled(day: i64, engine: &[Row], bot: &[Row], tape: &mut dyn Tape) -> Result<()> {
    let mut judge = |r: &Record| {
        let replay = compare_replay(bot, r, day, tape).unexplained();
        (replay, compare_engine(engine, bot, r, tape).unexplained())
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
            price: s.price,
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
                1 => s.coin = "BTCUSDT".to_string(),
                2 => s.price += step(&s.coin),
                3 => s.price -= step(&s.coin),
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
    let (sends, events) = made(bot, day, none);
    let clean = Record::read(
        std::slice::from_ref(&sends),
        std::slice::from_ref(&events),
        &[],
    )?;
    let base = compare_replay(bot, &clean, day, tape).unexplained();
    let Some(t) = clean.sends.get(clean.sends.len() / 2).map(|s| s.ms) else {
        return Ok(());
    };
    let coin = clean
        .sends
        .get(clean.sends.len() / 2)
        .map(|s| s.coin.clone());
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
    let hole = format!(
        "{events}{}000000\thole\t{}\t3 ids lost\n",
        t - 60_000,
        coin.unwrap_or_default()
    );
    for (name, events) in [
        ("down", cut(t - 600_000, t + 600_000)),
        ("warming up", cut(t - 900_000, t - 300_000)),
        ("after lost prints", hole),
    ] {
        let r = Record::read(std::slice::from_ref(&sends), &[events], &[])?;
        let more = compare_replay(bot, &r, day, tape)
            .unexplained()
            .saturating_sub(base);
        println!("sends equal to the backtest's, made while {name}: {more} unexplained");
    }
    Ok(())
}

pub fn run(day: i64, engine: &[Row], bot: &[Row], tape: &mut dyn Tape) -> Result<()> {
    rows_spoiled(engine, bot, tape)?;
    live_spoiled(day, engine, bot, tape)?;
    while_deaf(day, bot, tape)
}
