//! The input of `book walk --stop-at` for every cell of the study: the fills of each grid and, beside them, each stopped lot's ms
//! from the print that set the stop off to the stored sale, as `fast-turn --slip-gaps` writes them for the live cell.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::tsv;
use alpha::wickentry::tape::CoinTape;
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{anyhow, ensure, Context, Result};

use super::{Span, CELLS, TOUCH};
use crate::riskset::lots;
use crate::riskset::money::GRIDS;

/// A stopped lot to find the trigger of.
struct Ask {
    head: String,
    coin: String,
    sd: i8,
    stop: f64,
    t_in: i64,
    t_out: i64,
    flight: i64,
}

/// The first print from the news of the fill or the crossing of the stop, whichever comes later.
fn trigger(t: &[i64], p: &[i64], x: &Ask) -> Option<i64> {
    let from = t.partition_point(|&at| at < x.t_in);
    let cross = (from..t.len()).find(|&i| {
        p.get(i)
            .is_some_and(|&px| f64::from(x.sd) * (f64_from_i64(px) / 1e8 - x.stop) <= x.stop * 1e-9)
    })?;
    let at = t.get(cross).copied()?.max(x.t_in + x.flight);
    t.get(t.partition_point(|&s| s < at)).copied()
}

/// Writes `work/in/p<grid>/fills.tsv` (the study's cells) and `macd-shape.tsv`; returns the counts. A stopped lot with no
/// crossing print stops it before the grid is written, unless `no_crossing_ok`.
pub fn write(s: &Span, tape: &Path, no_crossing_ok: bool, extra: &[(u32, i64)]) -> Result<String> {
    let flight: HashMap<u32, i64> = CELLS
        .iter()
        .chain(&TOUCH)
        .flat_map(|&(f, live, near)| [(live, f), (near, f)])
        // the lots whose walked exits charge an exit without a book
        .chain([(1504, 4)])
        // H-623 and H-632: the cells of `--variants` or of the second orders, each at its own flight
        .chain(extra.iter().copied())
        .collect();
    let runs: Vec<_> = GRIDS
        .iter()
        .map(|g| s.work.join(format!("sn/p{g}")))
        .collect();
    let mut stops = lots::Stops::new();
    for &cell in flight.keys() {
        stops.extend(
            lots::stops(&runs, cell)?
                .into_iter()
                .map(|((grid, coin, sd, t_in), r)| ((grid, format!("{cell} {coin}"), sd, t_in), r)),
        );
    }
    let last =
        s.to.signed_duration_since(chrono::NaiveDate::default())
            .num_days();
    // the four grids side by side, each with its own tape; the lines said in the grids' order
    let said = std::thread::scope(|scope| {
        let running: Vec<_> = GRIDS
            .iter()
            .map(|&grid| {
                let (stops, flight) = (&stops, &flight);
                scope.spawn(move || one(s, tape, no_crossing_ok, grid, stops, flight, last))
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow!("a tape reader failed"))?)
            .collect::<Result<Vec<_>>>()
    })?;
    Ok(said.concat())
}

/// `work/in/p<grid>/` of one grid and the line it says.
fn one(
    s: &Span,
    tape: &Path,
    no_crossing_ok: bool,
    grid: u32,
    stops: &lots::Stops,
    flight: &HashMap<u32, i64>,
    last: i64,
) -> Result<String> {
    let (head, lines) = tsv::open(&s.work.join(format!("sn/p{grid}/fills.tsv")))?;
    let at = tsv::places(
        &head,
        [
            "cell", "phase", "job", "coin", "pos", "lot", "sd", "t_in_ms", "t_out_ms", "how",
            "p_in",
        ],
    )?;
    let mut fills = head.join("\t") + "\n";
    let mut shape = String::from("cell\tphase\tjob\tcoin\tpos\tlot\tmx_stop_gap_ms\n");
    let (mut rows, mut stopped, mut missed) = (0, 0, 0);
    let mut asks: Vec<Ask> = Vec::new();
    for line in lines {
        let line = line?;
        let [cell, phase, job, coin, pos, lot, sd, t_in, t_out, how, px] = tsv::fields(&line, &at)?;
        let id: u32 = tsv::parse(cell)?;
        let Some(&f) = flight.get(&id) else { continue };
        fills.push_str(&line);
        fills.push('\n');
        rows += 1;
        if how != "4" {
            continue;
        }
        let t_in: i64 = tsv::parse(t_in)?;
        let sd = tsv::parse::<i8>(sd)?.signum();
        let r = stops
            .get(&(grid, format!("{id} {coin}"), sd, t_in))
            .with_context(|| format!("no stop: {coin} at {t_in}"))?;
        let p_in: f64 = tsv::parse(px)?;
        asks.push(Ask {
            head: format!("{cell}\t{phase}\t{job}\t{coin}\t{pos}\t{lot}"),
            coin: coin.to_string(),
            sd,
            stop: p_in * (1.0 - f64::from(sd) * r / 100.0),
            t_in,
            t_out: tsv::parse(t_out)?,
            flight: f,
        });
    }
    asks.sort_by(|a, b| (&a.coin, a.t_in).cmp(&(&b.coin, b.t_in)));
    for of in asks.chunk_by(|a, b| a.coin == b.coin) {
        let Some(first) = of.first() else { continue };
        let mut tape = CoinTape::with_last_day(tape, &first.coin, last);
        for x in of {
            let sl = tape.slice(x.t_in - 1_000, x.t_out + 1, x.t_in);
            let gap = trigger(&sl.t, &sl.pe8, x)
                .filter(|&t| t <= x.t_out)
                .map(|t| x.t_out - t);
            if gap.is_some() {
                stopped += 1;
            } else {
                missed += 1;
                // named, so that a gap of 0 written for it can be looked at
                eprintln!(
                    "no_crossing\tgrid {grid}\t{}\tsd {}\tstop {}\tt_in {}\tt_out {}",
                    x.head, x.sd, x.stop, x.t_in, x.t_out
                );
            }
            let _ = writeln!(shape, "{}\t{}", x.head, gap.unwrap_or(0));
        }
    }
    ensure!(
        missed == 0 || no_crossing_ok,
        "grid {grid}: {missed} of {} stopped lots have no crossing print; --no-crossing-ok writes each a gap of 0",
        stopped + missed
    );
    let out = s.work.join(format!("in/p{grid}"));
    std::fs::create_dir_all(&out)?;
    std::fs::write(out.join("fills.tsv"), fills).context("write fills")?;
    std::fs::write(out.join("macd-shape.tsv"), shape).context("write shape")?;
    Ok(format!(
        "gaps\tgrid {grid}\tlots {rows}\tstopped {stopped}\tno_crossing {missed}\n"
    ))
}
