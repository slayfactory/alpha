//! TK-1125 retune run M-MACD, the cost-pass table (Chronicle PS-1446 = amendment 3 (f); В-339: every number is computed here).
//!
//! `alpha-wickentry retune ladder-mm-cost --dir <root> --pick <mm-cost-pick.tsv> --phases 0,250,500,750 --out <dir>` reads, for every row of the pick file (combo, X, tag = top | R1 | R2, host, chunk, id): the main row
//! (`<root>/M<chunk>-p<phase>`, `mt` = 0) and the cost rows (`<root>/C-p<phase>`, `mt` = 1 / 2 / 4 ticks, `cellmap.tsv` of `cost_cells.py`), takes the median over the phases of `ret_pct`, `dd_pct`, `calmar` and the net per
//! lot in bps (1e4 x the lots' net / (LOT_USD x lots), the fill statistics of the pass) and writes `mm-cost.tsv` and `mm-cost.md`. The break-even `mt` is a MODEL: the straight line through the four medians (least squares) of the
//! return, and of the net per lot, against `mt`, and its zero. A row whose return at 2 ticks is below 0 is printed with «cost-negative at 2 ticks»; the label of the main row is never changed by it.

use super::combos_tables::{id_of, medians, parse_f, read_risk, read_tsv, sc, Rec};
use super::ladder_mm::{net_bps_of, read_fillstat};
use anyhow::{anyhow, Result};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The slippage levels of the cost pass in ticks (`mt` 0 is the main row).
pub const MTS: [&str; 4] = ["0", "1", "2", "4"];

/// What `retune ladder-mm-cost` reads.
pub struct CostArgs {
    pub dir: PathBuf,
    pub pick: PathBuf,
    pub phases: Vec<i64>,
    pub out: PathBuf,
}

/// One row at one `mt`, the median over the phases (`MISSING` when no phase was read).
#[derive(Clone, Copy, Debug)]
pub struct Pt {
    pub ret: f64,
    pub dd_pct: f64,
    pub calmar: f64,
    pub bps: f64,
    pub lots: f64,
    /// phases read (of the requested)
    pub n: usize,
}

impl Pt {
    pub const MISSING: Pt = Pt {
        ret: f64::NAN,
        dd_pct: f64::NAN,
        calmar: f64::NAN,
        bps: f64::NAN,
        lots: f64::NAN,
        n: 0,
    };
}

fn fx(x: f64, d: usize) -> String {
    if x.is_nan() {
        "n/a".to_string()
    } else {
        format!("{x:.d$}")
    }
}

fn nf(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

fn med(v: &[f64]) -> f64 {
    super::volcut::median(
        &v.iter()
            .copied()
            .filter(|x| !x.is_nan())
            .collect::<Vec<f64>>(),
    )
}

/// The zero of the least-squares line through `(xs, ys)`, a MODEL of a break-even: NaN when the line does not fall (slope >= 0) or starts at or below 0 (nothing to cross), fewer than 2 finite points, or all `xs` equal.
#[must_use]
pub fn line_zero(xs: &[f64], ys: &[f64]) -> f64 {
    let pts: Vec<(f64, f64)> = xs
        .iter()
        .copied()
        .zip(ys.iter().copied())
        .filter(|(x, y)| x.is_finite() && y.is_finite())
        .collect();
    let n = nf(pts.len());
    if pts.len() < 2 {
        return f64::NAN;
    }
    let (mx, my) = (
        pts.iter().map(|p| p.0).sum::<f64>() / n,
        pts.iter().map(|p| p.1).sum::<f64>() / n,
    );
    let sxx: f64 = pts.iter().map(|p| (p.0 - mx) * (p.0 - mx)).sum();
    if sxx <= 1e-12 {
        return f64::NAN;
    }
    let b = pts.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum::<f64>() / sxx;
    let a = my - b * mx;
    if b < 0.0 && a > 0.0 {
        -a / b
    } else {
        f64::NAN
    }
}

/// The medians of one cell over the phases of its passes: `get(phase)` gives that phase's record and fill statistics.
fn point(phases: &[i64], get: &dyn Fn(i64) -> Option<(Rec, f64, f64)>) -> Pt {
    let (mut rec, mut bps, mut lots) = (Vec::new(), Vec::new(), Vec::new());
    for &ph in phases {
        if let Some((r, net, l)) = get(ph) {
            rec.push(r);
            bps.push(net_bps_of(net, l));
            lots.push(l);
        }
    }
    if rec.is_empty() {
        return Pt::MISSING;
    }
    let m = medians(&rec);
    Pt {
        ret: sc(&m, "ret_pct"),
        dd_pct: sc(&m, "dd_pct"),
        calmar: sc(&m, "calmar"),
        bps: med(&bps),
        lots: med(&lots),
        n: rec.len(),
    }
}

type PassData = (HashMap<u32, Rec>, HashMap<u32, (f64, f64)>);
type CellKey = (String, String, String, String, String, String);

/// `out/risk.tsv` and `out/fillstat.tsv` of a pass: the record, and the net $ and the lots by cell id.
fn read_pass(d: &Path) -> Result<PassData> {
    let risk = read_risk(&d.join("out/risk.tsv"))?;
    let fs = read_fillstat(&d.join("out/fillstat.tsv"))?
        .into_iter()
        .map(|(k, (f, _))| (k, (f.net, f.lots)))
        .collect();
    Ok((risk, fs))
}

/// One row of the table.
#[derive(Clone, Debug)]
pub struct CostRow {
    pub combo: String,
    pub x: String,
    pub tag: String,
    pub host: String,
    /// the points at `MTS`
    pub pts: [Pt; 4],
    /// the model break-even `mt` (ticks) from the return, and from the net per lot
    pub be_ret: f64,
    pub be_bps: f64,
}

/// The cost pass of a phase: its records and the map (src chunk, src id, combo, X, tag, mt) -> the cost cell's id.
fn read_cost_pass(d: &Path) -> Result<(PassData, HashMap<CellKey, u32>)> {
    let (h, rows) = read_tsv(&d.join("cellmap.tsv"))?;
    let cx = |n: &str| {
        h.iter()
            .position(|c| c == n)
            .ok_or_else(|| anyhow!("cellmap: no column {n}"))
    };
    let cols = [
        cx("src_chunk")?,
        cx("src_id")?,
        cx("combo")?,
        cx("X")?,
        cx("tag")?,
        cx("mt")?,
    ];
    let idc = cx("id")?;
    let mut map = HashMap::new();
    for r in &rows {
        let g = |i: usize| r.get(i).cloned().unwrap_or_default();
        let key = (
            g(cols[0]),
            g(cols[1]),
            g(cols[2]),
            g(cols[3]),
            g(cols[4]),
            g(cols[5]),
        );
        map.insert(key, id_of(parse_f(&g(idc))));
    }
    Ok((read_pass(d)?, map))
}

/// The table rows; `dir` holds `M<chunk>-p<phase>` and `C-p<phase>`.
pub fn read_cost(a: &CostArgs) -> Result<Vec<CostRow>> {
    let (ph, picks) = read_tsv(&a.pick)?;
    let ix = |n: &str| {
        ph.iter()
            .position(|c| c == n)
            .ok_or_else(|| anyhow!("cost pick: no column {n}"))
    };
    let (ic, ixx, it, ih, ik, ii) = (
        ix("combo")?,
        ix("X")?,
        ix("tag")?,
        ix("host")?,
        ix("chunk")?,
        ix("id")?,
    );
    // passes: the cost ones by phase, the main ones by (chunk, phase)
    let mut cost: HashMap<i64, (PassData, HashMap<CellKey, u32>)> = HashMap::new();
    let mut main: HashMap<(String, i64), PassData> = HashMap::new();
    for &p in &a.phases {
        cost.insert(p, read_cost_pass(&a.dir.join(format!("C-p{p}")))?);
        for r in &picks {
            let ch = r.get(ik).cloned().unwrap_or_default();
            if !main.contains_key(&(ch.clone(), p)) {
                let pd = read_pass(&a.dir.join(format!("M{ch}-p{p}")))?;
                main.insert((ch, p), pd);
            }
        }
    }
    let mut out = Vec::new();
    for r in &picks {
        let g = |i: usize| r.get(i).cloned().unwrap_or_default();
        let (combo, x, tag, host, chunk, id) =
            (g(ic), g(ixx), g(it), g(ih), g(ik), id_of(parse_f(&g(ii))));
        let mut pts = [Pt::MISSING; 4];
        for (k, mt) in MTS.iter().enumerate() {
            let get = |p: i64| -> Option<(Rec, f64, f64)> {
                if *mt == "0" {
                    let pd = main.get(&(chunk.clone(), p))?;
                    let (net, lots) = pd.1.get(&id).copied()?;
                    Some((pd.0.get(&id)?.clone(), net, lots))
                } else {
                    let ((risk, fs), map) = cost.get(&p)?;
                    let cid = map
                        .get(&(
                            chunk.clone(),
                            id.to_string(),
                            combo.clone(),
                            x.clone(),
                            tag.clone(),
                            (*mt).to_string(),
                        ))
                        .copied()?;
                    let (net, lots) = fs.get(&cid).copied()?;
                    Some((risk.get(&cid)?.clone(), net, lots))
                }
            };
            if let Some(slot) = pts.get_mut(k) {
                *slot = point(&a.phases, &get);
            }
        }
        let xs: Vec<f64> = MTS.iter().map(|m| parse_f(m)).collect();
        let be_ret = line_zero(&xs, &pts.iter().map(|p| p.ret).collect::<Vec<f64>>());
        let be_bps = line_zero(&xs, &pts.iter().map(|p| p.bps).collect::<Vec<f64>>());
        out.push(CostRow {
            combo,
            x,
            tag,
            host,
            pts,
            be_ret,
            be_bps,
        });
    }
    Ok(out)
}

/// `mm-cost.tsv`.
#[must_use]
pub fn cost_tsv(rows: &[CostRow]) -> String {
    let mut s = String::from(
        "combo\tX\ttag\thost\tmt\tret_pct\tdd_pct\tcalmar\tnet_bps_per_lot\tlots\tphases\tbreak_even_mt_ret_model\tbreak_even_mt_bps_model\n",
    );
    for r in rows {
        for (k, p) in r.pts.iter().enumerate() {
            let _ = writeln!(
                s,
                "{}\t{}\t{}\t{}\t{}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.0}\t{}\t{}\t{}",
                r.combo,
                r.x,
                r.tag,
                r.host,
                MTS.get(k).copied().unwrap_or("?"),
                p.ret,
                p.dd_pct,
                p.calmar,
                p.bps,
                p.lots,
                p.n,
                fx(r.be_ret, 3),
                fx(r.be_bps, 3)
            );
        }
    }
    s
}

/// `mm-cost.md`: per combo, the top cell, R1 and R2 at `mt` 0 / 1 / 2 / 4, the model break-even, the fact «cost-negative at 2 ticks».
#[must_use]
pub fn cost_md(rows: &[CostRow]) -> String {
    let mut s = String::from(
        "# Run M-MACD, the cost pass (PS-1446 (f)): slippage `mt` ticks on the signal exits, the median over the phases\n\n\
         `ret %` = marked return of the run in % of D0; `DD %` = max drawdown in % of the equity at its peak; `calmar` = ret / DD; `bps` = the net per lot in bps of the lot's notional (1e4 x net / (500 $ x lots)). \
         The break-even `mt` is a MODEL: the straight line through the four medians against `mt`, its zero (n/a: the line does not fall, or starts at or below 0). The label of the main row is not changed by this table.\n\n\
         | combo | X % | cell | host | mt | ret % | DD % | calmar | bps / lot | lots | break-even mt (return; model) | break-even mt (bps; model) |\n|---|---|---|---|---|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        for (k, p) in r.pts.iter().enumerate() {
            let tail = if k == 0 {
                format!("{} | {}", fx(r.be_ret, 2), fx(r.be_bps, 2))
            } else {
                " | ".to_string()
            };
            let _ = writeln!(
                s,
                "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {:.0} | {} |",
                r.combo,
                r.x,
                r.tag,
                r.host,
                MTS.get(k).copied().unwrap_or("?"),
                fx(p.ret, 2),
                fx(p.dd_pct, 2),
                fx(p.calmar, 3),
                fx(p.bps, 2),
                p.lots,
                tail
            );
        }
    }
    s.push_str("\n## Cost-negative rows\n\n");
    let mut any = false;
    for r in rows {
        if let Some(p2) = r.pts.get(2) {
            if p2.ret < 0.0 {
                any = true;
                let _ = writeln!(
                    s,
                    "- {} X {} % {} (host {}): cost-negative at 2 ticks (return {} % at `mt` 2, {} % at `mt` 0)",
                    r.combo,
                    r.x,
                    r.tag,
                    r.host,
                    fx(p2.ret, 2),
                    fx(r.pts.first().map_or(f64::NAN, |p| p.ret), 2)
                );
            }
        }
    }
    if !any {
        s.push_str("none: every row has a return above 0 at `mt` 2.\n");
    }
    s
}

/// `retune ladder-mm-cost`: the files; the returned text is the one-line print.
pub fn cmd_cost(a: &CostArgs) -> Result<String> {
    std::fs::create_dir_all(&a.out)?;
    let rows = read_cost(a)?;
    std::fs::write(a.out.join("mm-cost.tsv"), cost_tsv(&rows))?;
    std::fs::write(a.out.join("mm-cost.md"), cost_md(&rows))?;
    let neg = rows
        .iter()
        .filter(|r| r.pts.get(2).is_some_and(|p| p.ret < 0.0))
        .count();
    Ok(format!(
        "ladder-mm-cost: {} rows, {} cost-negative at 2 ticks -> {}",
        rows.len(),
        neg,
        a.out.display()
    ))
}

#[cfg(test)]
#[path = "ladder_mm_cost_tests.rs"]
mod tests;
