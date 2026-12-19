//! TK-1125 trend filter, amendment A3 of PS-1425 (Chronicle PS-1427) item 9: episodes instead of fills — `alpha-wick regimecheck --check episodes --picks CELL,CELL`.
//!
//! Owner: «как закончишь начни считать варианты с отменой торговли на трендах, разного рода. надо несколько концепций придумать и их протитровать» · «у нас конвенция скорости».
//! Per part, cell and coin with a refused fill: an episode = a maximal run of consecutive refused fills of the coin in its entry-time order (no kept fill of the coin between). Per coin of a month the distinct episodes =
//! the union over the parts of the runs' `[first, last]` entry-time intervals, merged where they overlap. Reads the stored base fills file and the cell's filtered fills file of each part (no cache, no walk).
//! Output: `<out>/episodes-<M>-runs.csv` (one row per run) and `<out>/episodes-<M>.csv` (per cell and coin), `M` = the first letter of the first part label.

use super::io::read_fills;
use super::regimechecks::{kept_rows, read_text, Opts};
use crate::breakout::xgrid::xcols::date_of_day;
use anyhow::{bail, Result};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;

/// UTC `YYYY-MM-DD HH:MM:SS` of a time in ms.
fn utc(ms: i64) -> String {
    let (day, sod) = (ms.div_euclid(86_400_000), ms.rem_euclid(86_400_000));
    format!(
        "{} {:02}:{:02}:{:02}",
        date_of_day(day),
        sod / 3_600_000,
        sod % 3_600_000 / 60_000,
        sod % 60_000 / 1000
    )
}

/// The runs of consecutive refused flags along `times` (already in entry order): `(first, last, fills)` per run.
pub fn runs_of(times: &[i64], refused: &[bool]) -> Vec<(i64, i64, usize)> {
    let mut out: Vec<(i64, i64, usize)> = Vec::new();
    let mut open = false;
    for (t, &r) in times.iter().zip(refused) {
        if r {
            match out.last_mut() {
                Some(last) if open => {
                    last.1 = *t;
                    last.2 += 1;
                }
                _ => out.push((*t, *t, 1)),
            }
        }
        open = r;
    }
    out
}

/// The number of intervals after merging the overlapping ones (closed `[first, last]`).
pub fn merged_count(mut iv: Vec<(i64, i64)>) -> usize {
    iv.sort_unstable();
    let mut n = 0usize;
    let mut end = i64::MIN;
    for (a, b) in iv {
        if n == 0 || a > end {
            n += 1;
            end = b;
        } else {
            end = end.max(b);
        }
    }
    n
}

fn med(v: &mut [usize]) -> usize {
    v.sort_unstable();
    v.get(v.len() / 2).copied().unwrap_or(0)
}

pub fn run_episodes(o: &Opts) -> Result<()> {
    if o.picks.is_empty() {
        bail!("--picks: the cells to read");
    }
    let month = o
        .parts
        .first()
        .and_then(|p| p.label.chars().next())
        .unwrap_or('X');
    // (cell, sym) -> per part: (refused, runs), and every run interval
    type Acc = (Vec<(usize, usize)>, Vec<(i64, i64)>);
    let mut acc: BTreeMap<(String, String), Acc> = BTreeMap::new();
    let mut runs_csv =
        String::from("part,cell,sym,first_t_in,last_t_in,first_utc,last_utc,fills\n");
    for p in &o.parts {
        let ff = read_fills(&p.fills)?;
        let ft = read_text(&p.fills)?;
        let mut by_coin: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
        for (i, r) in ff.rows.iter().enumerate() {
            by_coin.entry(r.coin).or_default().push(i);
        }
        for cell in &o.picks {
            let ct = read_text(&o.regime.join(&p.label).join(format!("fills-{cell}.tsv")))?;
            let kept = kept_rows(&ft, &ct)?;
            for (coin, rows) in &by_coin {
                let mut order: Vec<usize> = rows.clone();
                order.sort_by_key(|&i| (ff.rows.get(i).map_or(0, |r| r.t_in), i));
                let times: Vec<i64> = order
                    .iter()
                    .map(|&i| ff.rows.get(i).map_or(0, |r| r.t_in))
                    .collect();
                let refused: Vec<bool> = order
                    .iter()
                    .map(|&i| !kept.get(i).copied().unwrap_or(true))
                    .collect();
                let n_ref = refused.iter().filter(|&&r| r).count();
                if n_ref == 0 {
                    continue;
                }
                let sym = ff
                    .syms
                    .get(coin)
                    .cloned()
                    .unwrap_or_else(|| coin.to_string());
                let runs = runs_of(&times, &refused);
                let e = acc.entry((cell.clone(), sym.clone())).or_default();
                e.0.push((n_ref, runs.len()));
                for &(a, b, n) in &runs {
                    e.1.push((a, b));
                    let _ = writeln!(
                        runs_csv,
                        "{},{cell},{sym},{a},{b},{},{},{n}",
                        p.label,
                        utc(a),
                        utc(b)
                    );
                }
            }
        }
        eprintln!("episodes {}: {} cells", p.label, o.picks.len());
    }
    let mut sum = String::from(
        "cell,sym,parts_with_refusal,refused_min,refused_med,refused_max,runs_min,runs_med,runs_max,distinct_episodes,first_utc,last_utc\n",
    );
    for ((cell, sym), (per, iv)) in &acc {
        let (mut r, mut u): (Vec<usize>, Vec<usize>) = per.iter().copied().unzip();
        let first = iv.iter().map(|x| x.0).min().unwrap_or(0);
        let last = iv.iter().map(|x| x.1).max().unwrap_or(0);
        let _ = writeln!(
            sum,
            "{cell},{sym},{},{},{},{},{},{},{},{},{},{}",
            per.len(),
            r.iter().min().copied().unwrap_or(0),
            med(&mut r),
            r.iter().max().copied().unwrap_or(0),
            u.iter().min().copied().unwrap_or(0),
            med(&mut u),
            u.iter().max().copied().unwrap_or(0),
            merged_count(iv.clone()),
            utc(first),
            utc(last)
        );
    }
    fs::write(o.out.join(format!("episodes-{month}-runs.csv")), runs_csv)?;
    fs::write(o.out.join(format!("episodes-{month}.csv")), sum)?;
    println!(
        "{{\"stage\":\"regimeepisodes\",\"month\":\"{month}\",\"parts\":{},\"cells\":{},\"cell_coins\":{}}}",
        o.parts.len(),
        o.picks.len(),
        acc.len()
    );
    Ok(())
}
