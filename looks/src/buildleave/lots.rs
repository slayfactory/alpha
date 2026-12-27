//! The stored lots of the live cell over a range, as long-line reads them: side, fine step, order price, blow, $.

use alpha::wickentry::tape::DAY_MS;
use anyhow::{ensure, Result};

use super::{Args, Span};
use crate::fastturn::load::{self, Cases, Source};
use crate::riskset::money::trade;

#[derive(Clone)]
pub struct Lot {
    pub sym: String,
    /// +1 long, -1 short
    pub sd: i8,
    pub t_blow: i64,
    pub listed: bool,
    pub p_in: f64,
    /// the lot's $ (the four grids are four lots: a sum is divided by 4)
    pub pnl: f64,
    pub stopped: bool,
    /// its place in the range's cases
    pub at: usize,
}

pub fn read(a: &Args, span: &Span) -> Result<(Vec<Lot>, Cases)> {
    let loader = crate::fastturn::Args {
        dir: span.lots.clone(),
        from: date(span.floor)?,
        to: date(span.lots_last)?,
        flight_dir: None,
        flight_gate: Vec::new(),
        store: span.lots.clone(),
        tape: a.tape.clone(),
        charge_run: Vec::new(),
        charge_walk: None,
        charge_cell: None,
        gate: Vec::new(),
        threads: a.threads,
        draws: 0,
        out: a.out.clone(),
        push: false,
        borders: None,
        rule: false,
        saw: false,
        saw_seen: None,
        slip_gaps: None,
        slip: None,
        slip_borders: None,
        stood_fills: None,
        stood: None,
    };
    let cases = load::read(
        &loader,
        &Source {
            runs: load::runs_of(&span.lots),
            walk: span.lots.join("walk-news.tsv"),
            cell: load::CELL,
            flight: 4,
            books: None,
        },
    )?;
    let mut out = Vec::new();
    for (at, (l, m)) in cases.lots.iter().zip(&cases.meta).enumerate() {
        let d = m.t_blow.div_euclid(DAY_MS);
        if m.broken || d < span.first || d > span.lots_last {
            continue;
        }
        let Some(t) = trade(l, false, false, 0) else {
            continue;
        };
        out.push(Lot {
            sym: l.coin.clone(),
            sd: l.sd.signum(),
            t_blow: m.t_blow,
            listed: l.fine,
            p_in: l.p_in,
            pnl: t.pnl,
            stopped: m.how == 4,
            at,
        });
    }
    ensure!(!out.is_empty(), "{}: no lots", span.name);
    Ok((out, cases))
}

fn date(day: i64) -> Result<chrono::NaiveDate> {
    let epoch = chrono::NaiveDate::default();
    let at = epoch.checked_add_signed(chrono::Duration::days(day));
    at.ok_or_else(|| anyhow::anyhow!("day {day}"))
}
