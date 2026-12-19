//! The per-cell table of a walk (TK-1125 gaps 1 / 2 / 8): money, the share of fills the new exit closed, and the largest drawdown of the realised equity and of the 1-s marks, per cell, in PERCENT.
//! Definitions (all in the `agg` CSV header):
//! * money $ = the sum of `net` bps x 1e-4 x 500 $ over the fills of the cell (the P3 column, `mtm.rs`); `money_pct_ctrl` = that in % of the control cell's money on the SAME fills file (the base and the phase with no exit rule);
//! * `exited` = the fills whose `how` is none of 0 (the live centre), 1 (taker at the arrival print), 3 (end of the tape): the new rule closed them; `pct_exit` = exited / fills;
//! * the drawdown of a coin = its `dd_real_usd` / `dd_mtm_usd` of the walk (largest fall of the coin's realised equity, resp. of the equity with the open positions marked at every 1-s close) in % of the coin's one capital
//!   (the `cap` column of the fills file); a coin without a capital is not in the maximum (counted in `n_nocap`); the largest drawdown of the cell = the largest over the coins.
//!
//! Rows file: 13 columns (cell, coin, D, src, ie, then X: kx t_out p_out how net mfe mae cut); m file: 7 columns (cell, coin, dd_mtm_usd, dd_real_usd, float_min_usd, n_marks, n_fills).

use super::io::FillsFile;
use super::kernel::POS;
use super::num::{f64_from_usize, u32_from_f64};
use anyhow::{bail, Context, Result};
use std::collections::HashMap;
use std::path::Path;

pub const ROW_COLS: usize = 13;
pub const M_COLS: usize = 7;
const HOW_BASE: [f64; 3] = [0.0, 1.0, 3.0];

/// `how as i64` is in {0, 1, 3} (the live centre, the taker at the arrival print, the end of the tape): `trunc` is the same cut toward zero and NaN is 0, so a NaN is a base fill.
fn is_base_how(how: f64) -> bool {
    how.is_nan() || HOW_BASE.contains(&how.trunc())
}

/// Read a flat little-endian `f64` matrix with `ncols` columns (the files `walk` writes). The row is collected from an exact-size iterator (one allocation per row; `chunks_exact(8)` never yields a short chunk, the NaN is unreachable).
pub fn read_f64(path: &Path, ncols: usize) -> Result<Vec<Vec<f64>>> {
    let b = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
    if b.len() % (8 * ncols) != 0 {
        bail!(
            "{}: {} bytes is not a whole number of {ncols}-column rows",
            path.display(),
            b.len()
        );
    }
    Ok(b.chunks_exact(8 * ncols)
        .map(|r| {
            r.chunks_exact(8)
                .map(|x| <[u8; 8]>::try_from(x).map_or(f64::NAN, f64::from_le_bytes))
                .collect()
        })
        .collect())
}

/// `read_f64` with the row as a fixed array: a constant column index into it is checked by the compiler, so the readers need no `row[j]` that can panic.
pub fn read_f64_rows<const N: usize>(path: &Path) -> Result<Vec<[f64; N]>> {
    let b = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
    if b.len() % (8 * N) != 0 {
        bail!(
            "{}: {} bytes is not a whole number of {N}-column rows",
            path.display(),
            b.len()
        );
    }
    Ok(b.chunks_exact(8 * N)
        .map(|r| {
            let mut row = [f64::NAN; N];
            for (v, x) in row.iter_mut().zip(r.chunks_exact(8)) {
                *v = <[u8; 8]>::try_from(x).map_or(f64::NAN, f64::from_le_bytes);
            }
            row
        })
        .collect())
}

#[derive(Clone, Debug, PartialEq)]
pub struct CellAgg {
    pub name: String,
    pub n_fills: usize,
    pub n_exit: usize,
    pub money_usd: f64,
    pub money_pct_ctrl: f64,
    pub dd_real_pct: f64,
    pub dd_real_coin: String,
    pub dd_mtm_pct: f64,
    pub dd_mtm_coin: String,
    pub n_coins: usize,
    pub n_nocap: usize,
}

/// One row per cell. `ctrl` = the index of the control cell (its money is the 100 % of `money_pct_ctrl`).
pub fn aggregate(
    ff: &FillsFile,
    rows: &[Vec<f64>],
    m: &[Vec<f64>],
    names: &[String],
    ctrl: usize,
) -> Vec<CellAgg> {
    let mut cap: HashMap<u32, f64> = HashMap::new();
    for r in &ff.rows {
        cap.entry(r.coin).or_insert(r.cap);
    }
    let mut out: Vec<CellAgg> = names
        .iter()
        .map(|n| CellAgg {
            name: n.clone(),
            n_fills: 0,
            n_exit: 0,
            money_usd: 0.0,
            money_pct_ctrl: f64::NAN,
            dd_real_pct: 0.0,
            dd_real_coin: String::new(),
            dd_mtm_pct: 0.0,
            dd_mtm_coin: String::new(),
            n_coins: 0,
            n_nocap: 0,
        })
        .collect();
    for r in rows {
        let &[cell, _, _, _, _, _, _, _, how, net, ..] = r.as_slice() else {
            continue;
        };
        let Some(a) = out.get_mut(usize::try_from(u32_from_f64(cell)).unwrap_or(usize::MAX)) else {
            continue;
        };
        a.n_fills += 1;
        a.money_usd += net * 1e-4 * POS;
        if !is_base_how(how) {
            a.n_exit += 1;
        }
    }
    for r in m {
        let &[cell, coin, dd_mtm, dd_real, ..] = r.as_slice() else {
            continue;
        };
        let Some(a) = out.get_mut(usize::try_from(u32_from_f64(cell)).unwrap_or(usize::MAX)) else {
            continue;
        };
        a.n_coins += 1;
        let coin = u32_from_f64(coin);
        let k = cap.get(&coin).copied().unwrap_or(0.0);
        if k <= 0.0 {
            a.n_nocap += 1;
            continue;
        }
        let sym = ff.syms.get(&coin).cloned().unwrap_or_default();
        let (dm, dr) = (100.0 * dd_mtm / k, 100.0 * dd_real / k);
        if dr > a.dd_real_pct {
            a.dd_real_pct = dr;
            a.dd_real_coin = sym.clone();
        }
        if dm > a.dd_mtm_pct {
            a.dd_mtm_pct = dm;
            a.dd_mtm_coin = sym;
        }
    }
    let base = out.get(ctrl).map_or(f64::NAN, |c| c.money_usd);
    for c in &mut out {
        c.money_pct_ctrl = if base != 0.0 {
            100.0 * c.money_usd / base
        } else {
            f64::NAN
        };
    }
    out
}

pub fn csv_header() -> &'static str {
    "cell,fills,exited,pct_exited,money_usd,money_pct_ctrl,dd_real_pct,dd_real_coin,dd_mtm_pct,dd_mtm_coin,coins,coins_no_capital"
}

pub fn csv_line(c: &CellAgg) -> String {
    format!(
        "{},{},{},{:.4},{:.4},{:.4},{:.4},{},{:.4},{},{},{}",
        c.name,
        c.n_fills,
        c.n_exit,
        if c.n_fills > 0 {
            100.0 * f64_from_usize(c.n_exit) / f64_from_usize(c.n_fills)
        } else {
            f64::NAN
        },
        c.money_usd,
        c.money_pct_ctrl,
        c.dd_real_pct,
        c.dd_real_coin,
        c.dd_mtm_pct,
        c.dd_mtm_coin,
        c.n_coins,
        c.n_nocap
    )
}

/// Read the three files of a walk directory and the fills file, write the CSV of the cells.
pub fn run_agg(fills: &Path, walk_dir: &Path, ctrl: &str, out: &Path) -> Result<()> {
    let ff = super::io::read_fills(fills)?;
    let names: Vec<String> = std::fs::read_to_string(walk_dir.join("cells.txt"))?
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    let ci = names
        .iter()
        .position(|n| n == ctrl)
        .with_context(|| format!("control cell {ctrl:?} is not in {}", walk_dir.display()))?;
    let rows = read_f64(&walk_dir.join("rows.f64"), ROW_COLS)?;
    let m = read_f64(&walk_dir.join("m.f64"), M_COLS)?;
    let agg = aggregate(&ff, &rows, &m, &names, ci);
    let mut s = String::from(csv_header());
    s.push('\n');
    for c in &agg {
        s.push_str(&csv_line(c));
        s.push('\n');
    }
    std::fs::write(out, s).with_context(|| format!("write {}", out.display()))?;
    Ok(())
}
