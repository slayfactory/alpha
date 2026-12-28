//! H-620 part 2: the ten deepest falls of a grid's closed $ - peak to the lowest point under it, one fall a stretch under one
//! peak - with what made each.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use alpha::wickentry::tape::DAY_MS;
use chrono::DateTime;

use crate::riskset::money::{Trade, GRIDS};

pub(super) const HEAD: &str = "range\tversion\tgrid\tn\tfall_usd\tfrom_utc\tto_utc\thours\tdays\tlots\tcoins\tlong_usd\tshort_usd\ttop_coin\ttop_usd\ttop_share_pct\ttop_lots\trun_coin\trun_losses\trun_usd\n";

struct Fall {
    deep: f64,
    from: i64,
    to: i64,
}

/// `pieces` in time order: (ms, $).
fn falls(pieces: &[(i64, f64, usize)]) -> Vec<Fall> {
    let mut out: Vec<Fall> = Vec::new();
    let (mut cum, mut top, mut top_at) = (0.0_f64, 0.0_f64, 0_i64);
    let mut open: Option<Fall> = None;
    for &(t, pnl, _) in pieces {
        cum += pnl;
        if cum >= top {
            top = cum;
            top_at = t;
            out.extend(open.take());
            continue;
        }
        let deep = top - cum;
        if open.as_ref().is_none_or(|f| deep > f.deep) {
            open = Some(Fall {
                deep,
                from: top_at,
                to: t,
            });
        }
    }
    out.extend(open);
    out.sort_by(|a, b| b.deep.total_cmp(&a.deep));
    out.truncate(10);
    out
}

fn utc(t: i64) -> String {
    DateTime::from_timestamp_millis(t)
        .map_or_else(String::new, |d| d.format("%Y-%m-%d %H:%M").to_string())
}

fn float(x: i64) -> f64 {
    x.to_string().parse().unwrap_or(f64::NAN)
}

pub(super) fn write(out: &mut String, range: &str, version: &str, v: &[Trade<'_>]) {
    for grid in GRIDS {
        let mut pieces: Vec<(i64, f64, usize)> = v
            .iter()
            .enumerate()
            .filter(|(_, t)| t.l.grid == grid)
            .flat_map(|(i, t)| t.pieces.iter().map(move |p| (p.t, p.pnl, i)))
            .collect();
        pieces.sort_by_key(|x| x.0);
        for (n, f) in falls(&pieces).into_iter().enumerate() {
            // the pieces after the peak, to the low
            let inside: Vec<&(i64, f64, usize)> = pieces
                .iter()
                .filter(|x| x.0 > f.from && x.0 <= f.to)
                .collect();
            let mut coins: BTreeMap<&str, (f64, BTreeSet<usize>)> = BTreeMap::new();
            let (mut long, mut short, mut lots) = (0.0, 0.0, BTreeSet::new());
            for &&(_, pnl, i) in &inside {
                let Some(t) = v.get(i) else {
                    continue;
                };
                let c = coins.entry(t.l.coin.as_str()).or_default();
                c.0 += pnl;
                c.1.insert(i);
                lots.insert(i);
                if t.l.sd > 0 {
                    long += pnl;
                } else {
                    short += pnl;
                }
            }
            let top = coins
                .iter()
                .min_by(|a, b| a.1 .0.total_cmp(&b.1 .0))
                .map(|(c, x)| (*c, x.0, x.1.len()));
            let (top_coin, top_usd, top_lots) = top.unwrap_or(("", 0.0, 0));
            // the longest row of losing lots on one coin among those that closed money inside
            let mut run = ("", 0_u32, 0.0_f64);
            for (coin, (_, mine)) in &coins {
                let mut closed: Vec<(i64, f64)> = mine
                    .iter()
                    .filter_map(|&i| v.get(i))
                    .map(|t| {
                        (
                            t.pieces.iter().map(|p| p.t).max().unwrap_or(t.l.t_out),
                            t.pnl,
                        )
                    })
                    .collect();
                closed.sort_by_key(|x| x.0);
                let (mut k, mut usd) = (0_u32, 0.0);
                for (_, pnl) in closed {
                    if pnl > 0.0 {
                        (k, usd) = (0, 0.0);
                    } else {
                        k += 1;
                        usd += pnl;
                        if k > run.1 || (k == run.1 && usd < run.2) {
                            run = (coin, k, usd);
                        }
                    }
                }
            }
            let hours = float(f.to - f.from) / 3_600_000.0;
            let _ = writeln!(
                out,
                "{range}\t{version}\t{grid}\t{}\t{:.2}\t{}\t{}\t{hours:.1}\t{:.1}\t{}\t{}\t{long:.2}\t{short:.2}\t{top_coin}\t{top_usd:.2}\t{:.0}\t{top_lots}\t{}\t{}\t{:.2}",
                n + 1,
                f.deep,
                utc(f.from),
                utc(f.to),
                float(f.to - f.from) / float(DAY_MS),
                lots.len(),
                coins.len(),
                -100.0 * top_usd / f.deep,
                run.0,
                run.1,
                run.2
            );
        }
    }
}
