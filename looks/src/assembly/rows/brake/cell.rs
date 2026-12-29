//! H-638 / H-636 (`kb/task/TK-1125/neighbours.md`): version 4 with a third on any stored cell (`--brake-cell flight:cell`), without
//! and with the brake: the rows, their months and every lot. No gate inside: the caller compares the base cell with the stored rows.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context, Result};
use sitecount::brake::LAUNCH;

use super::super::super::read::{self, Range};
use super::super::super::{Args, Span};
use super::sim::{Dealt, Rule, FULL};
use super::{
    blocks_of, book, losing_run, on_threads, real, replay, reward, row_line, stats, traded, trades,
    Book, Draw, DEPOSIT, DRAWS, SIDES,
};
use crate::fastturn::money::month;
use crate::riskset::money::Trade;
use alpha::wickentry::book::tsv;

const ROWS: [(&str, Rule<'static>); 2] =
    [("no brake", Rule::Flat(FULL)), ("brake", Rule::At(LAUNCH))];

/// (flight, cell) of `flight:cell`.
pub(in crate::assembly) fn parse(word: &str) -> Result<(i64, u32)> {
    let (f, c) = word.split_once(':').context("--brake-cell: flight:cell")?;
    Ok((f.parse()?, c.parse()?))
}

type Status = HashMap<(u32, String, i8, i64), String>;

/// The walk's status of every lot of the cell: what has no book price is charged from the range's pool.
fn statuses(path: &Path, cell: u32) -> Result<Status> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["cell", "phase", "coin", "sd", "t_in_ms", "status"])?;
    let mut out = Status::new();
    for line in lines {
        let line = line?;
        let [c, phase, coin, sd, t_in, status] = tsv::fields(&line, &at)?;
        if tsv::parse::<u32>(c)? != cell {
            continue;
        }
        out.insert(
            (
                tsv::parse(phase)?,
                coin.to_string(),
                tsv::parse::<i8>(sd)?.signum(),
                tsv::parse(t_in)?,
            ),
            status.to_string(),
        );
    }
    Ok(out)
}

/// Every lot of version 4: all that the deposit is dealt from, at its full size.
fn lots_of(out: &mut String, b: &Book<'_>, status: &Status) {
    for p in &b.prep {
        let l = &p.lot;
        let t = traded(p, 1.0);
        let (take, share) = p.take.as_ref().map_or((0.0, 0.0), |x| (x.0, x.1));
        let state = status
            .get(&(l.grid, l.coin.clone(), l.sd.signum(), l.t_in))
            .map_or("none", String::as_str);
        let pieces = t
            .pieces
            .iter()
            .map(|x| format!("{}:{}:{}", x.t, x.freed, x.pnl))
            .collect::<Vec<_>>()
            .join(",");
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{take}\t{share}\t{}\t{}\t{}\t{state}\t{}\t{pieces}",
            l.grid,
            l.coin,
            l.sd,
            l.send(),
            l.t_in,
            l.p_in,
            p.size,
            l.t_out,
            l.p_out,
            l.stop_px,
            t.pnl,
        );
    }
}

/// The measures of a row by calendar month, the mean of the grids.
fn month_lines(out: &mut String, b: &Book<'_>, name: &str, v: &[Trade<'_>]) {
    let mut months: Vec<u32> = v.iter().map(|t| month(t.l.send())).collect();
    months.sort_unstable();
    months.dedup();
    for m in months {
        for (sd, side) in SIDES {
            let part: Vec<Trade<'_>> = v
                .iter()
                .filter(|t| month(t.l.send()) == m && (sd == 0 || t.l.sd == sd))
                .cloned()
                .collect();
            if part.is_empty() {
                continue;
            }
            let s = stats(&b.cell.study.cases, &part);
            let _ = writeln!(
                out,
                "{}\t{name}\t{side}\t{}\t{:.2}\t{:.3}\t{:.2}\t{:.1}\t{:.3}\t{:.2}\t{}",
                b.name,
                m % 100,
                100.0 * s.fall / DEPOSIT,
                reward(&part.iter().collect::<Vec<_>>()),
                s.usd,
                s.trades,
                s.won,
                s.worst,
                losing_run(&part),
            );
        }
    }
}

pub(in crate::assembly) fn run(a: &Args, spans: &[Span], word: &str) -> Result<()> {
    let (flight, cell) = parse(word)?;
    let mut rows = String::from(
        "range\trow\tside\tfall_pct\trr\tusd\tbad_usd\tusd_per_bad\twon\tworst\tlosing_run\ttrades\n",
    );
    let mut months = String::from(
        "range\trow\tside\tmonth\tfall_pct\trr\tusd\ttrades\twon\tworst\tlosing_run\n",
    );
    let mut lots = String::from(
        "grid\tcoin\tsd\tt_send_ms\tt_in_ms\tp_in\tsize\ttake_px\ttake_share\tt_out_ms\tp_out\tstop_px\twalk\tpnl\tpieces\n",
    );
    for (i, span) in spans.iter().enumerate() {
        let carry = i.checked_sub(1).and_then(|k| spans.get(k));
        let r: Range = read::range(a, span, carry, Some(&[(flight, cell)]))?;
        let mut b = book(span, &r, flight, &[1.0, 0.5, 0.25])?;
        b.name = format!("{} {flight} ms {cell}", b.name);
        for (name, rule) in ROWS {
            let dealt: Vec<Dealt> = b.grids.iter().map(|g| real(g, &rule)).collect();
            let draws: Vec<Draw> = on_threads(a.threads, DRAWS, |d| {
                replay(&b.grids, &blocks_of(&b, d), &[rule; 4])
            })?;
            let v = trades(&b, &b.grids, &dealt);
            row_line(&mut rows, &b, name, &v, &draws);
            month_lines(&mut months, &b, name, &v);
        }
        lots_of(&mut lots, &b, &statuses(&span.work.join("walk.tsv"), cell)?);
    }
    for (file, body) in [
        ("cell-rows.tsv", &rows),
        ("cell-months.tsv", &months),
        ("cell-lots.tsv", &lots),
    ] {
        let path = a.out.join(file);
        std::fs::write(&path, body).with_context(|| path.display().to_string())?;
    }
    print!("{rows}");
    Ok(())
}
