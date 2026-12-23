//! The two files of the pass and our own lots, as rows.

use crate::wickentry::newhighs::event::DAY_MS;
use crate::wickentry::newhighs::tsv::{self, Row};
use anyhow::Result;
use std::path::Path;

/// 1 October 2026, the first seen day: the 3-day blocks and the halves start from it.
pub const FIRST_DAY: i64 = 20_727;
/// The second half starts 9 November 2026.
pub const HALF_DAY: i64 = FIRST_DAY + 39;
/// The last seen day, 18 December 2026.
pub const LAST_DAY: i64 = FIRST_DAY + 78;

#[derive(Clone, Debug, Default)]
pub struct Ev {
    pub book: String,
    pub depth: String,
    pub sym: String,
    pub d: i64,
    pub month: String,
    pub t_ev: i64,
    pub leg: f64,
    pub filled: bool,
    pub t_fill: i64,
    pub refused: i64,
    pub blow: bool,
    pub jump: Option<f64>,
    pub t_last: i64,
}

impl Ev {
    pub fn day(&self) -> i64 {
        self.t_ev.div_euclid(DAY_MS)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Out {
    pub how: u8,
    pub t: i64,
    pub price: i64,
    pub gross: f64,
    pub net: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Lot {
    pub book: String,
    pub depth: String,
    pub sym: String,
    pub d: i64,
    pub s: i64,
    pub month: String,
    pub t_ev: i64,
    pub t_fill: i64,
    pub entry: i64,
    pub stop: i64,
    pub target: i64,
    pub step_pct: f64,
    pub blow: bool,
    pub jump: f64,
    pub zero_gross: f64,
    pub zero_win: f64,
    pub mfe: f64,
    pub mae: f64,
    pub under_min: f64,
    /// in the order of `run::EXITS`
    pub out: [Out; 5],
}

impl Lot {
    pub fn day(&self) -> i64 {
        self.t_fill.div_euclid(DAY_MS)
    }

    /// The 3-day block of the calendar, from the first seen day.
    pub fn block(&self) -> String {
        format!("{}", (self.day() - FIRST_DAY).div_euclid(3))
    }

    pub fn coin_day(&self) -> String {
        format!("{}:{}", self.sym, self.day())
    }

    /// The exit `x` of `run::EXITS`.
    pub fn exit(&self, x: usize) -> Out {
        self.out.get(x).copied().unwrap_or_default()
    }

    pub fn tgt(&self) -> Out {
        self.out[0]
    }
}

/// `how` of an exit as a number: 0 take, 1 stop, 2 time, 3 macd, 4 end.
pub fn how_code(s: &str) -> u8 {
    match s {
        "take" | "through" => 0,
        "stop" => 1,
        "time" => 2,
        "macd" => 3,
        _ => 4,
    }
}

pub const HOW_TAKE: u8 = 0;
pub const HOW_STOP_OUT: u8 = 1;
pub const HOW_TIME: u8 = 2;

pub fn events(path: &Path) -> Result<Vec<Ev>> {
    let t = tsv::read(path)?;
    t.require(
        &crate::wickentry::explosion::run::EVENT_HEADER
            .split('\t')
            .collect::<Vec<_>>(),
    )?;
    Ok(t.rows()
        .map(|r| Ev {
            book: r.str("book").to_string(),
            depth: r.str("depth").to_string(),
            sym: r.str("sym").to_string(),
            d: r.i("d"),
            month: r.str("month").to_string(),
            t_ev: r.i("t_ev"),
            leg: r.f("leg_pct").unwrap_or(0.0),
            filled: r.i("filled") == 1,
            t_fill: r.i("t_fill"),
            refused: r.i("refused"),
            blow: r.i("blow") == 1,
            jump: r.f("jump"),
            t_last: r.i("t_last"),
        })
        .collect())
}

fn out(r: Row, x: &str) -> Out {
    Out {
        how: how_code(r.str(&format!("{x}_how"))),
        t: r.i(&format!("{x}_t")),
        price: r.i(&format!("{x}_price")),
        gross: r.f(&format!("{x}_gross")).unwrap_or(0.0),
        net: r.f(&format!("{x}_net")).unwrap_or(0.0),
    }
}

pub fn lots(path: &Path) -> Result<Vec<Lot>> {
    let t = tsv::read(path)?;
    t.require(
        &crate::wickentry::explosion::run::LOT_HEADER
            .split('\t')
            .collect::<Vec<_>>(),
    )?;
    Ok(t.rows()
        .map(|r| Lot {
            book: r.str("book").to_string(),
            depth: r.str("depth").to_string(),
            sym: r.str("sym").to_string(),
            d: r.i("d"),
            s: r.i("s"),
            month: r.str("month").to_string(),
            t_ev: r.i("t_ev"),
            t_fill: r.i("t_fill"),
            entry: r.i("entry"),
            stop: r.i("stop"),
            target: r.i("target"),
            step_pct: r.f("step_pct").unwrap_or(0.0),
            blow: r.i("blow") == 1,
            jump: r.f("jump").unwrap_or(0.0),
            zero_gross: r.f("zero_gross").unwrap_or(0.0),
            zero_win: r.f("zero_win").unwrap_or(0.0),
            mfe: r.f("mfe").unwrap_or(0.0),
            mae: r.f("mae").unwrap_or(0.0),
            under_min: r.f("under_min").unwrap_or(0.0),
            out: crate::wickentry::explosion::run::EXITS.map(|x| out(r, x)),
        })
        .collect())
}

/// One of our own lots of cell 1504 (mended exits).
#[derive(Clone, Debug)]
pub struct Own {
    pub sym: String,
    pub grid: i64,
    pub s: i64,
    pub t_in: i64,
    /// R at the lot's own stop distance
    pub r: f64,
    /// out by the stop within a second of the fill
    pub stopped_1s: bool,
}

/// `lots.tsv` of `book flight --lots` (`sd` = the lot's side, `how` 4 = the stop). LYNUSDT out.
pub fn own(path: &Path) -> Result<Vec<Own>> {
    let t = tsv::read(path)?;
    t.require(&[
        "cell", "phase", "coin", "sd", "t_in_ms", "t_out_ms", "how", "p_in", "stop_px", "net_real",
    ])?;
    Ok(t.rows()
        .filter(|r| r.i("cell") == 1504 && r.str("coin") != "LYNUSDT")
        .map(|r| {
            let (p, stop) = (r.f("p_in").unwrap_or(0.0), r.f("stop_px").unwrap_or(0.0));
            let risk = ((p - stop) / p).abs();
            Own {
                sym: r.str("coin").to_string(),
                grid: r.i("phase"),
                s: r.i("sd"),
                t_in: r.i("t_in_ms"),
                r: if risk > 0.0 {
                    r.f("net_real").unwrap_or(0.0) / risk
                } else {
                    f64::NAN
                },
                stopped_1s: r.i("how") == 4 && r.i("t_out_ms") - r.i("t_in_ms") <= 1_000,
            }
        })
        .collect())
}

/// The event of `events` (main book, half) whose order life holds a time of the coin.
pub fn inside<'a>(events: &'a [Ev], sym: &str, t: i64) -> Option<&'a Ev> {
    events.iter().find(|e| {
        e.book == "m10"
            && e.depth == "half"
            && e.sym == sym
            && t >= e.t_ev
            && t <= e.t_last + super::sim::KILL_MS
    })
}
