//! The bot's state on disk (spec 16A.14): the brake, the launch line, open orders, coins held, the last order number, the number of
//! the run, the time of writing and the time of the account's last trade heard. One text file, coins by name, a sum over the whole at
//! its end; written beside and then renamed. A file that is not whole is an error, never a fresh state. An **old** file is told by
//! its mark: a trade on the account newer than it is «not ours» ([`crate::Hands`]).

use std::io::{self, Write};
use std::path::Path;

use alpha_bot::size::{Brake, Launch, Risk};
use alpha_bot::types::{Coin, Kind, Order, OrderId, Side};
use alpha_bot_wire::Coins;

use crate::ledger::{Holding, Ledger};

pub const NAME: &str = "state.txt";
const HEAD: &str = "alpha-bot state 2";

/// What is kept.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub risk: Risk,
    pub ledger: Ledger,
    /// The number of the run that wrote it: every run's is larger than the one before ([`next_run`]).
    pub run: u64,
    pub written_ms: i64,
    /// The exchange's time of the last trade of the account the bot heard; 0 = none ever.
    pub mark_ms: i64,
}

/// The number of a new run: above the last one, and above the seconds of its start, so that a lost file repeats none.
pub fn next_run(saved: Option<&State>, now_s: u64) -> u64 {
    saved.map_or(now_s, |s| now_s.max(s.run.saturating_add(1)))
}

/// Why a file is not taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Torn, edited, or of another version.
    NotWhole,
    /// Whole, but it names a coin that the exchange's list does not hold.
    UnknownCoin(String),
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refused::NotWhole => f.write_str("the state file is not whole"),
            Refused::UnknownCoin(name) => write!(
                f,
                "the state file has orders or coins in {name}, which is not on the exchange's list"
            ),
        }
    }
}

fn side(s: Side) -> &'static str {
    match s {
        Side::Long => "long",
        Side::Short => "short",
    }
}

const KINDS: [(Kind, &str); 5] = [
    (Kind::Entry, "entry"),
    (Kind::Take, "take"),
    (Kind::StopLimit, "stop"),
    (Kind::OwnStop, "own"),
    (Kind::Market, "market"),
];

/// FNV-1a: tells a torn or edited file, not an attacker.
fn sum(text: &[u8]) -> u64 {
    text.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

pub fn write(state: &State, coins: &Coins) -> String {
    let (b, l) = (state.risk.brake, state.risk.launch);
    let name = |c: Coin| {
        coins.get(c).map_or("?".into(), |c| {
            String::from_utf8_lossy(c.symbol.as_bytes()).into_owned()
        })
    };
    let mut out = format!("{HEAD}\nrisk {} {} {}", b.sum, b.peak, u8::from(b.half));
    out += &format!(" {} {} {}", u8::from(b.quarter), l.lots, l.small_lots);
    out += &format!(" {} {}\n", u8::from(l.small), u8::from(l.off));
    out += &format!("last {}\n", state.ledger.last_id);
    out += &format!("run {} {} {}\n", state.run, state.written_ms, state.mark_ms);
    for r in state.ledger.open() {
        let kind = KINDS.iter().find(|k| k.0 == r.kind).map_or("?", |k| k.1);
        out += &format!(
            "order {} {} {} {} {kind} {} {} {}\n",
            r.id,
            r.start,
            name(r.coin),
            side(r.side),
            r.px,
            r.qty,
            r.filled
        );
    }
    for h in state.ledger.holdings() {
        out += &format!(
            "held {} {} {} {}\n",
            name(h.coin),
            side(h.side),
            h.qty,
            h.cost
        );
    }
    let sum = sum(out.as_bytes());
    out + &format!("end {sum:016x}\n")
}

pub fn read(text: &str, coins: &Coins) -> Result<State, Refused> {
    let body = whole(text).ok_or(Refused::NotWhole)?;
    let unknown = body.lines().find_map(|line| {
        let words: Vec<&str> = line.split(' ').collect();
        let name = match words.as_slice() {
            ["order", _, _, name, ..] | ["held", name, ..] => *name,
            _ => return None,
        };
        coins
            .find(name.as_bytes())
            .is_none()
            .then(|| name.to_string())
    });
    if let Some(name) = unknown {
        return Err(Refused::UnknownCoin(name));
    }
    parse(body, coins).ok_or(Refused::NotWhole)
}

/// The text before its sum, if the sum is right.
fn whole(text: &str) -> Option<&str> {
    let at = text.rfind("end ")?;
    let (body, end) = text.split_at_checked(at)?;
    let said = u64::from_str_radix(end.strip_prefix("end ")?.strip_suffix('\n')?, 16).ok()?;
    (said == sum(body.as_bytes())).then_some(body)
}

fn parse(body: &str, coins: &Coins) -> Option<State> {
    let mut lines = body.lines();
    if lines.next()? != HEAD {
        return None;
    }
    let mut state = State::default();
    let (mut risk, mut last, mut run) = (false, None, false);
    let num = |w: &str| w.parse::<i64>().ok();
    let small = |w: &str| w.parse::<u32>().ok();
    let side = |w: &str| match w {
        "long" => Some(Side::Long),
        "short" => Some(Side::Short),
        _ => None,
    };
    let mut held = 0;
    for line in lines {
        let words: Vec<&str> = line.split(' ').collect();
        match words.as_slice() {
            ["risk", sum, peak, half, quarter, lots, small_lots, is_small, off] => {
                let flag = |w: &str| matches!(w, "0" | "1").then_some(w == "1");
                state.risk = Risk {
                    brake: Brake {
                        sum: num(sum)?,
                        peak: num(peak)?,
                        half: flag(half)?,
                        quarter: flag(quarter)?,
                    },
                    launch: Launch {
                        lots: small(lots)?,
                        small_lots: small(small_lots)?,
                        small: flag(is_small)?,
                        off: flag(off)?,
                    },
                };
                risk = true;
            }
            ["last", n] => last = Some(small(n)?),
            ["run", n, written, mark] => {
                state.run = n.parse().ok()?;
                (state.written_ms, state.mark_ms) = (num(written)?, num(mark)?);
                run = true;
            }
            ["order", id, start, name, s, kind, px, qty, filled] => {
                let order = Order {
                    id: OrderId(small(id)?),
                    coin: coins.find(name.as_bytes())?,
                    side: side(s)?,
                    kind: KINDS.iter().find(|k| k.1 == *kind)?.0,
                    px: num(px)?,
                    qty: num(qty)?,
                    sig_ms: 0,
                    at_ms: 0,
                };
                state
                    .ledger
                    .restore(&order, start.parse().ok()?, num(filled)?);
            }
            ["held", name, s, qty, cost] => {
                *state.ledger.held.get_mut(held)? = Holding {
                    coin: coins.find(name.as_bytes())?,
                    side: side(s)?,
                    qty: num(qty)?,
                    cost: num(cost)?,
                };
                held += 1;
            }
            _ => return None,
        }
    }
    state.ledger.last_id = state.ledger.last_id.max(last?);
    (risk && run && !state.ledger.spilt).then_some(state)
}

pub fn save(dir: &Path, state: &State, coins: &Coins) -> io::Result<()> {
    save_through(dir, "state.tmp", state, coins)
}

/// The same through a temporary file of the caller's own: two writers never share one.
pub fn save_through(dir: &Path, tmp: &str, state: &State, coins: &Coins) -> io::Result<()> {
    let tmp = dir.join(tmp);
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(write(state, coins).as_bytes())?;
    f.sync_all()?;
    std::fs::rename(tmp, dir.join(NAME))?;
    // the name itself
    std::fs::File::open(dir)?.sync_all()
}

/// `Ok(None)` = there is no file: the first run.
pub fn load(dir: &Path, coins: &Coins) -> io::Result<Option<State>> {
    let text = match std::fs::read_to_string(dir.join(NAME)) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let refused = |why: Refused| io::Error::new(io::ErrorKind::InvalidData, why.to_string());
    read(&text, coins).map(Some).map_err(refused)
}

#[cfg(test)]
mod tests {
    use alpha_bot_wire::{Contract, Symbol};

    use super::*;

    fn coins() -> Coins {
        Coins::new(vec![Contract {
            symbol: Symbol::new(b"BTCUSDT").unwrap(),
            tick: 100,
            step: 100,
        }])
    }

    #[test]
    fn read_back_whole_and_never_torn() {
        let mut state = State::default();
        state.risk.brake.sum = -5;
        state.risk.launch.lots = 3;
        let order = Order {
            id: OrderId(12),
            coin: Coin(0),
            side: Side::Short,
            kind: Kind::Take,
            px: 100,
            qty: 500,
            sig_ms: 0,
            at_ms: 0,
        };
        state.ledger.restore(&order, 7, 200);
        (state.run, state.written_ms, state.mark_ms) = (9, 8, 7);
        state.ledger.held[0] = Holding {
            coin: Coin(0),
            side: Side::Short,
            qty: 500,
            cost: 9,
        };
        let text = write(&state, &coins());
        assert_eq!(read(&text, &coins()), Ok(state));
        for n in 0..text.len() {
            assert_eq!(
                read(&text[..n], &coins()),
                Err(Refused::NotWhole),
                "cut at {n}"
            );
        }
        assert_eq!(
            read(&text.replace("-5", "-4"), &coins()),
            Err(Refused::NotWhole)
        );
        let other = Coins::new(vec![Contract {
            symbol: Symbol::new(b"ADAUSDT").unwrap(),
            tick: 100,
            step: 100,
        }]);
        let why = Refused::UnknownCoin("BTCUSDT".into());
        assert_eq!(read(&text, &other), Err(why));
        let dir = std::env::temp_dir().join(format!("alpha-hands-state-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(load(&dir, &coins()).unwrap(), None);
        save(&dir, &state, &coins()).unwrap();
        assert_eq!(load(&dir, &coins()).unwrap(), Some(state));
        std::fs::write(dir.join(NAME), "").unwrap();
        assert!(load(&dir, &coins()).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
