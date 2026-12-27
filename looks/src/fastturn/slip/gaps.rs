//! The input of `book walk --stop-at`: the live cell's fills of each grid and, beside them, each stopped lot's ms from the print
//! that set the stop off to the stored sale (`macd-shape.tsv`), as the walk asks for it.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::tsv;
use alpha::wickentry::tape::CoinTape;
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{Context, Result};

use crate::fastturn::load::{Cases, CELL};
use crate::fastturn::Args;
use crate::riskset::lots::DAY_MS;

/// The stop may be sent only after the news of the fill, ms after the fill (one clock).
const NEWS: i64 = 4;

type Key = (u32, String, i8, i64);

/// The first print from the news of the fill or the crossing of the stop, whichever comes later.
fn trigger(t: &[i64], p: &[i64], sd: i8, stop: f64, t_in: i64) -> Option<i64> {
    let from = t.partition_point(|&x| x < t_in);
    let cross = (from..t.len()).find(|&i| {
        p.get(i)
            .is_some_and(|&x| f64::from(sd) * (f64_from_i64(x) / 1e8 - stop) <= stop * 1e-9)
    })?;
    let at = t.get(cross).copied()?.max(t_in + NEWS);
    t.get(t.partition_point(|&x| x < at)).copied()
}

/// Writes `dir/p<grid>/fills.tsv` (the live cell's rows) and `macd-shape.tsv`; returns the counts.
pub fn gaps(c: &Cases, a: &Args, dir: &Path) -> Result<String> {
    let mut stops: HashMap<Key, f64> = HashMap::new();
    for l in &c.lots {
        stops.insert((l.grid, l.coin.clone(), l.sd, l.t_in), l.stop_px);
    }
    let last = c.first + i64::try_from(c.days)? - 1;
    let mut tapes: BTreeMap<String, CoinTape> = BTreeMap::new();
    let mut said = String::new();
    for grid in crate::riskset::money::GRIDS {
        let (head, lines) = tsv::open(&a.dir.join(format!("sn/p{grid}/fills.tsv")))?;
        let at = tsv::places(
            &head,
            [
                "cell", "phase", "job", "coin", "pos", "lot", "sd", "t_in_ms", "t_out_ms", "how",
            ],
        )?;
        let mut fills = head.join("\t") + "\n";
        let mut shape = String::from("cell\tphase\tjob\tcoin\tpos\tlot\tmx_stop_gap_ms\n");
        let (mut rows, mut stopped, mut missed) = (0, 0, 0);
        for line in lines {
            let line = line?;
            let [cell, phase, job, coin, pos, lot, sd, t_in, t_out, how] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(cell)? != CELL {
                continue;
            }
            let t_in: i64 = tsv::parse(t_in)?;
            let day = t_in.div_euclid(DAY_MS);
            if day < c.first || day > last {
                continue;
            }
            let how = how == "4";
            let key = (grid, coin.to_string(), tsv::parse::<i8>(sd)?.signum(), t_in);
            let Some(&stop) = stops.get(&key) else {
                continue;
            };
            fills.push_str(&line);
            fills.push('\n');
            rows += 1;
            if !how {
                continue;
            }
            let t_out: i64 = tsv::parse(t_out)?;
            let tape = tapes
                .entry(coin.to_string())
                .or_insert_with(|| CoinTape::with_last_day(&a.tape, coin, last));
            let s = tape.slice(t_in - 1_000, t_out + 1, t_in);
            let Some(touch) = trigger(&s.t, &s.pe8, key.2, stop, t_in).filter(|&t| t <= t_out)
            else {
                missed += 1;
                // the walk asks a print at trigger: the sale's own is the nearest one
                let _ = writeln!(shape, "{cell}\t{phase}\t{job}\t{coin}\t{pos}\t{lot}\t0");
                continue;
            };
            stopped += 1;
            let _ = writeln!(
                shape,
                "{cell}\t{phase}\t{job}\t{coin}\t{pos}\t{lot}\t{}",
                t_out - touch
            );
        }
        let out = dir.join(format!("p{grid}"));
        std::fs::create_dir_all(&out)?;
        std::fs::write(out.join("fills.tsv"), fills).context("write fills")?;
        std::fs::write(out.join("macd-shape.tsv"), shape).context("write shape")?;
        let _ = writeln!(
            said,
            "gaps\tgrid {grid}\tlots {rows}\tstopped {stopped}\tno_crossing {missed}"
        );
    }
    Ok(said)
}
