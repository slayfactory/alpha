//! `--stage early` (TK-1125 H-617, `kb/task/TK-1125/early-sign.md`): which sign is in time for the first part of a lot. The same
//! histogram on faster bars and on event bars, the price's give-back, the limit at +2.5 % beside them as the bar to pass. Counted
//! per lot, no $: does the sign fire while the lot is open, when, and where the market order then meets the tape.
//!
//! Owner: «лучше макди покрути или еще какие такие идеи индикаторные»

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::locked;
use alpha::wickentry::macd::{bar_end, bar_of, each_bar, MacdState};
use alpha::wickentry::walk::{MK, TK};
use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::CoinTape;
use anyhow::{anyhow, ensure, Context, Result};

use super::early_money;
use super::lots::{self, Lot, DAY_MS};
use super::money::{self, n};
use super::split::{self, Path1, Place, Plan};
use super::Args;

/// The engine's periods, bars of 250 ms (3 s, 26 s, 10.5 s).
const BASE: (u32, u32, u32) = (12, 104, 42);
/// The engine's warm-up, in longest periods.
const WARM_MULT: i64 = 40;
/// Warm-up of an event series, bars: (1 - 2/105)^520 = e^-10.
const EVENT_WARM: usize = 520;
/// How far back an event series reads for its warm-up, ms: the tape's usual start, then further.
const BACK: [i64; 2] = [8 * 1_040_000, DAY_MS];
const LIMIT: f64 = 0.025;
/// The control, no sign at all: the market order leaves at the fill.
const AT_ONCE: &str = "at once (control)";

#[derive(Clone, Copy, Debug)]
pub(super) enum Scale {
    /// bars of this many ms
    Ms(i64),
    /// bars of this many prints
    Prints(usize),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Series {
    pub(super) name: &'static str,
    pub(super) scale: Scale,
    pub(super) periods: (u32, u32, u32),
}

const fn series_of(name: &'static str, scale: Scale, periods: (u32, u32, u32)) -> Series {
    Series {
        name,
        scale,
        periods,
    }
}

pub(super) const SERIES: [Series; 10] = [
    series_of("250ms", Scale::Ms(250), BASE),
    series_of("100ms sec", Scale::Ms(100), (30, 260, 105)),
    series_of("100ms bars", Scale::Ms(100), BASE),
    series_of("50ms sec", Scale::Ms(50), (60, 520, 210)),
    series_of("50ms bars", Scale::Ms(50), BASE),
    series_of("25ms sec", Scale::Ms(25), (120, 1040, 420)),
    series_of("25ms bars", Scale::Ms(25), BASE),
    series_of("5 prints", Scale::Prints(5), BASE),
    series_of("20 prints", Scale::Prints(20), BASE),
    series_of("80 prints", Scale::Prints(80), BASE),
];

/// (the share of the best move given back, the best move from which it stands)
const GIVE_BACK: [(&str, f64, f64); 4] = [
    ("a third after +1 %", 1.0 / 3.0, 0.01),
    ("a third after +1.5 %", 1.0 / 3.0, 0.015),
    ("a half after +1 %", 0.5, 0.01),
    ("a half after +1.5 %", 0.5, 0.015),
];

/// The names of the signs of one lot, in the order they are read.
pub(super) fn names() -> Vec<String> {
    let mut out = Vec::new();
    for s in SERIES {
        out.push(format!("turn {}", s.name));
        out.push(format!("zero {}", s.name));
    }
    out.extend(GIVE_BACK.iter().map(|g| format!("give back {}", g.0)));
    out.push(AT_ONCE.into());
    out.push("limit +2.5 %".into());
    out
}

/// The histogram's two signs, bar by bar.
pub(super) struct Turns {
    state: MacdState,
    sd: f64,
    prev: f64,
    grown: bool,
    /// the first bar weaker against us after one that grew our way
    pub(super) turn: Option<i64>,
    /// the first cross to our side
    pub(super) zero: Option<i64>,
}

impl Turns {
    pub(super) fn new(periods: (u32, u32, u32), sd: f64) -> Self {
        Turns {
            state: MacdState::new(periods.0, periods.1, periods.2),
            sd,
            prev: 0.0,
            grown: false,
            turn: None,
            zero: None,
        }
    }

    /// A closed bar; `live` = the fill's bar or a later one; `at` = when the bar is known.
    pub(super) fn push(&mut self, close: f64, live: bool, at: i64) {
        let h = self.state.push(close);
        if live {
            let (now, before) = (self.sd * h, self.sd * self.prev);
            if self.zero.is_none() && now > 0.0 && before <= 0.0 {
                self.zero = Some(at);
            }
            if self.turn.is_none() {
                if self.grown && now < before {
                    self.turn = Some(at);
                } else if now > before {
                    self.grown = true;
                }
            }
        }
        self.prev = h;
    }

    fn done(&self) -> bool {
        self.turn.is_some() && self.zero.is_some()
    }
}

/// The signs of one series of time bars, none past `end`.
fn time_bars(x: &Path1, l: &Lot, w: i64, periods: (u32, u32, u32), end: i64) -> Result<Turns> {
    let off = split::offset(l.grid)?.rem_euclid(w);
    let first_bar = bar_of(l.t_in, off, w);
    let warm = WARM_MULT * i64::from(periods.1.max(periods.2));
    let k0 = x.t.partition_point(|&t| t < (first_bar - warm) * w + off);
    let mut turns = Turns::new(periods, l.sign());
    each_bar(
        &x.t,
        &x.p,
        off,
        w,
        k0,
        x.t.len().saturating_sub(1),
        |gb, close, _, _| {
            let at = bar_end(gb, off, w);
            if at > end {
                return true;
            }
            turns.push(close, gb >= first_bar, at);
            turns.done()
        },
    );
    Ok(turns)
}

/// The prints before the fill an event series of `per` prints wants: its warm-up and the grid's place inside the fill's bar.
pub(super) fn event_reach(grid: u32, per: usize) -> usize {
    let phase = usize::try_from(grid / 250).unwrap_or(0) * per / 4;
    EVENT_WARM * per + phase
}

/// The signs of one series of bars of `per` prints; `first` = the fill's print.
pub(super) fn event_bars(
    t: &[i64],
    p: &[f64],
    first: usize,
    grid: u32,
    sd: f64,
    per: usize,
    end: i64,
) -> Turns {
    let mut turns = Turns::new(BASE, sd);
    let mut from = first.saturating_sub(event_reach(grid, per));
    while let (Some(&at), Some(&close)) = (t.get(from + per - 1), p.get(from + per - 1)) {
        if at > end || turns.done() {
            break;
        }
        turns.push(close, from + per > first, at);
        from += per;
    }
    turns
}

/// The first print from the fill's at which the price has given `share` of its best move our way back, once that move reached `arm`.
pub(super) fn give_back(
    t: &[i64],
    p: &[f64],
    first: usize,
    (sd, p_in): (f64, f64),
    (share, arm): (f64, f64),
    end: i64,
) -> Option<i64> {
    let mut best = 0.0f64;
    for (&at, &price) in t.iter().zip(p).skip(first) {
        if at > end {
            break;
        }
        let way = sd * (price / p_in - 1.0);
        best = best.max(way);
        if best >= arm - 1e-12 && best - way >= share * best - 1e-12 {
            return Some(at);
        }
    }
    None
}

/// A sign's market order: the print it takes (ms, price) and our side's last print of that ms (the cap of the usual ruler).
pub(super) type Sold = (i64, f64, f64);

/// What became of one lot.
pub(super) struct Read {
    /// the stored stop took it, not the colour
    dying: bool,
    /// per sign (the limit left out): its order, where the sign came while the lot was open
    pub(super) sold: Vec<Option<Sold>>,
    /// the pieces of the exit split's limit rows: (long half at 1.5 R with short two thirds at 2.5 %, half at 2.5 % on both)
    pub(super) limits: [Vec<(i64, f64, f64)>; 2],
    /// per sign: (ms after the fill, the price the order meets, % from the entry our way), where the sign came while the lot was open
    seen: Vec<Option<(f64, f64)>>,
    /// an event series had fewer prints behind it than its warm-up
    short: bool,
}

fn read_lot(source: &mut CoinTape, l: &Lot) -> Result<Option<Read>> {
    let off = split::offset(l.grid)?;
    let x = split::read_path(source, l, off);
    ensure!(!x.t.is_empty(), "{} {}: no print", l.coin, l.t_in);
    let stop = split::stored_stop(&x, l);
    // the colour's exit takes a tie, as in the split
    let (dying, open) = match (stop, x.w) {
        (Some(k), Some(w)) if k < w => (true, k),
        (_, Some(w)) => (false, w - 1),
        (Some(k), None) => (true, k),
        (None, None) => return Ok(None),
    };
    let (sd, d) = (l.sign(), l.flight);
    let mut at: Vec<Option<i64>> = Vec::with_capacity(SERIES.len() * 2 + GIVE_BACK.len());
    let need = SERIES
        .iter()
        .filter_map(|s| match s.scale {
            Scale::Prints(per) => Some(event_reach(l.grid, per)),
            Scale::Ms(_) => None,
        })
        .max()
        .unwrap_or(0);
    // a longer tape for the event series where the usual one has too few prints before the fill
    let mut far: Option<(Vec<i64>, Vec<f64>, usize)> = None;
    let mut first = split::fill_print(&x, l);
    if first < need {
        for back in BACK {
            let from = l.t_in - back;
            let (s, usd, bm) = source.slice_usd_bm(from, open + 1_000, from);
            let p: Vec<f64> = s.pe8.iter().map(|&v| f64_from_i64(v) / 1e8).collect();
            let long = Path1 {
                t: s.t.to_vec(),
                p,
                bm,
                usd,
                z1: None,
                w: None,
                z2: None,
            };
            let i = split::fill_print(&long, l);
            far = Some((long.t, long.p, i));
            if i >= need {
                break;
            }
        }
    }
    let (et, ep, efirst): (&[i64], &[f64], usize) = match &far {
        Some((t, p, i)) => (t, p, *i),
        None => (&x.t, &x.p, first),
    };
    let short = efirst < need;
    first = split::fill_print(&x, l);
    for s in SERIES {
        let turns = match s.scale {
            Scale::Ms(w) => time_bars(&x, l, w, s.periods, open)?,
            Scale::Prints(per) => event_bars(et, ep, efirst, l.grid, sd, per, open),
        };
        at.push(turns.turn);
        at.push(turns.zero);
    }
    for (_, share, arm) in GIVE_BACK {
        at.push(give_back(
            &x.t,
            &x.p,
            first,
            (sd, l.p_in),
            (share, arm),
            open,
        ));
    }
    at.push(Some(l.t_in));
    let way = |px: f64| sd * (px / l.p_in - 1.0) * 100.0;
    let mut seen: Vec<Option<(f64, f64)>> = at
        .iter()
        .map(|e| {
            e.map(|e| {
                // the order leaves at the sign and stands from fill + 2 flights at the earliest
                let (_, px) = split::taker(&x, sd, e.max(l.t_in + d), d, 0.0);
                (f64_from_i64(e - l.t_in), way(px))
            })
        })
        .collect();
    // the limit, as the take rests: a taker's print a whole step past it, up to the rest's market order
    let lim = split::limit_at(l, LIMIT);
    let rest = split::taker(&x, sd, if dying { open } else { open + 1 }, d, 0.0).0;
    let filled = (x.t.partition_point(|&t| t < l.t_in + 2 * d)..x.t.len())
        .take_while(|&k| x.t.get(k).is_some_and(|&t| t < rest))
        .find(|&k| {
            x.bm.get(k).copied() == Some(l.sd < 0)
                && x.p
                    .get(k)
                    .is_some_and(|&p| sd * (p - lim) >= l.step * (1.0 - 1e-6))
        })
        .and_then(|k| x.t.get(k).copied());
    seen.push(filled.map(|t| (f64_from_i64(t - l.t_in), way(lim))));
    let sold = at
        .iter()
        .map(|e| {
            e.map(|e| {
                let (t, px) = split::taker(&x, sd, e.max(l.t_in + d), d, 0.0);
                let from = x.t.partition_point(|&q| q < t);
                let cap = (from..x.t.len())
                    .take_while(|&k| x.t.get(k) == Some(&t))
                    .filter(|&k| x.bm.get(k).copied() == Some(sd > 0.0))
                    .last()
                    .and_then(|k| x.p.get(k).copied())
                    .unwrap_or(px);
                (t, px, cap)
            })
        })
        .collect();
    let limits = [
        (if l.sd > 0 {
            (0.5, Place::R(3))
        } else {
            (2.0 / 3.0, Place::Pct(250))
        }),
        (0.5, Place::Pct(250)),
    ]
    .map(|part| {
        let plan = Plan {
            name: String::new(),
            parts: vec![part],
            rest: Place::W,
            moves: false,
        };
        let done = split::play(l, &x, &plan, l.size, 0.0);
        // the rest at the stored exit and its usual-ruler result, the limit's sales as they filled
        let mut pieces = done.pieces;
        for p in pieces.iter_mut().skip(done.of_parts) {
            *p = (l.t_out, p.1, p.1 * l.net);
        }
        pieces
    });
    Ok(Some(Read {
        dying,
        seen,
        short,
        sold,
        limits,
    }))
}

/// The quartiles of `v`.
fn quartiles(mut v: Vec<f64>) -> [f64; 3] {
    v.sort_by(f64::total_cmp);
    [1, 2, 3].map(|q| {
        v.get(v.len().saturating_sub(1) * q / 4)
            .copied()
            .unwrap_or(f64::NAN)
    })
}

fn table(lots: &[Lot], read: &[Option<Read>]) -> String {
    let mut out = String::from(
        "sign\tfate\tside\tlots\tseen_pct\tms_q25\tms_med\tms_q75\tpx_q25\tpx_med\tpx_q75\tabove_fees_pct\n",
    );
    let fees = (MK + TK) * 1e-2;
    for (j, name) in names().iter().enumerate() {
        for (fate, dying) in [("dying", true), ("colour", false)] {
            for (side, sd) in [("all", 0i8), ("long", 1), ("short", -1)] {
                let of: Vec<&Read> = lots
                    .iter()
                    .zip(read)
                    .filter(|(l, _)| l.fine && (sd == 0 || l.sd == sd))
                    .filter_map(|(_, r)| r.as_ref())
                    .filter(|r| r.dying == dying)
                    .collect();
                let got: Vec<(f64, f64)> = of
                    .iter()
                    .filter_map(|r| r.seen.get(j).copied().flatten())
                    .collect();
                let share = |k: usize, of: usize| 100.0 * n(k) / n(of.max(1));
                let ms = quartiles(got.iter().map(|g| g.0).collect());
                let px = quartiles(got.iter().map(|g| g.1).collect());
                let above = got.iter().filter(|g| g.1 > fees).count();
                let _ = writeln!(
                    out,
                    "{name}\t{fate}\t{side}\t{}\t{:.1}\t{:.0}\t{:.0}\t{:.0}\t{:.2}\t{:.2}\t{:.2}\t{:.1}",
                    of.len(),
                    share(got.len(), of.len()),
                    ms[0],
                    ms[1],
                    ms[2],
                    px[0],
                    px[1],
                    px[2],
                    share(above, got.len())
                );
            }
        }
    }
    out
}

pub fn run(a: &Args) -> Result<String> {
    let chosen = a
        .signs
        .iter()
        .map(|s| {
            names()
                .iter()
                .position(|n| n == s)
                .with_context(|| format!("--sign {s}: no such sign"))
        })
        .collect::<Result<Vec<_>>>()?;
    locked(a.from, a.to, a.opened.as_deref())?;
    ensure!(!a.runs.is_empty(), "--runs, --walk, --days");
    let steps = lots::steps(&a.ticks)?;
    let mut said = format!("days\t{} .. {}\n", a.from, a.to);
    // every lot of the cell, at the stored usual-ruler result: the coarse ones are the set's line
    let (mut lots, _) = split::load(a, false, false, &steps, &mut said)?;
    lots.sort_by_key(|l| (l.grid, l.t_in));
    let last = money::day_of(a.to);
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, l) in lots.iter().enumerate() {
        by.entry(l.coin.as_str()).or_default().push(i);
    }
    let mut groups: Vec<Vec<(&str, Vec<usize>)>> =
        (0..a.threads.max(1)).map(|_| Vec::new()).collect();
    let count = groups.len();
    for (k, (coin, mut v)) in by.into_iter().enumerate() {
        v.sort_by_key(|&i| lots.get(i).map_or(0, |l| l.t_in));
        if let Some(g) = groups.get_mut(k % count) {
            g.push((coin, v));
        }
    }
    let (lots_ref, tape): (&[Lot], &Path) = (&lots, &a.tape);
    let parts: Vec<Vec<(usize, Option<Read>)>> = std::thread::scope(|scope| {
        let running: Vec<_> = groups
            .into_iter()
            .map(|group| {
                scope.spawn(move || -> Result<Vec<(usize, Option<Read>)>> {
                    let mut out = Vec::new();
                    for (coin, list) in group {
                        let mut source = CoinTape::with_last_day(tape, coin, last);
                        for i in list {
                            let l = lots_ref.get(i).context("no lot")?;
                            out.push((i, read_lot(&mut source, l)?));
                        }
                    }
                    Ok(out)
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow!("a tape reader failed"))?)
            .collect::<Result<Vec<_>>>()
    })?;
    let mut read: Vec<Option<Read>> = (0..lots.len()).map(|_| None).collect();
    for (i, r) in parts.into_iter().flatten() {
        if let Some(x) = read.get_mut(i) {
            *x = r;
        }
    }
    if !chosen.is_empty() {
        said.push_str(&early_money::run(a, &lots, &read, &chosen)?);
    }
    let of = |f: &dyn Fn(&Read) -> bool| {
        lots.iter()
            .zip(&read)
            .filter(|(l, _)| l.fine)
            .filter_map(|(_, r)| r.as_ref())
            .filter(|r| f(r))
            .count()
    };
    let _ = writeln!(
        said,
        "fine lots (lot x grid)\t{}\tdying {}\tcolour {}\tneither {}\tshort_event_warm_up {}",
        lots.iter().filter(|l| l.fine).count(),
        of(&|r| r.dying),
        of(&|r| !r.dying),
        lots.iter()
            .zip(&read)
            .filter(|(l, r)| l.fine && r.is_none())
            .count(),
        of(&|r| r.short)
    );
    for (name, body) in [
        ("early-count.tsv", &table(&lots, &read)),
        ("early-gate.txt", &said),
    ] {
        std::fs::write(a.out.join(name), body).with_context(|| format!("write {name}"))?;
    }
    Ok(said)
}
