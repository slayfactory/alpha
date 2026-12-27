//! The price of an exit by PS-1513 «Price», one reader for Binance's stored lots and Bybit's: the worse of two prints of our own side - the last one within 1 s up to the exit's arrival and the first one at or after it
//! within 1 s. With one of them, that one; with none, the model's price less the mean gap of the worst quarter of the lots that had a print, counted. Arrival = the engine's `t_out_ms` (the print that filled the exit
//! order, the order's latency inside). Our own side: a long position leaves by selling (prints where the taker sold), a short one by buying.

use crate::wickwalk::tape::{CoinTape, DAY_MS};
use anyhow::{anyhow, bail, Context, Result};
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

const WIN_MS: i64 = 1_000;

#[derive(clap::Args, Debug)]
pub struct PriceArgs {
    /// the tick store of the venue of the lots
    #[arg(long)]
    pub root: PathBuf,
    /// an engine's `fills.tsv`
    #[arg(long)]
    pub fills: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
}

/// What the tape says at an exit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exit {
    /// the worse of our side's two prints; `None` = neither is there
    pub own: Option<f64>,
    /// how many of the two were there
    pub sides: u8,
    /// the last print of any side up to the arrival
    pub any: Option<f64>,
}

/// `sd` +1 long (the exit sells), -1 short; `sell[i]` = the taker of print `i` sold.
#[must_use]
pub fn exit_at(t: &[i64], p: &[f64], sell: &[bool], sd: i8, arrive: i64) -> Exit {
    let want = sd > 0;
    let n = t.partition_point(|&x| x <= arrive);
    let ours = |i: &usize| sell.get(*i) == Some(&want);
    let before = (0..n)
        .rev()
        .take_while(|&i| t.get(i).is_some_and(|&x| x >= arrive - WIN_MS))
        .find(ours);
    let from = t.partition_point(|&x| x < arrive);
    let after = (from..t.len())
        .take_while(|&i| t.get(i).is_some_and(|&x| x <= arrive + WIN_MS))
        .find(ours);
    let found: Vec<f64> = [before, after]
        .into_iter()
        .flatten()
        .filter_map(|i| p.get(i).copied())
        .collect();
    // worse = the lower sale of a long, the higher purchase of a short
    let own = found
        .iter()
        .copied()
        .reduce(|a, b| if sd > 0 { a.min(b) } else { a.max(b) });
    Exit {
        standing: None,
        own,
        sides: u8::try_from(found.len()).unwrap_or(0),
        any: n.checked_sub(1).and_then(|i| p.get(i).copied()),
    }
}

/// The mean of the worst quarter of the gaps (a fraction of the model's price, positive = the tape is worse); 0 without one.
#[must_use]
pub fn worst_quarter(gaps: &mut [f64]) -> f64 {
    gaps.sort_by(|a, b| b.total_cmp(a));
    let n = gaps.len().div_ceil(4);
    let mut sum = 0.0;
    let mut k = 0.0;
    for g in gaps.iter().take(n) {
        sum += g;
        k += 1.0;
    }
    if k > 0.0 {
        sum / k
    } else {
        0.0
    }
}

struct Lot {
    line: usize,
    coin: String,
    sd: i8,
    t_out: i64,
    model: f64,
}

fn lots(text: &str) -> Result<Vec<Lot>> {
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
    let col = |n: &str| {
        head.iter()
            .position(|x| *x == n)
            .ok_or_else(|| anyhow!("no column {n}"))
    };
    let (ic, is, it, ip) = (col("coin")?, col("sd")?, col("t_out_ms")?, col("p_out")?);
    lines
        .enumerate()
        .map(|(line, l)| {
            let f: Vec<&str> = l.split('\t').collect();
            let (Some(coin), Some(sd), Some(t), Some(p)) =
                (f.get(ic), f.get(is), f.get(it), f.get(ip))
            else {
                bail!("a short row: {l}");
            };
            Ok(Lot {
                line,
                coin: (*coin).to_string(),
                sd: sd.parse()?,
                t_out: t.parse()?,
                model: p.parse()?,
            })
        })
        .collect()
}

/// `alpha-wickentry bybit price`: the lots' exit prices beside the model's.
pub fn run(a: &PriceArgs) -> Result<()> {
    let text =
        fs::read_to_string(&a.fills).with_context(|| format!("read {}", a.fills.display()))?;
    let mut lots = lots(&text)?;
    lots.sort_by(|x, y| (&x.coin, x.t_out).cmp(&(&y.coin, y.t_out)));
    let mut tape: Option<(String, CoinTape)> = None;
    let mut found = Vec::with_capacity(lots.len());
    for l in &lots {
        if tape.as_ref().is_none_or(|x| x.0 != l.coin) {
            tape = Some((
                l.coin.clone(),
                CoinTape::with_last_day(&a.root, &l.coin, l.t_out.div_euclid(DAY_MS) + 366),
            ));
        }
        let Some((_, t)) = tape.as_mut() else {
            bail!("no tape");
        };
        let (sl, _, sell) =
            t.slice_usd_bm(l.t_out - WIN_MS, l.t_out + WIN_MS + 1, l.t_out - WIN_MS);
        let p: Vec<f64> = sl
            .pe8
            .iter()
            .map(|&x| crate::wickwalk::num::f64_from_i64(x) / 1e8)
            .collect();
        found.push(exit_at(&sl.t, &p, &sell, l.sd, l.t_out));
    }
    let mut gaps: Vec<f64> = lots
        .iter()
        .zip(&found)
        .filter_map(|(l, e)| e.own.map(|p| f64::from(l.sd) * (l.model - p) / l.model))
        .collect();
    let worst = worst_quarter(&mut gaps);
    let mut rows: Vec<(usize, String)> = Vec::with_capacity(lots.len());
    let (mut none, mut one) = (0usize, 0usize);
    for (l, e) in lots.iter().zip(&found) {
        none += usize::from(e.sides == 0);
        one += usize::from(e.sides == 1);
        let price = e.own.unwrap_or(l.model * (1.0 - f64::from(l.sd) * worst));
        let any = e.any.map_or_else(String::new, |p| p.to_string());
        rows.push((
            l.line,
            format!(
                "{}\t{}\t{}\t{}\t{price}\t{}\t{any}",
                l.coin, l.sd, l.t_out, l.model, e.sides
            ),
        ));
    }
    rows.sort_by_key(|x| x.0);
    let mut out = String::from("coin\tsd\tt_out_ms\tp_model\tp_tape\tsides\tp_any\n");
    for (_, r) in &rows {
        writeln!(out, "{r}")?;
    }
    fs::write(&a.out, out)?;
    println!(
        "lots {}, with one print of the two {one}, with none {none}; mean gap of the worst quarter {worst}",
        lots.len()
    );
    Ok(())
}
