//! `book hold --dd <cell>,..` (TK-1125, H-530): is a row's smaller drawdown one path's luck? Each listed book beside the live rule on 3-day
//! blocks drawn together, on each of the four grids and on each half of the days, and the lots of the live rule's own drawdowns.

use super::super::{matched, num, quantile, Lot, Table, BLOCKS, DAY_MS, GRIDS};
use super::{drawdown, sum, Timed};
use crate::wickentry::retune::natr::Rng;
use anyhow::Result;
use std::collections::BTreeSet;
use std::path::Path;

/// The first day of the second half: 9 November (day 0 = 1 October).
const HALF_DAY: usize = 39;
const PHASES: [u32; 4] = [0, 500, 250, 750];

pub(super) struct Tables {
    boot: Table,
    parts: Table,
    trades: Table,
}

/// ($, drawdown) of one drawn path: the live rule's, the row's.
type Draw = ((f64, f64), (f64, f64));
/// Per grid, per 3-day block: the $ of the lots in the order of their exits.
pub(super) type Cut = Vec<Vec<Vec<f64>>>;

pub(super) fn cut(v: &[&Lot]) -> Cut {
    PHASES
        .iter()
        .map(|&g| {
            let mut own: Vec<&Lot> = v.iter().copied().filter(|l| l.phase == g).collect();
            own.sort_by_key(|l| l.t_out);
            let mut blocks = vec![Vec::new(); BLOCKS];
            for l in own {
                if let Some(b) = blocks.get_mut(l.block()) {
                    b.push(l.usd());
                }
            }
            blocks
        })
        .collect()
}

/// $ and drawdown of one drawn path, the mean of the grids.
pub(super) fn path(c: &Cut, draw: &[usize]) -> (f64, f64) {
    let (mut usd, mut dd) = (0.0, 0.0);
    for grid in c {
        let (mut cum, mut top, mut worst) = (0.0_f64, 0.0_f64, 0.0_f64);
        for &b in draw {
            for x in grid.get(b).into_iter().flatten() {
                cum += x;
                top = top.max(cum);
                worst = worst.max(top - cum);
            }
        }
        usd += cum;
        dd += worst;
    }
    (usd / GRIDS, dd / GRIDS)
}

/// The 5 %, 50 % and 95 % points of the finite values.
fn points(mut v: Vec<f64>) -> [String; 3] {
    v.retain(|x| x.is_finite());
    v.sort_by(f64::total_cmp);
    [50, 500, 950].map(|p| num(quantile(&v, p)))
}

fn share(v: &[bool]) -> String {
    let yes = v.iter().filter(|&&x| x).count();
    num(super::super::float(yes) / super::super::float(v.len()))
}

/// The lots between the peak and the trough of the deepest fall of one grid, with the fall in $.
fn fall<'a>(v: &[&'a Lot]) -> (Vec<&'a Lot>, f64) {
    let mut by = v.to_vec();
    by.sort_by_key(|l| l.t_out);
    let (mut cum, mut top, mut worst) = (0.0_f64, 0.0_f64, 0.0_f64);
    let (mut peak, mut from, mut to) = (0, 0, 0);
    for (i, l) in by.iter().enumerate() {
        cum += l.usd();
        if cum >= top {
            top = cum;
            peak = i + 1;
        }
        if top - cum > worst {
            worst = top - cum;
            (from, to) = (peak, i + 1);
        }
    }
    (by.get(from..to).map_or_else(Vec::new, <[_]>::to_vec), worst)
}

fn utc(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .map_or_else(String::new, |d| d.format("%Y-%m-%d %H:%M:%S").to_string())
}

impl Tables {
    pub(super) fn new() -> Tables {
        Tables {
            boot: Table::new(
                "hold-dd-boot.tsv",
                "set row usd dd usd_at_live_dd live_usd live_dd live_dd_p5 live_dd_p50 live_dd_p95 row_dd_p5 row_dd_p50 row_dd_p95 live_usd_p5 live_usd_p50 live_usd_p95 row_usd_p5 row_usd_p50 row_usd_p95 at_dd_p5 at_dd_p50 at_dd_p95 share_more_usd share_less_dd share_beats_at_equal_dd",
            ),
            parts: Table::new("hold-dd-parts.tsv", "set part row lots usd dd usd_at_live_dd"),
            trades: Table::new(
                "hold-dd-trades.tsv",
                "set grid grid_dd fill_utc exit_utc day coin side usd signal_to_fill_ms stopped not_taken_by",
            ),
        }
    }

    /// `live` = the live rule's lots of the set with their times; `rows` = the books beside it.
    pub(super) fn add(
        &mut self,
        set: &str,
        live: &[Timed<'_>],
        rows: &[(String, Vec<&Lot>)],
        draws: usize,
        seed: u64,
    ) {
        let base: Vec<&Lot> = live.iter().map(|t| t.lot).collect();
        let (base_usd, base_dd) = (sum(&base, |_| true), drawdown(&base));
        let base_cut = cut(&base);
        for (name, v) in rows {
            let (usd, dd) = (sum(v, |_| true), drawdown(v));
            let row_cut = cut(v);
            let mut rng = Rng(seed);
            let drawn: Vec<Draw> = (0..draws)
                .map(|_| {
                    let draw: Vec<usize> = (0..BLOCKS).map(|_| rng.below(BLOCKS)).collect();
                    (path(&base_cut, &draw), path(&row_cut, &draw))
                })
                .collect();
            let of = |f: fn(&Draw) -> f64| points(drawn.iter().map(f).collect());
            let is = |f: fn(&Draw) -> bool| share(&drawn.iter().map(f).collect::<Vec<_>>());
            let mut r = vec![
                set.to_string(),
                name.clone(),
                num(usd),
                num(dd),
                num(usd * base_dd / dd),
                num(base_usd),
                num(base_dd),
            ];
            r.extend(of(|d| d.0 .1));
            r.extend(of(|d| d.1 .1));
            r.extend(of(|d| d.0 .0));
            r.extend(of(|d| d.1 .0));
            r.extend(of(|d| d.1 .0 * d.0 .1 / d.1 .1));
            r.push(is(|d| d.1 .0 > d.0 .0));
            r.push(is(|d| d.1 .1 < d.0 .1));
            r.push(is(|d| d.1 .0 * d.0 .1 > d.0 .0 * d.1 .1));
            self.boot.push(&r);
        }
        self.add_parts(set, &base, rows);
        self.add_trades(set, live, &base, rows);
    }

    fn add_parts(&mut self, set: &str, base: &[&Lot], rows: &[(String, Vec<&Lot>)]) {
        type Part = (String, f64, Box<dyn Fn(&Lot) -> bool>);
        let mut parts: Vec<Part> = PHASES
            .iter()
            .map(|&g| -> Part { (format!("grid {g}"), GRIDS, Box::new(move |l| l.phase == g)) })
            .collect();
        parts.push((
            "1 Oct - 8 Nov".into(),
            1.0,
            Box::new(|l| l.day() < HALF_DAY),
        ));
        parts.push((
            "9 Nov - 18 Dec".into(),
            1.0,
            Box::new(|l| l.day() >= HALF_DAY),
        ));
        for (part, scale, keep) in &parts {
            let of = |v: &[&Lot]| {
                let v: Vec<&Lot> = v.iter().copied().filter(|l| keep(l)).collect();
                (v.len(), sum(&v, |_| true) * scale, drawdown(&v))
            };
            let live = of(base);
            let named = std::iter::once(("live", base))
                .chain(rows.iter().map(|r| (r.0.as_str(), r.1.as_slice())));
            for (name, v) in named {
                let (n, usd, dd) = of(v);
                self.parts.push(&[
                    set.into(),
                    part.clone(),
                    name.into(),
                    num(super::super::float(n) * scale / GRIDS),
                    num(usd),
                    num(dd),
                    num(usd * live.2 / dd),
                ]);
            }
        }
    }

    fn add_trades(
        &mut self,
        set: &str,
        live: &[Timed<'_>],
        base: &[&Lot],
        rows: &[(String, Vec<&Lot>)],
    ) {
        let taken: Vec<(&str, BTreeSet<usize>)> = rows
            .iter()
            .map(|r| {
                let pairs = matched(base, &r.1);
                (r.0.as_str(), pairs.iter().map(|p| p.0).collect())
            })
            .collect();
        for g in PHASES {
            let own: Vec<&Lot> = base.iter().copied().filter(|l| l.phase == g).collect();
            let (lots, dd) = fall(&own);
            for l in lots {
                let Some((i, t)) = live
                    .iter()
                    .enumerate()
                    .find(|(_, t)| std::ptr::eq(t.lot, l))
                else {
                    continue;
                };
                let not: Vec<&str> = taken
                    .iter()
                    .filter(|x| !x.1.contains(&i))
                    .map(|x| x.0)
                    .collect();
                self.trades.push(&[
                    set.into(),
                    g.to_string(),
                    num(dd),
                    utc(l.t_in),
                    utc(l.t_out),
                    (l.t_in.div_euclid(DAY_MS)).to_string(),
                    l.coin.clone(),
                    l.sd.to_string(),
                    num(l.usd()),
                    t.signal_to_fill.to_string(),
                    u8::from(t.stopped).to_string(),
                    if not.is_empty() {
                        "-".to_string()
                    } else {
                        not.join(", ")
                    },
                ]);
            }
        }
    }

    pub(super) fn write(&self, dir: &Path) -> Result<()> {
        for t in [&self.boot, &self.parts, &self.trades] {
            t.write(dir)?;
        }
        Ok(())
    }
}
