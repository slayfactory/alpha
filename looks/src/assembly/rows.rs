//! The rows of the page: what each takes of a cell's lots, the deposit, the numbers, the factor at live's fall.

use std::fmt::Write as _;

use anyhow::{ensure, Context, Result};

use super::read::{Cell, Range};
use super::Args;
use crate::fastturn::money::{stats, Stats};
use crate::longline::deal::{Extra, Memory, Rule};
use crate::longline::still;
use crate::riskset::lots::{Lot, DAY_MS};
use crate::riskset::money::{granted, scale, taking, Trade, GRIDS};

const SIREN: &str = "SIRENUSDT";
/// The most a lot may be, $.
const CAP: f64 = 500.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Take {
    None,
    /// the whole lot at the saw's edge on 4+ turns
    Edge,
    /// half way to it, every lot
    Half,
}

#[derive(Clone, Copy)]
struct Row {
    name: &'static str,
    near: bool,
    /// an order standing at the extreme also fills on a touch
    touch: bool,
    take: Take,
    /// the take stands from fill + 1 flight, not + 2
    early: bool,
    stop: bool,
    size: bool,
    still: bool,
    ke: bool,
}

const LIVE: Row = Row {
    name: "0 live",
    near: false,
    touch: false,
    take: Take::None,
    early: false,
    stop: false,
    size: false,
    still: false,
    ke: false,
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
            "beside: 6 with half way",
            Row {
                take: Take::Half,
                ..all
            },
        ),
        less(
            "beside: 2, take from fill + 1 flight",
            Row {
                early: true,
                ..edge
            },
        ),
        less(
            "beside: 6, take from fill + 1 flight",
            Row { early: true, ..all },
        ),
        less(
            "beside: 0, touches filled",
            Row {
                touch: true,
                ..LIVE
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

/// One lot as a row takes it.
struct Prep {
    lot: Lot,
    size: f64,
    /// the take's price and the prints that may fill it
    take: Option<(f64, Vec<(i64, f64)>)>,
}

fn prepare(cell: &Cell, row: &Row, with_floor: bool) -> Vec<Prep> {
    let rule = Rule {
        kept: row.ke.then_some(Memory::EveningCarried),
        extra: if row.still {
            Extra::Still(still::FOUR, still::LINE)
        } else {
            Extra::None
        },
        ..Rule::LIVE
    };
    let mut out = Vec::new();
    for ((l, i), r) in cell
        .study
        .cases
        .lots
        .iter()
        .zip(&cell.study.info)
        .zip(&cell.reads)
    {
        // lots of 1 February are out: their windows would reach a closed day
        if !with_floor && l.t_in.div_euclid(DAY_MS) <= still::floor() {
            continue;
        }
        if rule.class(l, i).is_none() {
            continue;
        }
        let size = l.size * if row.size { scale(l) } else { 1.0 };
        if size <= 0.0 {
            continue;
        }
        let level = match row.take {
            Take::Edge if r.sawed => r.takes.first().and_then(Option::as_ref),
            Take::Half => r.takes.get(1).and_then(Option::as_ref),
            _ => None,
        };
        let take = level.and_then(|t| {
            let quals = t.quals.get(usize::from(row.early))?;
            Some((t.price, quals.clone()))
        });
        let mut lot = l.clone();
        lot.path.clear();
        lot.quals.clear();
        if row.stop {
            if let Some((t, net)) = r.stop {
                lot.t_out = t;
                lot.net = net;
            }
        }
        out.push(Prep { lot, size, take });
    }
    out
}

/// The deposit dealt over the row's lots, every size times `k`.
fn dealt<'a>(prep: &'a [Prep], k: f64) -> Vec<Trade<'a>> {
    let all = prep
        .iter()
        .map(|p| {
            let size = (p.size * k).min(CAP);
            match &p.take {
                Some((price, quals)) => taking(&p.lot, size, *price, 1.0, quals.iter().copied()),
                None => taking(&p.lot, size, p.lot.p_in, 0.0, std::iter::empty()),
            }
        })
        .collect();
    granted(all)
}

/// The longest run of losing lots by the exits, the worst of the grids.
fn losing_run(v: &[Trade<'_>]) -> u32 {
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

fn gate(r: &Range) -> Result<()> {
    let cell = cell_of(r, 4, &LIVE)?;
    let prep = prepare(cell, &LIVE, true);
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

fn months(cell: &Cell, v: &[Trade<'_>]) -> String {
    stats(&cell.study.cases, v)
        .months
        .iter()
        .map(|(m, usd)| format!("{}:{usd:.0}", m % 100))
        .collect::<Vec<_>>()
        .join(" ")
}

const HEAD: &str = "range\tflight\trow\tside\tusd\tfall\twon\ttrades\tworst\tlosing_run\tmonths_plus\tmonths\tk\tusd_at_k\tfall_at_k\tsiren_usd\tsiren_fall\tby_month\n";

pub fn write(a: &Args, ranges: &[Range]) -> Result<()> {
    for r in ranges {
        gate(r)?;
    }
    let mut out = String::from(HEAD);
    let mut counts = String::from(
        "range\tflight\tnear\ttouch\tlots\trefused_sends\torders_refused\tsawed\tstopped\tfilled_whole\tunwalked\tno_behind\n",
    );
    for r in ranges {
        for c in &r.cells {
            let n =
                |f: &dyn Fn(&super::read::Read) -> bool| c.reads.iter().filter(|&x| f(x)).count();
            let _ = writeln!(
                counts,
                "{}\t{}\t{}\t{}\t{}\t{:.2}\t{:.2}\t{}\t{}\t{}\t{}\t{}",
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
                    .count()
            );
        }
    }
    for flight in [4, 8, 16] {
        for (at, row) in list().iter().enumerate() {
            // 16 ms: the first two rows alone, and no engine cell with touches there
            if flight == 16 && (at > 1 || row.touch) {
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
                    let _ = writeln!(
                        out,
                        "\t{k:.4}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{}",
                        big.usd,
                        big.fall,
                        own.usd,
                        own.fall,
                        months(cell, &mine)
                    );
                }
            }
        }
    }
    std::fs::write(a.out.join("rows.tsv"), out)?;
    std::fs::write(a.out.join("counts.tsv"), counts)?;
    Ok(())
}
