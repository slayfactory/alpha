//! The flat input and output of the nulls (no npz reader: the glue `tools/p42/tk1125/wick_null_export.py` writes the same flat files the walker writes).
//!
//! Input, two ways to the same [`Run`]:
//! * `--in DIR` (`read_nullin`): `fills.f64` (little-endian `f64`, 11 columns: cell, coin, t_in, t_out, net_bps, mfe_bps, mae_bps, sd, how, D, cut), `m.f64` (the walker's 7 columns: cell, coin, dd_mtm_usd, dd_real_usd, float_min_usd, n_marks, n_fills),
//!   `cells.txt` (the names, one per line, the cell index = the line), `coins.tsv` (`coin sym capital cap_src`: the coin's id, its symbol, its ONE capital in $);
//! * `--walk DIR --fills F.tsv` (`read_walk`): the output of `alpha-wick walk` (`rows.f64` 13 columns: cell, coin, D, src, ie, exit index, t_out, p_out, how, net_bps, mfe_bps, mae_bps, cut; `m.f64`; `cells.txt`) joined with the walker's input
//!   `F.tsv` (the entry time `t_in`, the side `sd`, the symbol and the capital `cap` of the stored fill with the same `coin D src ie`).
//!
//! A fill counts in the month (`--month`, `Run::month`) by its UTC entry date, `ms0 <= t_in < ms1` (the Python frame's filter); the rows keep the stored order (the stable sorts of the Python pass depend on it).
//! Jobs file (`--jobs`): `phase cell ref excl qkind qcell modes` per line (tab separated, a header line), see `run.rs`.

use super::metrics::Fill;
use super::nullstat::{CoinTable, Mode};
use super::Month;
use crate::wickwalk::num::{u32_from_f64, usize_from_f64};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::Path;

/// One walk or run: the cells, their month fills (the stored order) and the per-coin marks of each cell.
pub struct Run {
    pub cells: Vec<String>,
    pub fills: Vec<Vec<Fill>>,
    /// per cell: coin id -> (dd_mtm_usd, dd_real_usd, float_min_usd)
    pub mtm: Vec<HashMap<u32, [f64; 3]>>,
    pub coins: CoinTable,
    /// the month whose fills the run holds (`--month`)
    pub month: Month,
}

impl Run {
    pub fn cell_index(&self, name: &str) -> Result<usize> {
        self.cells
            .iter()
            .position(|c| c == name)
            .ok_or_else(|| anyhow!("no cell {name:?} in the run"))
    }

    fn new(cells: Vec<String>, coins: CoinTable, month: Month) -> Run {
        let n = cells.len();
        Run {
            cells,
            fills: vec![Vec::new(); n],
            mtm: vec![HashMap::new(); n],
            coins,
            month,
        }
    }

    /// Append the cells `take` (indices into `other.cells`) of another run as `prefix + name`.
    /// The coins are matched by symbol: a symbol this run does not know is added with its capital, a known one must have the same capital (the nulls use ONE capital per coin).
    pub fn absorb(&mut self, other: &Run, take: &[usize], prefix: &str) -> Result<()> {
        if self.month != other.month {
            bail!("the runs hold different months");
        }
        let mut by_sym: HashMap<String, u32> = HashMap::new();
        for (i, s) in self.coins.sym.iter().enumerate() {
            if !s.is_empty() {
                by_sym.insert(s.clone(), u32::try_from(i).unwrap_or(u32::MAX));
            }
        }
        let mut map: HashMap<u32, u32> = HashMap::new();
        for (oid, sym) in other.coins.sym.iter().enumerate() {
            if sym.is_empty() {
                continue;
            }
            let Some(&cap) = other.coins.cap.get(oid) else {
                continue;
            };
            let nid = if let Some(&i) = by_sym.get(sym) {
                let own = self.coins.cap.get(i as usize).copied().unwrap_or(f64::NAN);
                if own != cap {
                    bail!("coin {sym}: capital {cap} in the run to add, {own} in this run");
                }
                i
            } else {
                let i = u32::try_from(self.coins.sym.len()).unwrap_or(u32::MAX);
                self.coins.sym.push(sym.clone());
                self.coins.cap.push(cap);
                by_sym.insert(sym.clone(), i);
                i
            };
            map.insert(u32::try_from(oid).unwrap_or(u32::MAX), nid);
        }
        let remap = |c: u32| {
            map.get(&c)
                .copied()
                .ok_or_else(|| anyhow!("coin id {c} has no symbol in the run to add"))
        };
        for &c in take {
            let Some(oname) = other.cells.get(c) else {
                bail!("cell index {c} outside the run to add");
            };
            let name = format!("{prefix}{oname}");
            if self.cells.contains(&name) {
                bail!("cell {name:?} is already in the run");
            }
            let mut f = other.fills.get(c).cloned().unwrap_or_default();
            for x in &mut f {
                x.coin = remap(x.coin)?;
            }
            let mut m = HashMap::new();
            for (k, v) in other.mtm.get(c).into_iter().flatten() {
                m.insert(remap(*k)?, *v);
            }
            self.cells.push(name);
            self.fills.push(f);
            self.mtm.push(m);
        }
        Ok(())
    }
}

/// `--walks MANIFEST`: one walker output per line, `prefix<TAB>walk dir<TAB>fills tsv` (blank lines and `#` lines skipped); every cell of a walk enters the run as `prefix + cell`,
/// so the 8 base-phases of one table are one resident run and one null pass.
pub fn read_walks(manifest: &Path, month: Month) -> Result<Run> {
    let t = fs::read_to_string(manifest).with_context(|| format!("read {}", manifest.display()))?;
    let mut run = Run::new(
        Vec::new(),
        CoinTable {
            sym: Vec::new(),
            cap: Vec::new(),
        },
        month,
    );
    for (n, ln) in t.lines().enumerate() {
        if ln.is_empty() || ln.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = ln.split('\t').collect();
        let [prefix, walk_dir, fills_tsv] = f.as_slice() else {
            bail!(
                "{} line {}: need prefix, walk dir, fills tsv",
                manifest.display(),
                n + 1
            );
        };
        let w = read_walk(Path::new(walk_dir), Path::new(fills_tsv), month)?;
        let all: Vec<usize> = (0..w.cells.len()).collect();
        run.absorb(&w, &all, prefix)?;
    }
    Ok(run)
}

/// `--extra DIR --extra-cells a,b`: the named cells of a `--in` directory (the stored references `ph<P>|ref` of P5b) join a walk run, coins matched by symbol.
pub fn add_extra(run: &mut Run, dir: &Path, names: &str) -> Result<()> {
    let x = read_nullin(dir, run.month)?;
    let take = names
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|n| x.cell_index(n))
        .collect::<Result<Vec<usize>>>()?;
    run.absorb(&x, &take, "")
}

pub fn read_f64_matrix(path: &Path, ncol: usize) -> Result<Vec<f64>> {
    let b = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    if b.len() % (8 * ncol) != 0 {
        bail!(
            "{}: {} bytes is not a whole number of {}-column rows",
            path.display(),
            b.len(),
            ncol
        );
    }
    Ok(b.chunks_exact(8)
        .map(|c| f64::from_le_bytes(c.try_into().unwrap_or([0; 8])))
        .collect())
}

pub fn read_cells(path: &Path) -> Result<Vec<String>> {
    let t = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    Ok(t.lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect())
}

fn pf(s: &str, what: &str) -> Result<f64> {
    s.parse::<f64>()
        .with_context(|| format!("float {what}: {s:?}"))
}

fn table_with(coin_rows: &[(u32, String, f64)]) -> CoinTable {
    let n = coin_rows
        .iter()
        .map(|r| r.0 as usize + 1)
        .max()
        .unwrap_or(0);
    let mut t = CoinTable {
        sym: vec![String::new(); n],
        cap: vec![0.0; n],
    };
    for (id, sym, cap) in coin_rows {
        let i = *id as usize;
        if let (Some(s), Some(c)) = (t.sym.get_mut(i), t.cap.get_mut(i)) {
            *s = sym.clone();
            *c = *cap;
        }
    }
    t
}

fn read_coins(path: &Path) -> Result<CoinTable> {
    let t = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut rows = Vec::new();
    for (n, ln) in t.lines().enumerate() {
        if n == 0 || ln.is_empty() {
            continue;
        }
        let f: Vec<&str> = ln.split('\t').collect();
        let [coin, sym, capital, ..] = f.as_slice() else {
            bail!("coins row {}: need coin, sym, capital", n + 1);
        };
        rows.push((
            u32_from_f64(pf(coin, "coin")?),
            (*sym).to_string(),
            pf(capital, "capital")?,
        ));
    }
    Ok(table_with(&rows))
}

fn in_month(t_in: f64, month: Month) -> bool {
    (month.ms0_f()..month.ms1_f()).contains(&t_in)
}

fn read_m(run: &mut Run, path: &Path) -> Result<()> {
    let m = read_f64_matrix(path, 7)?;
    for r in m.chunks_exact(7) {
        let [cell, coin, dd_mtm, dd_real, float_min, _, _] = r else {
            continue; // `chunks_exact(7)`
        };
        let cell = usize_from_f64(*cell);
        let Some(h) = run.mtm.get_mut(cell) else {
            bail!("m.f64: cell index {cell} outside cells.txt");
        };
        h.insert(u32_from_f64(*coin), [*dd_mtm, *dd_real, *float_min]);
    }
    Ok(())
}

pub fn read_nullin(dir: &Path, month: Month) -> Result<Run> {
    let coins = read_coins(&dir.join("coins.tsv"))?;
    let cells = read_cells(&dir.join("cells.txt"))?;
    let mut run = Run::new(cells, coins, month);
    let f = read_f64_matrix(&dir.join("fills.f64"), 11)?;
    for r in f.chunks_exact(11) {
        let [cell, coin, t_in, t_out, net, mfe, mae, sd, how, d, cut] = r else {
            continue; // `chunks_exact(11)`
        };
        let cell = usize_from_f64(*cell);
        let Some(cell_fills) = run.fills.get_mut(cell) else {
            bail!("fills.f64: cell index {cell} outside cells.txt");
        };
        if !in_month(*t_in, month) {
            continue;
        }
        cell_fills.push(Fill {
            coin: u32_from_f64(*coin),
            t_in: *t_in,
            t_out: *t_out,
            net: *net,
            mfe: *mfe,
            mae: *mae,
            sd: *sd,
            how: *how,
            d: *d,
            cut: *cut,
        });
    }
    read_m(&mut run, &dir.join("m.f64"))?;
    Ok(run)
}

type FillKey = (u32, u64, u64, u64);

pub fn read_walk(dir: &Path, fills_tsv: &Path, month: Month) -> Result<Run> {
    let text =
        fs::read_to_string(fills_tsv).with_context(|| format!("read {}", fills_tsv.display()))?;
    let mut lines = text.lines();
    let first = lines.next().ok_or_else(|| anyhow!("empty fills file"))?;
    if !first.starts_with("#meta") {
        bail!("fills file: line 1 must start with #meta");
    }
    let cols: Vec<&str> = lines
        .next()
        .ok_or_else(|| anyhow!("fills file has no column line"))?
        .split('\t')
        .collect();
    let ix = |n: &str| {
        cols.iter()
            .position(|c| *c == n)
            .ok_or_else(|| anyhow!("fills file has no column {n}"))
    };
    let (ic, isym, id, is, ie, it, isd, icap) = (
        ix("coin")?,
        ix("sym")?,
        ix("D")?,
        ix("src")?,
        ix("ie")?,
        ix("t_in")?,
        ix("sd")?,
        ix("cap")?,
    );
    let mut join: HashMap<FillKey, (f64, f64)> = HashMap::new();
    let mut coin_rows: HashMap<u32, (String, f64)> = HashMap::new();
    for ln in lines {
        if ln.is_empty() {
            continue;
        }
        let f: Vec<&str> = ln.split('\t').collect();
        if f.len() != cols.len() {
            bail!("fills row has {} fields, expected {}", f.len(), cols.len());
        }
        let fld = |i: usize| {
            f.get(i)
                .copied()
                .ok_or_else(|| anyhow!("fills row has no field {i}"))
        };
        let coin = u32_from_f64(pf(fld(ic)?, "coin")?);
        let cap = pf(fld(icap)?, "cap")?;
        coin_rows.insert(coin, (fld(isym)?.to_string(), cap));
        join.insert(
            (
                coin,
                pf(fld(id)?, "D")?.to_bits(),
                pf(fld(is)?, "src")?.to_bits(),
                pf(fld(ie)?, "ie")?.to_bits(),
            ),
            (pf(fld(it)?, "t_in")?, pf(fld(isd)?, "sd")?),
        );
    }
    let rows: Vec<(u32, String, f64)> = coin_rows.into_iter().map(|(k, v)| (k, v.0, v.1)).collect();
    let cells = read_cells(&dir.join("cells.txt"))?;
    let mut run = Run::new(cells, table_with(&rows), month);
    let w = read_f64_matrix(&dir.join("rows.f64"), 13)?;
    for r in w.chunks_exact(13) {
        let [cell, coin, dday, src, ie_abs, _, t_out, _, how, net, mfe, mae, cut] = r else {
            continue; // `chunks_exact(13)`
        };
        let cell = usize_from_f64(*cell);
        let Some(cell_fills) = run.fills.get_mut(cell) else {
            bail!("rows.f64: cell index {cell} outside cells.txt");
        };
        let coin = u32_from_f64(*coin);
        let &(t_in, sd) = join
            .get(&(coin, dday.to_bits(), src.to_bits(), ie_abs.to_bits()))
            .ok_or_else(|| {
                anyhow!(
                    "walked fill (coin {coin}, D {dday}, src {src}, ie {ie_abs}) is not in the fills file"
                )
            })?;
        if !in_month(t_in, month) {
            continue;
        }
        cell_fills.push(Fill {
            coin,
            t_in,
            t_out: *t_out,
            net: *net,
            mfe: *mfe,
            mae: *mae,
            sd,
            how: *how,
            d: *dday,
            cut: *cut,
        });
    }
    read_m(&mut run, &dir.join("m.f64"))?;
    Ok(run)
}

/// One line of the jobs file.
#[derive(Clone, Debug)]
pub struct JobSpec {
    pub phase: String,
    pub cell: String,
    pub reference: String,
    /// a symbol, `-` (none left out) or `@worst` (the coin with the largest realised drawdown % of the reference cell)
    pub excl: String,
    /// `share` (q = 1 - fills / reference fills), `share-guard` (the same, no null when q <= 1e-12 or no fills: P7b / P9), `money` (q matched on the ex-excluded money of the reference)
    pub qkind: String,
    /// the cell whose fill count sets the share q (P5b: the base's `ctrl-live` for every cell of the stack); `-` = the observed cell
    pub qcell: String,
    pub modes: Vec<Mode>,
}

pub fn read_jobs(path: &Path) -> Result<Vec<JobSpec>> {
    let t = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut out = Vec::new();
    for (n, ln) in t.lines().enumerate() {
        if n == 0 || ln.is_empty() {
            continue;
        }
        let f: Vec<&str> = ln.split('\t').collect();
        let [phase, cell, reference, excl, qkind, qcell, modes] = f.as_slice() else {
            bail!(
                "jobs line {}: need phase cell ref excl qkind qcell modes",
                n + 1
            );
        };
        let modes = modes
            .split(',')
            .map(|m| match m {
                "episode" => Ok(Mode::Episode),
                "fill" => Ok(Mode::Fill),
                x => Err(anyhow!("jobs line {}: unknown mode {x:?}", n + 1)),
            })
            .collect::<Result<Vec<_>>>()?;
        if !matches!(*qkind, "share" | "share-guard" | "money") {
            bail!("jobs line {}: unknown qkind {:?}", n + 1, qkind);
        }
        out.push(JobSpec {
            phase: (*phase).to_string(),
            cell: (*cell).to_string(),
            reference: (*reference).to_string(),
            excl: (*excl).to_string(),
            qkind: (*qkind).to_string(),
            qcell: (*qcell).to_string(),
            modes,
        });
    }
    Ok(out)
}

/// A float as the shortest string that reads back to the same double (NaN as `NaN`).
pub fn ff(x: f64) -> String {
    format!("{x}")
}

pub fn write_tsv(path: &Path, header: &[&str], rows: &[Vec<String>]) -> Result<()> {
    let mut w = std::io::BufWriter::new(
        fs::File::create(path).with_context(|| format!("create {}", path.display()))?,
    );
    writeln!(w, "{}", header.join("\t"))?;
    for r in rows {
        if r.len() != header.len() {
            bail!(
                "row of {} fields under a header of {}",
                r.len(),
                header.len()
            );
        }
        writeln!(w, "{}", r.join("\t"))?;
    }
    w.flush()?;
    Ok(())
}
