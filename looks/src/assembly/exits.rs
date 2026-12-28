//! H-620 (`kb/task/TK-1125/exits-v4.md`): the exits on version 4 (the assembly's A3), one 500 $ deposit a grid, and the pick
//! rule of the page. `falls.rs` and `levers.rs` are written from here.

use std::fmt::Write as _;

use anyhow::{ensure, Context, Result};

use super::extras::{Level, HALF_STICK, LEVELS};
use super::read::{Cell, Range};
use super::rows::{self, dealt, losing_run, prepare, Prep, CAP, LIVE};
use super::{falls, gone, levers, Args};
use crate::fastturn::money::stats;
use crate::riskset::money::{granted, parted, taking, Trade, Waiting, GRIDS};

pub(super) const DEPOSIT: f64 = 500.0;
pub(super) const SIREN: &str = "SIRENUSDT";

/// What a row is read by.
#[derive(Clone, Copy, Default)]
pub(super) struct M {
    pub usd: f64,
    /// the largest fall, % of the deposit
    pub fall: f64,
    /// the mean winning lot over the mean losing one, $
    pub rr: f64,
    pub won: f64,
    pub worst: f64,
    pub run: u32,
    pub trades: f64,
}

fn reward(v: &[Trade<'_>]) -> f64 {
    let mut sum = 0.0;
    for grid in GRIDS {
        let (mut won, mut wins, mut lost, mut losses) = (0.0, 0_u32, 0.0, 0_u32);
        for t in v.iter().filter(|t| t.l.grid == grid) {
            if t.pnl > 0.0 {
                won += t.pnl;
                wins += 1;
            } else {
                lost -= t.pnl;
                losses += 1;
            }
        }
        if wins > 0 && losses > 0 && lost > 0.0 {
            sum += (won / f64::from(wins)) / (lost / f64::from(losses));
        }
    }
    sum / 4.0
}

pub(super) fn measure(cell: &Cell, v: &[Trade<'_>]) -> M {
    let s = stats(&cell.study.cases, v);
    M {
        usd: s.usd,
        fall: 100.0 * s.fall / DEPOSIT,
        rr: reward(v),
        won: s.won,
        worst: s.worst,
        run: losing_run(v),
        trades: s.trades,
    }
}

pub(super) fn side<'a>(v: &[Trade<'a>], sd: i8) -> Vec<Trade<'a>> {
    v.iter()
        .filter(|t| sd == 0 || t.l.sd == sd)
        .cloned()
        .collect()
}

pub(super) const SIDES: [(i8, &str); 3] = [(0, "all"), (1, "long"), (-1, "short")];

pub(super) fn cells(m: &M) -> String {
    format!(
        "{:.2}\t{:.3}\t{:.2}\t{:.1}\t{:.2}\t{}\t{:.2}",
        m.fall, m.rr, m.usd, m.won, m.worst, m.run, m.trades
    )
}

pub(super) const MEASURES: &str = "fall_pct\trr\tusd\twon\tworst\tlosing_run\ttrades";

/// The page's rule on one range: the smallest fall among rows whose $ is not under the base's; if no such row falls less than
/// the base, the most $ per $ of fall. `rows` = (the row's number, its measures).
pub(super) fn pick(base: &M, rows: &[M]) -> usize {
    let by = |i: &usize| rows.get(*i).copied().unwrap_or_default();
    let kept = (0..rows.len())
        .filter(|i| by(i).usd >= base.usd - 0.005 && by(i).fall < base.fall - 0.005)
        .min_by(|a, b| {
            by(a)
                .fall
                .total_cmp(&by(b).fall)
                .then(by(b).rr.total_cmp(&by(a).rr))
        });
    kept.or_else(|| {
        let each = |i: &usize| by(i).usd / by(i).fall.max(0.01);
        (0..rows.len()).max_by(|a, b| each(a).total_cmp(&each(b)))
    })
    .unwrap_or(0)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Rest {
    Colour,
    Half,
    Post,
}

#[derive(Clone, Copy)]
pub(super) struct Exit {
    /// the first part: its level and share
    first: Option<(usize, f64)>,
    rest: Rest,
    /// the line's lots take the same parts
    line: bool,
}

impl Exit {
    pub(super) fn name(&self) -> String {
        let first = self.first.map_or_else(
            || "none".to_string(),
            |(at, share)| {
                let part = if share < 0.4 {
                    "third"
                } else if share < 0.6 {
                    "half"
                } else {
                    "two thirds"
                };
                format!("{part} at {}", LEVELS.get(at).copied().unwrap_or("?"))
            },
        );
        let rest = match self.rest {
            Rest::Colour => "colour",
            Rest::Half => "limit at stick/2",
            Rest::Post => "post-only at best",
        };
        let line = if self.line { ", line too" } else { "" };
        format!("{first} | {rest}{line}")
    }
}

/// Version 4's own exit: half at 2.5 %, the rest on the colour, the line's lots with no part.
pub(super) const OWN: Exit = Exit {
    first: Some((2, 0.5)),
    rest: Rest::Colour,
    line: false,
};

fn exits() -> Vec<Exit> {
    let mut first = vec![None];
    for share in [1.0 / 3.0, 0.5, 2.0 / 3.0] {
        first.extend((0..LEVELS.len()).map(|at| Some((at, share))));
    }
    let mut out = Vec::new();
    for rest in [Rest::Colour, Rest::Half, Rest::Post] {
        for &first in &first {
            for line in [false, true] {
                if line && first.is_none() && rest == Rest::Colour {
                    continue;
                }
                out.push(Exit { first, rest, line });
            }
        }
    }
    out
}

/// An order of a lot: its price, its share and the prints that fill it, (ms, coins).
type Filled = (f64, f64, Vec<(i64, f64)>);

/// The parts of one lot: the nearer order takes a print's coins first.
fn taken<'a>(cell: &'a Cell, p: &'a Prep, e: &Exit) -> Trade<'a> {
    let size = p.size.min(CAP);
    let l = &p.lot;
    let none = || taking(l, size, l.p_in, 0.0, std::iter::empty());
    let Some(x) = cell.extras.get(p.at) else {
        return none();
    };
    if p.line && !e.line {
        return none();
    }
    let mut orders: Vec<(&Level, f64)> = Vec::new();
    let mut left = 1.0;
    if let Some((at, share)) = e.first {
        if let Some(level) = x.levels.get(at) {
            orders.push((level, share));
            left -= share;
        }
    }
    match e.rest {
        Rest::Colour => {}
        Rest::Half => orders.extend(x.levels.get(HALF_STICK).map(|level| (level, left))),
        Rest::Post => orders.extend(x.post.as_ref().map(|level| (level, left))),
    }
    orders.sort_by(|a, b| (l.sign() * a.0 .0).total_cmp(&(l.sign() * b.0 .0)));
    let mut used: Vec<(i64, f64)> = Vec::new();
    let mut got: Vec<Filled> = Vec::with_capacity(orders.len());
    for (level, share) in orders {
        let mut want = size * share / l.p_in;
        let mut mine = Vec::new();
        let mut i = 0;
        while want > 0.0 && i < level.1.len() {
            // the prints of one ms together
            let t = level.1.get(i).map_or(0, |q| q.0);
            let mut coins = 0.0;
            while level.1.get(i).is_some_and(|q| q.0 == t) {
                coins += level.1.get(i).map_or(0.0, |q| q.1);
                i += 1;
            }
            let gone: f64 = used.iter().filter(|u| u.0 == t).map(|u| u.1).sum();
            let take = (coins - gone).min(want);
            if take > 0.0 {
                mine.push((t, take));
                want -= take;
            }
        }
        used.extend_from_slice(&mine);
        got.push((level.0, share, mine));
    }
    let takes: Vec<Waiting> = got.iter().map(|g| (g.0, g.1, g.2.as_slice())).collect();
    parted(l, size, &takes, l.t_out, l.net)
}

/// The deposit dealt over the lots, each with its side's exit.
pub(super) fn played<'a>(
    cell: &'a Cell,
    prep: &'a [Prep],
    long: &Exit,
    short: &Exit,
) -> Vec<Trade<'a>> {
    granted(
        prep.iter()
            .map(|p| taken(cell, p, if p.lot.sd > 0 { long } else { short }))
            .collect(),
    )
}

/// The rows of a range at one flight: every exit's measures by side.
struct Read {
    all: Vec<[M; 3]>,
    own: [M; 3],
}

fn three(cell: &Cell, v: &[Trade<'_>]) -> [M; 3] {
    SIDES.map(|(sd, _)| measure(cell, &side(v, sd)))
}

fn siren(cell: &Cell, v: &[Trade<'_>]) -> (f64, f64) {
    let own: Vec<Trade<'_>> = v.iter().filter(|t| t.l.coin == SIREN).cloned().collect();
    let m = measure(cell, &own);
    (m.usd, m.fall)
}

pub(super) fn row_lines(out: &mut String, head: &str, cell: &Cell, v: &[Trade<'_>]) {
    let (usd, fall) = siren(cell, v);
    for ((_, name), m) in SIDES.iter().zip(three(cell, v)) {
        let _ = writeln!(out, "{head}\t{name}\t{}\t{usd:.2}\t{fall:.2}", cells(&m));
    }
}

pub(super) fn base_row() -> Result<rows::Row> {
    rows::risk_list()
        .into_iter()
        .find(|r| r.name == "A3 + near limit")
        .context("no A3")
}

fn cell_of(r: &Range, flight: i64, near: bool) -> Result<&Cell> {
    r.cell(flight, near, false)
        .with_context(|| format!("{}: no cell at {flight} ms", r.name))
}

fn exit_rows(a: &Args, ranges: &[Range]) -> Result<Vec<(Exit, Exit)>> {
    let out = a.out.as_path();
    let list = exits();
    let own_at = list
        .iter()
        .position(|e| e.name() == OWN.name())
        .context("version 4's own exit is not listed")?;
    let version = base_row()?;
    let head = format!("range\tflight\trow\tside\t{MEASURES}\tsiren_usd\tsiren_fall_pct\n");
    let mut tsv = head;
    let mut by_month = String::from("range\tflight\trow\tmonth\tusd\n");
    let mut reads = Vec::new();
    for &flight in &a.flights {
        for r in ranges {
            let cell = cell_of(r, flight, version.near)?;
            let prep = prepare(cell, &version, false);
            // the gate: the page's own A3 through the assembly's dealing
            let want = measure(cell, &dealt(&prep, 1.0));
            let mine = measure(cell, &played(cell, &prep, &OWN, &OWN));
            ensure!(
                (want.usd - mine.usd).abs() < 0.5 && (want.fall - mine.fall).abs() < 0.1,
                "{} {flight} ms: A3 is {:.2} $ / {:.2} %, the reader's own {:.2} / {:.2}",
                r.name,
                want.usd,
                want.fall,
                mine.usd,
                mine.fall
            );
            println!(
                "{} {flight} ms: A3 {:.1} $ / fall {:.1} % / rr {:.3}, the reader's exit gives {:.1} / {:.1}",
                r.name, want.usd, want.fall, want.rr, mine.usd, mine.fall
            );
            let mut all = Vec::with_capacity(list.len());
            for e in &list {
                let v = played(cell, &prep, e, e);
                row_lines(
                    &mut tsv,
                    &format!("{}\t{flight}\t{}", r.name, e.name()),
                    cell,
                    &v,
                );
                all.push(three(cell, &v));
                for (month, usd) in stats(&cell.study.cases, &v).months {
                    let _ = writeln!(
                        by_month,
                        "{}\t{flight}\t{}\t{month}\t{usd:.2}",
                        r.name,
                        e.name()
                    );
                }
            }
            let own = *all.get(own_at).context("no own row")?;
            reads.push((flight, r, Read { all, own }));
        }
    }
    // the picks, at 4 ms: all, and a long's and a short's exit joined
    let mut said = String::new();
    let first = a.flights.first().copied().unwrap_or(4);
    let at4: Vec<&(i64, &Range, Read)> = reads.iter().filter(|x| x.0 == first).collect();
    let mut picked = Vec::new();
    let mut fallen = String::from(falls::HEAD);
    for (_, r, x) in at4 {
        let col = |k: usize| {
            x.all
                .iter()
                .filter_map(|m| m.get(k).copied())
                .collect::<Vec<M>>()
        };
        let best = pick(&x.own[0], &col(0));
        let long = pick(&x.own[1], &col(1));
        let short = pick(&x.own[2], &col(2));
        let (best_e, long_e, short_e) = (
            list.get(best).context("row")?,
            list.get(long).context("row")?,
            list.get(short).context("row")?,
        );
        let _ = writeln!(
            said,
            "picked on {}: all `{}`; long `{}`; short `{}`",
            r.name,
            best_e.name(),
            long_e.name(),
            short_e.name()
        );
        picked.push((*long_e, *short_e));
        for &flight in &a.flights {
            for other in ranges {
                let cell = cell_of(other, flight, version.near)?;
                let prep = prepare(cell, &version, false);
                for (tag, l, s) in [
                    ("version 4", &OWN, &OWN),
                    ("best", best_e, best_e),
                    ("long and short joined", long_e, short_e),
                ] {
                    let v = played(cell, &prep, l, s);
                    row_lines(
                        &mut said,
                        &format!("  {}\t{flight}\t{tag}", other.name),
                        cell,
                        &v,
                    );
                    if tag == "best" && flight == first {
                        let row = format!("best, picked on {}", r.name);
                        falls::write(&mut fallen, &other.name, &row, &v);
                    }
                }
            }
        }
    }
    std::fs::write(out.join("exits.tsv"), tsv)?;
    std::fs::write(out.join("exit-months.tsv"), by_month)?;
    std::fs::write(out.join("falls-exit.tsv"), fallen)?;
    std::fs::write(out.join("exit-picks.txt"), said)?;
    Ok(picked)
}

pub(super) fn write(a: &Args, ranges: &[Range]) -> Result<()> {
    let first = a.flights.first().copied().context("--flights")?;
    // live's numbers are asked without the lots of 1 February, as the H-621 table says them
    for r in ranges {
        rows::gate_at(r, first, false)?;
    }
    let exits = exit_rows(a, ranges)?;
    if a.no_levers {
        return Ok(());
    }
    let version = base_row()?;
    let mut fallen = String::from(falls::HEAD);
    for r in ranges {
        for (name, row) in [("version 1", LIVE), ("version 4", version)] {
            let cell = cell_of(r, first, row.near)?;
            let prep = prepare(cell, &row, false);
            falls::write(&mut fallen, &r.name, name, &dealt(&prep, 1.0));
        }
    }
    std::fs::write(a.out.join("falls.tsv"), fallen)?;
    let levers = levers::write(a, ranges, &version)?;
    gone::write(a, ranges, &version, &exits, &levers)
}
