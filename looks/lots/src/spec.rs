//! A row, as it is written on the command line or in a file: `[name:] [preset] key=value ...`.

use anyhow::{bail, ensure, Context, Result};
use sitecount::brake::{Form, Mark, LAUNCH};

use crate::table::CAP;

/// The longest life of a stick's order the table holds, ms.
pub const LIFE_MAX: i64 = 60;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Road {
    /// every order's flight is this many ms
    Ms(i64),
    /// as in life: the sends late as the news were, the order's own way of this many ms at the middle
    Life(f64),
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
    /// coins left out
    pub drop: Vec<String>,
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
            drop: Vec::new(),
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

fn usd(s: &str) -> Result<f64> {
    Ok(if s == "none" {
        f64::INFINITY
    } else {
        s.parse().with_context(|| format!("$ {s}"))?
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
            spec.life = value.parse()?;
            ensure!(
                spec.life <= LIFE_MAX,
                "the table holds lives up to {LIFE_MAX} ms"
            );
        }
        "room" => spec.room = usd(value)?,
        "caps" => {
            let (s, c) = value.split_once(',').unwrap_or((value, value));
            spec.caps = (usd(s)?, usd(c)?);
        }
        "big" => {
            spec.big = if value == "off" {
                None
            } else {
                Some(value.parse()?)
            }
        }
        "under" => spec.under = value.parse::<f64>()? / 100.0,
        "bigmax" => spec.big_max = usd(value)?,
        "brake" => match value {
            "on" => spec.brake = spec.brake.or(Some(LAUNCH)),
            "off" => spec.brake = None,
            _ => bail!("brake=on|off"),
        },
        "marks" => {
            let v = value
                .split(',')
                .map(|x| Ok(x.parse::<f64>()? / 100.0))
                .collect::<Result<Vec<f64>>>()?;
            spec.brake = Some(match v.as_slice() {
                [on, off] => Form {
                    half: Mark { on: *on, off: *off },
                    quarter: None,
                },
                [on, off, q_on, q_off] => Form {
                    half: Mark { on: *on, off: *off },
                    quarter: Some(Mark {
                        on: *q_on,
                        off: *q_off,
                    }),
                },
                _ => bail!("marks=half_on,half_off[,quarter_on,quarter_off] in %"),
            });
        }
        "coin" => {
            spec.coin = if value == "off" {
                None
            } else {
                let (h, at) = value.split_once(',').context("coin=off|hours,$")?;
                Some((h.parse::<i64>()? * 3_600_000, at.parse()?))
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
            spec.road = match value.split_once(':') {
                Some(("life", way)) => Road::Life(way.parse()?),
                _ => Road::Ms(value.parse().with_context(|| format!("road {value}"))?),
            }
        }
        "missed" => spec.missed = Some(value.parse::<f64>()? / 100.0),
        "first" => spec.first = Some(value.parse()?),
        "drop" => spec.drop = value.split(',').map(str::to_owned).collect(),
        x => bail!("no key {x}"),
    }
    Ok(())
}

/// One row's text. A name is what stands before the first `:` when no `=` does; without it the text is the name.
pub fn parse(text: &str) -> Result<Spec> {
    let text = text.trim();
    let (name, rest) = match text.split_once(':') {
        Some((name, rest)) if !name.contains('=') => (name.trim(), rest.trim()),
        _ => (text, text),
    };
    let mut words = rest.split_whitespace().peekable();
    let mut spec = match words.peek() {
        Some(w) if !w.contains('=') => preset(words.next().unwrap_or_default())?,
        _ => Spec::default(),
    };
    for w in words {
        let (key, value) = w
            .split_once('=')
            .with_context(|| format!("{w}: key=value"))?;
        set(&mut spec, key, value).with_context(|| w.to_owned())?;
    }
    name.clone_into(&mut spec.name);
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
