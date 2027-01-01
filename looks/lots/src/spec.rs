//! A row, as it is written on the command line or in a file: `[name:] [preset] key=value ...`.

use std::ops::RangeInclusive;

use anyhow::{bail, ensure, Context, Result};
use sitecount::brake::{Form, Mark, LAUNCH};

use crate::deal::Beside;

use crate::table::{CAP, STEP, TOP};

/// The longest life of a stick's order the table holds, ms.
pub const LIFE_MAX: i64 = 60;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Road {
    /// every order's flight is this many ms
    Ms(i64),
    /// as in life: the sends late as the news were, the order's own way of this many ms at the middle
    Life(f64),
}

/// What the lots sent in a busy minute take: the slow road's own lot, or none where the lot won.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Busy {
    Ms(i64),
    Won,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Spec {
    pub name: String,
    /// the sticks of the list's coins, and of still coins outside it
    pub s: bool,
    pub c: bool,
    /// a stick is kept if it filled this many ms after the arrival or less
    pub life: i64,
    /// the most out at a time, $
    pub room: f64,
    /// the most $ of a stick's order: (S, the still ones)
    pub caps: (f64, f64),
    /// version 4's order times this while the fall of the closed $ is under `under` of the deposit, at most `big_max` $
    pub big: Option<f64>,
    pub under: f64,
    pub big_max: f64,
    /// the launch brake and its marks
    pub brake: Option<Form>,
    /// (window ms, $): no order on a coin whose closed $ over the window are that low or lower
    pub coin: Option<(i64, f64)>,
    /// every stopped lot sold at the market at once
    pub market: bool,
    pub road: Road,
    /// the share of each grid's fast winners missed, drawn at random
    pub missed: Option<f64>,
    /// the fills of the first this many ms after the arrival are missed
    pub first: Option<i64>,
    /// (coins, what): the minutes in which sends of that many coins and more were made are late together
    pub busy: Option<(usize, Busy)>,
    /// coins left out
    pub drop: Vec<String>,
    /// UTC days, since 1970, whose filled lots are left out
    pub cut: Vec<i64>,
    /// the lots whose send had no picture of the book are left out
    pub blind: bool,
    /// the room and «one lot a coin and side» are judged at the order's fill, a replay's convention; else at its send, by what
    /// is open or already on its way
    pub at_fill: bool,
    /// version 4's order is refused while a stick is on its coin and side (a stick beside an open lot always is)
    pub apart: bool,
    /// every order sent, filled or not, holds its $ and its coin and side from its send until it is gone
    pub resting: bool,
    /// under `resting`: a version 4 order cancels a stick that still rests on its coin and side, else it is refused
    pub cancel: bool,
    /// version 4 goes beside a stick of its coin and side, resting or filled, at the room left
    pub beside: Beside,
}

impl Default for Spec {
    /// Version 4 under the launch brake at 4 ms.
    fn default() -> Self {
        Spec {
            name: String::new(),
            s: false,
            c: false,
            life: 20,
            room: 500.0,
            caps: (f64::INFINITY, f64::INFINITY),
            big: None,
            under: 0.01,
            big_max: CAP,
            brake: Some(LAUNCH),
            coin: None,
            market: false,
            road: Road::Ms(4),
            missed: None,
            first: None,
            busy: None,
            drop: Vec::new(),
            cut: Vec::new(),
            blind: false,
            at_fill: false,
            apart: true,
            resting: false,
            cancel: false,
            beside: Beside::Off,
        }
    }
}

/// The named rows of `kb/task/TK-1125/double-set.md`.
fn preset(name: &str) -> Result<Spec> {
    let v4 = Spec::default();
    let set = Spec {
        s: true,
        ..v4.clone()
    };
    let d4 = Spec {
        c: true,
        room: 1_000.0,
        ..set.clone()
    };
    Ok(match name.to_ascii_lowercase().as_str() {
        "v4" => v4,
        "set" => set,
        "d4" => d4,
        "dc" => Spec {
            coin: Some((4 * 3_600_000, -8.0)),
            ..d4
        },
        "f" => Spec {
            big: Some(2.0),
            ..d4
        },
        x => bail!("no preset {x} (v4, set, d4, dc, f)"),
    })
}

/// A finite number the key takes, else the error that says what it takes.
fn number(value: &str, takes: &str, ok: impl Fn(f64) -> bool) -> Result<f64> {
    value
        .parse::<f64>()
        .ok()
        .filter(|&x| x.is_finite() && ok(x))
        .with_context(|| takes.to_owned())
}

/// A whole number of `range` the key takes.
fn whole(value: &str, takes: &str, range: RangeInclusive<i64>) -> Result<i64> {
    value
        .parse::<i64>()
        .ok()
        .filter(|x| range.contains(x))
        .with_context(|| takes.to_owned())
}

/// $ over 0, or `none` for no ceiling.
fn usd(value: &str, takes: &str) -> Result<f64> {
    if value == "none" {
        return Ok(f64::INFINITY);
    }
    number(value, takes, |x| x > 0.0)
}

/// The marks of the launch brake, shares of the deposit.
fn marks(value: &str) -> Result<Form> {
    const TAKES: &str = "marks=half_on,half_off[,quarter_on,quarter_off]: % with 0 < off <= on <= 100, the quarter's marks no lower than the half's";
    let v = value
        .split(',')
        .map(|x| Ok(number(x, TAKES, |x| x > 0.0 && x <= 100.0)? / 100.0))
        .collect::<Result<Vec<f64>>>()?;
    Ok(match *v.as_slice() {
        [on, off] if off <= on => Form {
            half: Mark { on, off },
            quarter: None,
        },
        [on, off, q_on, q_off] if off <= on && q_off <= q_on && on <= q_on && off <= q_off => {
            Form {
                half: Mark { on, off },
                quarter: Some(Mark {
                    on: q_on,
                    off: q_off,
                }),
            }
        }
        _ => bail!(TAKES),
    })
}

fn set(spec: &mut Spec, key: &str, value: &str) -> Result<()> {
    match key {
        "streams" => {
            let got: Vec<&str> = value.split(',').collect();
            ensure!(
                got.first() == Some(&"v4") && got.iter().all(|x| ["v4", "s", "c"].contains(x)),
                "streams=v4[,s][,c]"
            );
            spec.s = got.contains(&"s");
            spec.c = got.contains(&"c");
        }
        "life" => {
            spec.life = whole(value, "life= takes whole ms, 1 to 60", 1..=LIFE_MAX)?;
        }
        "room" => spec.room = usd(value, "room= takes $ over 0, or none")?,
        "caps" => {
            const TAKES: &str = "caps=$ or caps=S,c: $ over 0, or none";
            let (s, c) = value.split_once(',').unwrap_or((value, value));
            spec.caps = (usd(s, TAKES)?, usd(c, TAKES)?);
        }
        "big" => {
            const TAKES: &str = "big= takes off, or a multiple from 0.01 to 4 in steps of 0.01";
            spec.big = if value == "off" {
                None
            } else {
                Some(number(value, TAKES, |k| {
                    (0.01..=TOP).contains(&k) && (k / STEP - (k / STEP).round()).abs() < 1e-6
                })?)
            }
        }
        "under" => {
            const TAKES: &str = "under= takes % of the deposit, over 0 and up to 100";
            spec.under = number(value, TAKES, |x| x > 0.0 && x <= 100.0)? / 100.0;
        }
        "bigmax" => spec.big_max = usd(value, "bigmax= takes $ over 0, or none")?,
        "brake" => match value {
            "on" => spec.brake = spec.brake.or(Some(LAUNCH)),
            "off" => spec.brake = None,
            _ => bail!("brake=on|off"),
        },
        "marks" => spec.brake = Some(marks(value)?),
        "coin" => {
            const TAKES: &str = "coin=off|hours,$: whole hours from 1 to 10000, $ of 0 or under";
            spec.coin = if value == "off" {
                None
            } else {
                let (h, at) = value.split_once(',').context(TAKES)?;
                let hours = whole(h, TAKES, 1..=10_000)?;
                Some((hours * 3_600_000, number(at, TAKES, |x| x <= 0.0)?))
            }
        }
        "stop" => {
            spec.market = match value {
                "limit" => false,
                "now" => true,
                _ => bail!("stop=limit|now"),
            }
        }
        "road" => {
            const TAKES: &str = "road=3|4|6|8|life:MS, MS from 0 to 100";
            spec.road = match value.split_once(':') {
                Some(("life", way)) => {
                    Road::Life(number(way, TAKES, |x| (0.0..=100.0).contains(&x))?)
                }
                _ => Road::Ms(match value {
                    "3" => 3,
                    "4" => 4,
                    "6" => 6,
                    "8" => 8,
                    _ => bail!(TAKES),
                }),
            }
        }
        "missed" => {
            const TAKES: &str = "missed= takes % of the fast winners, 0 to 100";
            spec.missed = Some(number(value, TAKES, |x| (0.0..=100.0).contains(&x))? / 100.0);
        }
        "first" => {
            spec.first = Some(whole(
                value,
                "first= takes whole ms, 0 to 60",
                0..=LIFE_MAX,
            )?)
        }
        "busy" => {
            const TAKES: &str = "busy=COINS:3|4|6|8|won, COINS from 1 to 1000";
            let (coins, what) = value.split_once(':').context(TAKES)?;
            let coins = coins.parse::<usize>().ok().context(TAKES)?;
            ensure!((1..=1_000).contains(&coins), TAKES);
            let what = match what {
                "won" => Busy::Won,
                "3" => Busy::Ms(3),
                "4" => Busy::Ms(4),
                "6" => Busy::Ms(6),
                "8" => Busy::Ms(8),
                _ => bail!(TAKES),
            };
            spec.busy = Some((coins, what));
        }
        "drop" => {
            let coins: Vec<String> = value.split(',').map(str::to_owned).collect();
            ensure!(coins.iter().all(|c| !c.is_empty()), "drop=COIN[,COIN]");
            spec.drop = coins;
        }
        "cut" => {
            spec.cut = value
                .split(',')
                .map(|d| day(d).with_context(|| format!("cut=YYYY-MM-DD[,YYYY-MM-DD]: {d}")))
                .collect::<Result<_>>()?;
        }
        "blind" => {
            spec.blind = match value {
                "drop" => true,
                "keep" => false,
                _ => bail!("blind=drop|keep"),
            }
        }
        "judge" => {
            spec.at_fill = match value {
                "send" => false,
                "fill" => true,
                _ => bail!("judge=send|fill"),
            }
        }
        "apart" => {
            spec.apart = match value {
                "on" => true,
                "off" => false,
                _ => bail!("apart=on|off"),
            }
        }
        "beside" => {
            spec.beside = match value {
                "off" => Beside::Off,
                "room" => Beside::Room,
                "pair" => Beside::Pair,
                _ => bail!("beside=off|room|pair"),
            }
        }
        "resting" => {
            spec.resting = match value {
                "on" => true,
                "off" => false,
                _ => bail!("resting=on|off"),
            }
        }
        "rests" => {
            spec.cancel = match value {
                "refuse" => false,
                "cancel" => true,
                _ => bail!("rests=refuse|cancel"),
            }
        }
        x => bail!("no key {x}"),
    }
    Ok(())
}

/// Days since 1970 of a `YYYY-MM-DD`.
fn day(text: &str) -> Option<i64> {
    let mut parts = text.split('-').map(str::parse::<i64>);
    let (y, m, d) = (
        parts.next()?.ok()?,
        parts.next()?.ok()?,
        parts.next()?.ok()?,
    );
    if parts.next().is_some() {
        return None;
    }
    let early = y - i64::from(m <= 2);
    let era = early.div_euclid(400);
    let yoe = early - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    let day = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    // a day the calendar does not have reads back as another
    (crate::measure::civil(day) == (y, m, d)).then_some(day)
}

/// Keys that would change nothing, or something other than they say, beside each other.
fn together(spec: &Spec, given: &[(&str, &str)]) -> Result<()> {
    let has = |key: &str| given.iter().any(|x| x.0 == key);
    ensure!(
        !(has("marks") && given.contains(&("brake", "off"))),
        "marks= and brake=off cannot go together"
    );
    ensure!(
        spec.brake.is_some() || (spec.big.is_none() && !has("under")),
        "brake=off has no fall to read: big= and under= cannot go with it (add big=off)"
    );
    ensure!(
        spec.big.is_some() || (!has("under") && !has("bigmax")),
        "under= and bigmax= are read with big= only"
    );
    ensure!(
        spec.s || spec.c || (!has("life") && !has("caps")),
        "life= and caps= are the sticks': add streams=v4,s[,c] or a preset set|d4|dc|f"
    );
    ensure!(
        spec.s || spec.c || !has("apart"),
        "apart= is the sticks': add streams=v4,s[,c] or a preset set|d4|dc|f"
    );
    ensure!(
        spec.c || !given.iter().any(|x| x.0 == "caps" && x.1.contains(',')),
        "caps=S,c names a cap of the still sticks and the row has none: caps=$, or streams=v4,s,c or a preset d4|dc|f"
    );
    ensure!(
        spec.missed.is_none() || matches!(spec.road, Road::Ms(_)),
        "missed= goes with road=3|4|6|8 only"
    );
    ensure!(
        spec.busy.is_none() || (matches!(spec.road, Road::Ms(_)) && spec.missed.is_none()),
        "busy= goes with road=3|4|6|8 only, without missed="
    );
    ensure!(
        spec.resting || !has("rests"),
        "rests= is read with resting=on only"
    );
    ensure!(
        spec.beside == Beside::Off
            || (!spec.at_fill && spec.apart && !spec.cancel && spec.big.is_none()),
        "beside= is version 4 beside a stick at the send: judge=send, apart=on, rests=refuse, no big="
    );
    ensure!(
        !spec.resting
            || (!spec.at_fill
                && spec.apart
                && matches!(spec.road, Road::Ms(_))
                && spec.missed.is_none()
                && spec.first.is_none()
                && spec.busy.is_none()),
        "resting=on holds the orders from their send on a flight: judge=send, apart=on, road=3|4|6|8, no missed= or first="
    );
    Ok(())
}

/// One row's text. A name is what stands before the first `:` when no `=` does; without it the text is the name. A name
/// that begins with a preset's (`f, wide`) asks for that preset after the `:`. The printed name ends with `[send]` or `[fill]`,
/// the moment the row is judged at.
pub fn parse(text: &str) -> Result<Spec> {
    let text = text.trim();
    let (name, rest, named) = match text.split_once(':') {
        Some((name, rest)) if !name.contains('=') => (name.trim(), rest.trim(), true),
        _ => (text, text, false),
    };
    let mut words = rest.split_whitespace().peekable();
    let head = name.split(|c: char| !c.is_ascii_alphanumeric()).next();
    if let Some(head) = head.filter(|&h| named && preset(h).is_ok()) {
        ensure!(
            words.peek().is_some_and(|w| w.eq_ignore_ascii_case(head)),
            "`{name}:` begins with a preset's name: write `{name}: {head} ...`, or begin it with another word"
        );
    }
    let mut spec = match words.peek() {
        Some(w) if !w.contains('=') => preset(words.next().unwrap_or_default())?,
        _ => Spec::default(),
    };
    let mut given = Vec::new();
    for w in words {
        let (key, value) = w
            .split_once('=')
            .with_context(|| format!("{w}: key=value"))?;
        ensure!(
            !given.iter().any(|x: &(&str, &str)| x.0 == key),
            "{key}= is given twice: {text}"
        );
        set(&mut spec, key, value).with_context(|| w.to_owned())?;
        given.push((key, value));
    }
    together(&spec, &given).with_context(|| text.to_owned())?;
    let judged = if spec.at_fill { "fill" } else { "send" };
    spec.name = format!("{name} [{judged}]");
    Ok(spec)
}

/// The rows of a file: one a line, `#` starts a comment.
pub fn file(text: &str) -> Result<Vec<Spec>> {
    text.lines()
        .map(|l| l.split('#').next().unwrap_or("").trim())
        .filter(|l| !l.is_empty())
        .map(parse)
        .collect()
}
