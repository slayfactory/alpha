//! The rows of the page: what each takes of a cell's lots, the deposit, the numbers, the factor at live's fall.

pub(super) mod add;
pub(super) mod after;
pub(super) mod brake;
pub(super) mod earlier;
pub(super) mod score;
pub(super) mod second;
pub(super) mod sticks;
pub(super) mod versions;

use std::collections::BTreeMap;
use std::fmt::Write as _;

use anyhow::{bail, ensure, Context, Result};

use super::read::{Cell, Range};
use super::Args;
use crate::bgrid::rows::band;
use crate::fastturn::load::Meta;
use crate::fastturn::money::{stats, Stats};
use crate::longline::deal::{Extra, Memory, Rule};
use crate::longline::{still, Info};
use crate::riskset::lots::{Lot, DAY_MS, HOUR_MS};
use crate::riskset::money::{granted, scale, taking, Trade, GRIDS};

const SIREN: &str = "SIRENUSDT";
/// The most a lot may be, $.
pub(super) const CAP: f64 = 500.0;
/// The risk set's order life, ms: a lot that filled later is not in it.
const LIFE: i64 = 1_000;
/// One size for both ranges, beside the row as it is.
const TIMES: [f64; 2] = [1.5, 2.0];
const DRAWS: usize = 4_000;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Take {
    None,
    /// the whole lot at the saw's edge on 4+ turns
    Edge,
    /// half way to it, every lot
    Half,
    /// half the lot at the risk set's 2.5 %
    Risk,
    /// the risk set's part split by side: a long half at 1.5 R, a short two thirds at 2.5 %
    Split,
}

#[derive(Clone, Copy)]
pub(super) struct Row {
    pub(super) name: &'static str,
    pub(super) near: bool,
    /// an order standing at the extreme also fills on a touch
    touch: bool,
    take: Take,
    /// the risk set's lots: filled within 1 s of the order, size by the book, half at 2.5 %; the line's lots stay outside it
    risk: bool,
    /// the line's lots under the risk set too (beside)
    line_risk: bool,
    pub(super) stop: bool,
    size: bool,
    still: bool,
    ke: bool,
    /// the share of a lot the risk set's take sells
    part: f64,
}

pub(super) const LIVE: Row = Row {
    name: "0 live",
    near: false,
    touch: false,
    take: Take::None,
    risk: false,
    line_risk: false,
    stop: false,
    size: false,
    still: false,
    ke: false,
    part: 0.5,
};

/// The path, then the whole set less one lever at a time, then the second readings beside.
fn list() -> Vec<Row> {
    let near = Row {
        name: "1 near limit",
        near: true,
        ..LIVE
    };
    let edge = Row {
        name: "2 + take at the edge",
        take: Take::Edge,
        ..near
    };
    let half = Row {
        name: "2b half way, all lots",
        take: Take::Half,
        ..near
    };
    let stop = Row {
        name: "3 + limit at the stop",
        stop: true,
        ..edge
    };
    let size = Row {
        name: "4 + size by the book",
        size: true,
        ..stop
    };
    let line = Row {
        name: "5 + still line",
        still: true,
        ..size
    };
    let all = Row {
        name: "6 + Ke",
        ke: true,
        ..line
    };
    let less = |name, x: Row| Row { name, ..x };
    vec![
        LIVE,
        near,
        edge,
        half,
        stop,
        size,
        line,
        all,
        less("6 less near limit", Row { near: false, ..all }),
        less(
            "6 less take",
            Row {
                take: Take::None,
                ..all
            },
        ),
        less("6 less limit at the stop", Row { stop: false, ..all }),
        less("6 less size by the book", Row { size: false, ..all }),
        less(
            "6 less still line",
            Row {
                still: false,
                ..all
            },
        ),
        less("6 less Ke", Row { ke: false, ..all }),
        less(
            "beside: 0, touches filled",
            Row {
                touch: true,
                ..LIVE
            },
        ),
        less(
            "S1 live + still line",
            Row {
                still: true,
                ..LIVE
            },
        ),
        less(
            "S2 live + still line + near limit",
            Row {
                still: true,
                ..near
            },
        ),
        less(
            "beside: 1, touches filled",
            Row {
                touch: true,
                ..near
            },
        ),
    ]
}

/// The risk set's path (A0 ... A4) and every other set of its four levers: the limit at the stop, the line, the near limit, Ke.
pub(super) fn risk_list() -> Vec<Row> {
    const NAMES: [(u8, &str); 16] = [
        (0, "A0 risk set"),
        (1, "A1 + limit at the stop"),
        (3, "A2 + still line"),
        (7, "A3 + near limit"),
        (15, "A4 + Ke"),
        (2, "A: line"),
        (4, "A: near"),
        (8, "A: Ke"),
        (5, "A: stop, near"),
        (9, "A: stop, Ke"),
        (6, "A: line, near"),
        (10, "A: line, Ke"),
        (12, "A: near, Ke"),
        (11, "A: stop, line, Ke"),
        (13, "A: stop, near, Ke"),
        (14, "A: line, near, Ke"),
    ];
    const BESIDE: [(u8, &str); 2] = [
        (3, "beside: A2, the line under the risk set"),
        (15, "beside: A4, the line under the risk set"),
    ];
    let rows = NAMES
        .iter()
        .map(|&(bits, name)| (bits, name, false))
        .chain(BESIDE.iter().map(|&(bits, name)| (bits, name, true)))
        .map(|(bits, name, line_risk)| Row {
            line_risk,
            name,
            take: Take::Risk,
            risk: true,
            size: true,
            stop: bits & 1 > 0,
            still: bits & 2 > 0,
            near: bits & 4 > 0,
            ke: bits & 8 > 0,
            ..LIVE
        })
        .collect::<Vec<_>>();
    // row AM: A2 (the gate), A3 and A4 with the part split by side
    let split = [(3, "AM on A2"), (7, "AM on A3"), (15, "AM on A4")];
    let with: Vec<Row> = split
        .iter()
        .map(|&(bits, name): &(u8, &str)| Row {
            name,
            take: Take::Split,
            risk: true,
            size: true,
            stop: bits & 1 > 0,
            still: bits & 2 > 0,
            near: bits & 4 > 0,
            ke: bits & 8 > 0,
            ..LIVE
        })
        .collect();
    rows.into_iter().chain(with).collect()
}

impl Row {
    pub(super) fn name(&self) -> &'static str {
        self.name
    }

    pub(super) fn splits(&self) -> bool {
        self.take == Take::Split
    }

    pub(super) fn sizes(&self) -> bool {
        self.size
    }

    pub(super) fn takes_half(&self) -> bool {
        self.take == Take::Risk
    }

    pub(super) fn near(&self) -> bool {
        self.near
    }
}

/// The row of either path by its name.
pub(super) fn named(name: &str) -> Result<Row> {
    list()
        .into_iter()
        .chain(risk_list())
        .find(|x| x.name == name)
        .with_context(|| format!("no row {name}"))
}

/// Every lot of the cell, in its order: `Some(the risk set's levers hold)` when the row takes it. Lots of 1 February are out.
pub(super) fn members(cell: &Cell, row: &Row) -> Vec<Option<bool>> {
    let (rule, list) = rules(row);
    let c = &cell.study.cases;
    c.lots
        .iter()
        .zip(&c.meta)
        .zip(&cell.study.info)
        .map(|((l, m), i)| {
            let out = member(row, &rule, &list, l, m, i)
                .filter(|_| l.t_in.div_euclid(DAY_MS) > still::floor());
            // the lots the still line judged on less than its window (under 235 of its 240 minutes), said aloud
            if row.still
                && l.sd > 0
                && i.minutes < 235
                && !i.broken
                && l.t_in.div_euclid(DAY_MS) > still::floor()
                && list.class(l, i).is_none()
            {
                println!(
                    "still-short\t{}\t{}\t{}\t{}\t{}",
                    l.coin,
                    l.t_in,
                    i.minutes,
                    u8::from(i.ticked),
                    u8::from(out.is_some())
                );
            }
            out
        })
        .collect()
}

/// Every lot of the cell, in its order: whether the list itself orders it (else the still line added it).
pub(super) fn listed(cell: &Cell, row: &Row) -> Vec<bool> {
    let (_, list) = rules(row);
    let c = &cell.study.cases;
    c.lots
        .iter()
        .zip(&cell.study.info)
        .map(|(l, i)| list.class(l, i).is_some())
        .collect()
}

/// A take's price, its share of the lot and the prints that may fill it.
pub(super) type Part = (f64, f64, Vec<(i64, f64)>);

/// One lot as a row takes it.
#[derive(Clone)]
pub(super) struct Prep {
    /// the lot's place among the cell's lots
    pub(super) at: usize,
    /// a lot of the line, outside the list
    pub(super) line: bool,
    /// H-633: a lot of the 3 - 5 % sticks, held apart from version 4's on a coin and side
    pub(super) stick: bool,
    pub(super) lot: Lot,
    pub(super) size: f64,
    /// the take's price, its share of the lot and the prints that may fill it
    pub(super) take: Option<Part>,
}

/// The lots a row orders: the list's, with the line's beside, and the list's own (what the row keeps without the line).
fn rules(row: &Row) -> (Rule, Rule) {
    let rule = Rule {
        kept: row.ke.then_some(Memory::EveningCarried),
        extra: if row.still {
            Extra::Still(still::FOUR, still::LINE)
        } else {
            Extra::None
        },
        ..Rule::LIVE
    };
    let list = Rule {
        kept: row.ke.then_some(Memory::EveningCarried),
        extra: Extra::None,
        ..Rule::LIVE
    };
    (rule, list)
}

/// `Some(the risk set's levers hold for it)` when the row takes the lot.
fn member(row: &Row, rule: &Rule, list: &Rule, l: &Lot, m: &Meta, i: &Info) -> Option<bool> {
    rule.class(l, i)?;
    let ruled = row.line_risk || !row.risk || list.class(l, i).is_some();
    (!(ruled && row.risk && m.wait > LIFE)).then_some(ruled)
}

pub(super) fn prepare(cell: &Cell, row: &Row, with_floor: bool) -> Vec<Prep> {
    let (rule, list) = rules(row);
    let mut out = Vec::new();
    let c = &cell.study.cases;
    for (at, (((l, m), i), r)) in c
        .lots
        .iter()
        .zip(&c.meta)
        .zip(&cell.study.info)
        .zip(&cell.reads)
        .enumerate()
    {
        // lots of 1 February are out: their windows would reach a closed day
        if !with_floor && l.t_in.div_euclid(DAY_MS) <= still::floor() {
            continue;
        }
        let Some(ruled) = member(row, &rule, &list, l, m, i) else {
            continue;
        };
        let size = l.size * if ruled && row.size { scale(l) } else { 1.0 };
        if size <= 0.0 {
            continue;
        }
        let level = match row.take {
            Take::Edge if r.sawed => r.takes.first().and_then(Option::as_ref),
            Take::Half => r.takes.get(1).and_then(Option::as_ref),
            _ => None,
        };
        let take = if row.take == Take::Split && ruled {
            let part = if l.sd > 0 { 0.5 } else { 2.0 / 3.0 };
            r.split.as_ref().map(|t| (t.price, part, t.quals.clone()))
        } else if row.take == Take::Risk && ruled {
            // the prints stop at the stored exit, whatever the limit at the stop makes of it
            Some((l.lim, row.part, l.quals.clone()))
        } else {
            level.map(|t| (t.price, 1.0, t.quals.clone()))
        };
        let mut lot = l.clone();
        lot.path.clear();
        lot.quals.clear();
        if row.stop {
            if let Some((t, net)) = r.stop {
                lot.t_out = t;
                lot.net = net;
            }
        }
        let line = list.class(l, i).is_none();
        out.push(Prep {
            at,
            line,
            stick: false,
            lot,
            size,
            take,
        });
    }
    out
}

/// The deposit dealt over the row's lots, every size times `k`.
pub(super) fn dealt<'a>(prep: &'a [Prep], k: f64) -> Vec<Trade<'a>> {
    granted(trades(prep, k))
}

/// Every lot of `prep` at `k` times its size, before the deposit is dealt.
pub(super) fn trades<'a>(prep: &'a [Prep], k: f64) -> Vec<Trade<'a>> {
    prep.iter()
        .map(|p| {
            let size = (p.size * k).min(CAP);
            match &p.take {
                Some((price, share, quals)) => {
                    taking(&p.lot, size, *price, *share, quals.iter().copied())
                }
                None => taking(&p.lot, size, p.lot.p_in, 0.0, std::iter::empty()),
            }
        })
        .collect()
}

/// The longest run of losing lots by the exits, the worst of the grids.
pub(super) fn losing_run(v: &[Trade<'_>]) -> u32 {
    let mut longest = 0;
    for grid in GRIDS {
        let mut at: Vec<(i64, f64)> = v
            .iter()
            .filter(|t| t.l.grid == grid)
            .map(|t| {
                (
                    t.pieces.iter().map(|p| p.t).max().unwrap_or(t.l.t_out),
                    t.pnl,
                )
            })
            .collect();
        at.sort_by_key(|x| x.0);
        let mut run = 0;
        for (_, pnl) in at {
            run = if pnl > 0.0 { 0 } else { run + 1 };
            longest = longest.max(run);
        }
    }
    longest
}

/// The factor of every size at which the largest fall is `fall`.
fn factor(cell: &Cell, prep: &[Prep], fall: f64) -> f64 {
    let mut by = 1.0;
    let mut best = (1.0, f64::INFINITY);
    for _ in 0..16 {
        let s = stats(&cell.study.cases, &dealt(prep, by));
        if (s.fall - fall).abs() < best.1 {
            best = (by, (s.fall - fall).abs());
        }
        if s.fall <= 0.0 || (s.fall - fall).abs() < 0.05 {
            break;
        }
        by *= fall / s.fall;
    }
    best.0
}

fn cell_of<'a>(r: &'a Range, flight: i64, row: &Row) -> Result<&'a Cell> {
    r.cell(flight, row.near, row.touch)
        .with_context(|| format!("{}: no cell at {flight} ms", r.name))
}

/// The path's numbers as the page holds them (4 ms, lots of 1 February in), February - July then October - December: $, fall.
/// A0 ... A2 are the critic's but A2 on February - July, where his 3 307 / 46 left out 37 coins without minute bars; AM on A2
/// there is 3 360 / 46 by him, the same coins apart.
const PATH: [(&str, [(f64, f64); 2]); 4] = [
    ("A0 risk set", [(2011.8, 53.0), (904.9, 25.0)]),
    ("A1 + limit at the stop", [(2053.6, 50.2), (958.9, 22.3)]),
    ("A2 + still line", [(3436.9, 48.3), (1283.7, 29.2)]),
    ("AM on A2", [(3489.5, 47.1), (1299.8, 30.0)]),
];

/// A difference from the path's numbers stops the run.
fn path_gate(r: &Range, at: usize) -> Result<()> {
    let rows = risk_list();
    for (name, asked) in PATH {
        let row = rows.iter().find(|x| x.name == name).context(name)?;
        let cell = cell_of(r, 4, row)?;
        let s = stats(&cell.study.cases, &dealt(&prepare(cell, row, true), 1.0));
        let &(usd, fall) = asked.get(at).context("two ranges")?;
        ensure!(
            (s.usd - usd).abs() < 0.06 && (s.fall - fall).abs() < 0.06,
            "{}: {name} is {:.2} $ / fall {:.2}, the path's gate asks {usd} / {fall}",
            r.name,
            s.usd,
            s.fall
        );
        println!(
            "{}: {name} is {:.1} $ / fall {:.1}, the path's gate holds",
            r.name, s.usd, s.fall
        );
    }
    Ok(())
}

pub(super) fn gate(r: &Range) -> Result<()> {
    gate_at(r, 4, true)
}

/// Live's $, lots and fall at `flight` against the range's own three numbers; `with_floor` = with the lots of 1 February.
pub(super) fn gate_at(r: &Range, flight: i64, with_floor: bool) -> Result<()> {
    let cell = cell_of(r, flight, &LIVE)?;
    let prep = prepare(cell, &LIVE, with_floor);
    let s: Stats = stats(&cell.study.cases, &dealt(&prep, 1.0));
    let [usd, lots, fall] = r.gate;
    ensure!(
        (s.usd - usd).abs() < 0.06
            && (s.trades - lots).abs() < 0.001
            && (s.fall - fall).abs() < 0.06,
        "{}: live is {:.3} $ / {:.2} lots / fall {:.3}, the gate asks {usd} / {lots} / {fall}",
        r.name,
        s.usd,
        s.trades,
        s.fall
    );
    println!(
        "{}: live {:.2} $ / {:.2} lots / fall {:.2}, the gate holds",
        r.name, s.usd, s.trades, s.fall
    );
    Ok(())
}

fn numbers(out: &mut String, cell: &Cell, v: &[Trade<'_>]) {
    let s = stats(&cell.study.cases, v);
    let plus = s.months.values().filter(|&&x| x > 0.0).count();
    let _ = write!(
        out,
        "\t{:.2}\t{:.2}\t{:.1}\t{:.2}\t{:.2}\t{}\t{plus}\t{}",
        s.usd,
        s.fall,
        s.won,
        s.trades,
        s.worst,
        losing_run(v),
        s.months.len()
    );
}

/// Lots a grid at the 500 $ a lot may be at most.
fn ceiling(v: &[Trade<'_>]) -> f64 {
    let n = v.iter().filter(|t| t.size >= CAP - 1e-9).count();
    f64::from(u32::try_from(n).unwrap_or(u32::MAX)) / 4.0
}

/// The row less live: the sum, its bands with 3-day blocks and with coins drawn again, and without the three coins that add most.
fn band_row(out: &mut String, row: &[Trade<'_>], live: &[Trade<'_>]) {
    let mut days: BTreeMap<i64, f64> = BTreeMap::new();
    let mut coins: BTreeMap<&str, f64> = BTreeMap::new();
    for (v, sign) in [(row, 1.0), (live, -1.0)] {
        for t in v {
            let day = (t.l.t_in + 4 * HOUR_MS).div_euclid(DAY_MS);
            *days.entry(day.div_euclid(3)).or_default() += sign * t.pnl / 4.0;
            *coins.entry(t.l.coin.as_str()).or_default() += sign * t.pnl / 4.0;
        }
    }
    let days: Vec<f64> = days.into_values().collect();
    let mut coins: Vec<f64> = coins.into_values().collect();
    let all: f64 = coins.iter().sum();
    let (a, b) = band(&days, DRAWS);
    let (c, d) = band(&coins, DRAWS);
    coins.sort_by(|x, y| y.total_cmp(x));
    let rest = all - coins.iter().take(3).sum::<f64>();
    let _ = writeln!(out, "\t{all:.2}\t{a:.2}\t{b:.2}\t{c:.2}\t{d:.2}\t{rest:.2}");
}

fn months(cell: &Cell, v: &[Trade<'_>]) -> String {
    stats(&cell.study.cases, v)
        .months
        .iter()
        .map(|(m, usd)| format!("{}:{usd:.0}", m % 100))
        .collect::<Vec<_>>()
        .join(" ")
}

const HEAD: &str = "range\tflight\trow\tside\tusd\tfall\twon\ttrades\tworst\tlosing_run\tmonths_plus\tmonths\tk\tusd_at_k\tfall_at_k\tsiren_usd\tsiren_fall\tby_month\tat_cap\tusd_x15\tfall_x15\tworst_x15\tcap_x15\tusd_x2\tfall_x2\tworst_x2\tcap_x2\n";

pub fn write(a: &Args, ranges: &[Range]) -> Result<()> {
    for (at, r) in ranges.iter().enumerate() {
        gate(r)?;
        path_gate(r, at)?;
    }
    let mut out = String::from(HEAD);
    let mut bands = String::from(
        "range\tflight\trow\tsize\tless_live\tdays3_low\tdays3_high\tcoins_low\tcoins_high\twithout_3_best\n",
    );
    let mut counts = String::from(
        "range\tflight\tnear\ttouch\tlots\trefused_sends\torders_refused\tsawed\tstopped\tfilled_whole\tunwalked\tno_behind\tno_crossing\n",
    );
    for r in ranges {
        for c in &r.cells {
            let n =
                |f: &dyn Fn(&super::read::Read) -> bool| c.reads.iter().filter(|&x| f(x)).count();
            let _ = writeln!(
                counts,
                "{}\t{}\t{}\t{}\t{}\t{:.2}\t{:.2}\t{}\t{}\t{}\t{}\t{}\t{}",
                r.name,
                c.flight,
                u8::from(c.near),
                u8::from(c.touch),
                c.reads.len(),
                c.refused.0,
                c.refused.1,
                n(&|x| x.sawed),
                n(&|x| x.stopped),
                n(&|x| x.filled),
                n(&|x| x.unwalked),
                c.study
                    .cases
                    .lots
                    .iter()
                    .filter(|l| l.behind.is_none())
                    .count(),
                n(&|x| x.no_crossing)
            );
        }
    }
    let lost: usize = ranges
        .iter()
        .flat_map(|r| &r.cells)
        .map(|c| c.reads.iter().filter(|x| x.no_crossing).count())
        .sum();
    if lost > 0 && !a.no_crossing_ok {
        std::fs::write(a.out.join("counts.tsv"), &counts)?;
        bail!("{lost} stopped lots have no print at or past their stop (counts.tsv, `no_crossing`); --no-crossing-ok keeps their stored exits");
    }
    let flights: &[i64] = if a.only.is_some() {
        &[4, 8]
    } else {
        &[4, 8, 16]
    };
    for &flight in flights {
        for (at, row) in list().iter().chain(&risk_list()).enumerate() {
            // 16 ms: the first two rows alone, and no engine cell with touches there
            if flight == 16 && (at > 1 || row.touch) {
                continue;
            }
            // live stands first and is kept beside the rows asked
            if at > 0 && a.only.as_ref().is_some_and(|p| !row.name.starts_with(p)) {
                continue;
            }
            let mut preps = Vec::new();
            let mut k = f64::INFINITY;
            for r in ranges {
                let base_cell = cell_of(r, flight, &LIVE)?;
                let base = stats(
                    &base_cell.study.cases,
                    &dealt(&prepare(base_cell, &LIVE, false), 1.0),
                );
                let cell = cell_of(r, flight, row)?;
                let prep = prepare(cell, row, false);
                k = k.min(factor(cell, &prep, base.fall));
                preps.push((r, cell, prep));
            }
            for (r, cell, prep) in &preps {
                let all = dealt(prep, 1.0);
                let sized = dealt(prep, k);
                let live = prepare(cell_of(r, flight, &LIVE)?, &LIVE, false);
                let live = dealt(&live, 1.0);
                for (size, mine) in [("as_is", &all), ("live_fall", &sized)] {
                    let _ = write!(bands, "{}\t{flight}\t{}\t{size}", r.name, row.name);
                    band_row(&mut bands, mine, &live);
                }
                let siren: Vec<Trade<'_>> =
                    all.iter().filter(|t| t.l.coin == SIREN).cloned().collect();
                let own = stats(&cell.study.cases, &siren);
                for (sd, side) in [(0_i8, "all"), (1, "long"), (-1, "short")] {
                    fn of<'a>(v: &[Trade<'a>], sd: i8) -> Vec<Trade<'a>> {
                        v.iter()
                            .filter(|t| sd == 0 || t.l.sd == sd)
                            .cloned()
                            .collect::<Vec<_>>()
                    }
                    let _ = write!(out, "{}\t{flight}\t{}\t{side}", r.name, row.name);
                    let mine = of(&all, sd);
                    numbers(&mut out, cell, &mine);
                    let big = stats(&cell.study.cases, &of(&sized, sd));
                    let _ = write!(
                        out,
                        "\t{k:.4}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{}\t{}",
                        big.usd,
                        big.fall,
                        own.usd,
                        own.fall,
                        months(cell, &mine),
                        ceiling(&mine)
                    );
                    for times in TIMES {
                        let v = of(&dealt(prep, times), sd);
                        let s = stats(&cell.study.cases, &v);
                        let _ = write!(
                            out,
                            "\t{:.2}\t{:.2}\t{:.2}\t{}",
                            s.usd,
                            s.fall,
                            s.worst,
                            ceiling(&v)
                        );
                    }
                    out.push('\n');
                }
            }
        }
    }
    std::fs::write(a.out.join("rows.tsv"), out)?;
    std::fs::write(a.out.join("bands.tsv"), bands)?;
    std::fs::write(a.out.join("counts.tsv"), counts)?;
    Ok(())
}

#[cfg(test)]
mod tests;
