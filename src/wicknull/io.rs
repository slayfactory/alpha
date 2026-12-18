//! The flat input and output of the nulls (no npz reader: the glue `tools/p42/tk1125/wick_null_export.py` writes the same flat files the walker writes).
//!
//! Input, two ways to the same [`Run`]:
//! * `--in DIR` (`read_nullin`): `fills.f64` (little-endian `f64`, 11 columns: cell, coin, t_in, t_out, net_bps, mfe_bps, mae_bps, sd, how, D, cut), `m.f64` (the walker's 7 columns: cell, coin, dd_mtm_usd, dd_real_usd, float_min_usd, n_marks, n_fills),
//!   `cells.txt` (the names, one per line, the cell index = the line), `coins.tsv` (`coin sym capital cap_src`: the coin's id, its symbol, its ONE capital in $);
//! * `--walk DIR --fills F.tsv` (`read_walk`): the output of `alpha-wick walk` (`rows.f64` 13 columns: cell, coin, D, src, ie, exit index, t_out, p_out, how, net_bps, mfe_bps, mae_bps, cut; `m.f64`; `cells.txt`) joined with the walker's input
//!   `F.tsv` (the entry time `t_in`, the side `sd`, the symbol and the capital `cap` of the stored fill with the same `coin D src ie`).
//!
//! A fill counts in the month by its UTC entry date, `MS0 <= t_in < MS1` (the Python frame's filter); the rows keep the stored order (the stable sorts of the Python pass depend on it).
//! Jobs file (`--jobs`): `phase cell ref excl qkind qcell modes` per line (tab separated, a header line), see `run.rs`.

use super::metrics::Fill;
use super::nullstat::{CoinTable, Mode};
use super::{MS0, MS1};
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
}

impl Run {
    pub fn cell_index(&self, name: &str) -> Result<usize> {
        self.cells
            .iter()
            .position(|c| c == name)
            .ok_or_else(|| anyhow!("no cell {name:?} in the run"))
    }

    fn new(cells: Vec<String>, coins: CoinTable) -> Run {
        let n = cells.len();
        Run {
            cells,
            fills: vec![Vec::new(); n],
            mtm: vec![HashMap::new(); n],
            coins,
        }
    }

    /// Append the cells `take` (indices into `other.cells`) of another run as `prefix + name`.
    /// The coins are matched by symbol: a symbol this run does not know is added with its capital, a known one must have the same capital (the nulls use ONE capital per coin).
    pub fn absorb(&mut self, other: &Run, take: &[usize], prefix: &str) -> Result<()> {
        let mut by_sym: HashMap<String, u32> = HashMap::new();
        for (i, s) in self.coins.sym.iter().enumerate() {
            if !s.is_empty() {
                by_sym.insert(s.clone(), i as u32);
            }
        }
        let mut map: HashMap<u32, u32> = HashMap::new();
        for (oid, sym) in other.coins.sym.iter().enumerate() {
            if sym.is_empty() {
                continue;
            }
            let cap = other.coins.cap[oid];
            let nid = if let Some(&i) = by_sym.get(sym) {
                if self.coins.cap[i as usize] != cap {
                    bail!(
                        "coin {sym}: capital {cap} in the run to add, {} in this run",
                        self.coins.cap[i as usize]
                    );
                }
                i
            } else {
                let i = self.coins.sym.len() as u32;
                self.coins.sym.push(sym.clone());
                self.coins.cap.push(cap);
                by_sym.insert(sym.clone(), i);
                i
            };
            map.insert(oid as u32, nid);
        }
        let remap = |c: u32| {
            map.get(&c)
                .copied()
                .ok_or_else(|| anyhow!("coin id {c} has no symbol in the run to add"))
        };
        for &c in take {
            if c >= other.cells.len() {
                bail!("cell index {c} outside the run to add");
            }
            let name = format!("{prefix}{}", other.cells[c]);
            if self.cells.contains(&name) {
                bail!("cell {name:?} is already in the run");
            }
            let mut f = other.fills[c].clone();
            for x in &mut f {
                x.coin = remap(x.coin)?;
            }
            let mut m = HashMap::new();
            for (k, v) in &other.mtm[c] {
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
pub fn read_walks(manifest: &Path) -> Result<Run> {
    let t = fs::read_to_string(manifest).with_context(|| format!("read {}", manifest.display()))?;
    let mut run = Run::new(
        Vec::new(),
        CoinTable {
            sym: Vec::new(),
            cap: Vec::new(),
        },
    );
    for (n, ln) in t.lines().enumerate() {
        if ln.is_empty() || ln.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = ln.split('\t').collect();
        if f.len() != 3 {
            bail!(
                "{} line {}: need prefix, walk dir, fills tsv",
                manifest.display(),
                n + 1
            );
        }
        let w = read_walk(Path::new(f[1]), Path::new(f[2]))?;
        let all: Vec<usize> = (0..w.cells.len()).collect();
        run.absorb(&w, &all, f[0])?;
    }
    Ok(run)
}

/// `--extra DIR --extra-cells a,b`: the named cells of a `--in` directory (the stored references `ph<P>|ref` of P5b) join a walk run, coins matched by symbol.
pub fn add_extra(run: &mut Run, dir: &Path, names: &str) -> Result<()> {
    let x = read_nullin(dir)?;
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
        .map(|c| f64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]))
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
        t.sym[*id as usize] = sym.clone();
        t.cap[*id as usize] = *cap;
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
        if f.len() < 3 {
            bail!("coins row {}: need coin, sym, capital", n + 1);
        }
        rows.push((
            pf(f[0], "coin")? as u32,
            f[1].to_string(),
            pf(f[2], "capital")?,
        ));
    }
    Ok(table_with(&rows))
}

fn in_month(t_in: f64) -> bool {
    (MS0..MS1).contains(&t_in)
}

fn read_m(run: &mut Run, path: &Path) -> Result<()> {
    let m = read_f64_matrix(path, 7)?;
    for r in m.chunks_exact(7) {
        let cell = r[0] as usize;
        if cell >= run.cells.len() {
            bail!("m.f64: cell index {cell} outside cells.txt");
        }
        run.mtm[cell].insert(r[1] as u32, [r[2], r[3], r[4]]);
    }
    Ok(())
}

pub fn read_nullin(dir: &Path) -> Result<Run> {
    let coins = read_coins(&dir.join("coins.tsv"))?;
    let cells = read_cells(&dir.join("cells.txt"))?;
    let mut run = Run::new(cells, coins);
    let f = read_f64_matrix(&dir.join("fills.f64"), 11)?;
    for r in f.chunks_exact(11) {
        let cell = r[0] as usize;
        if cell >= run.cells.len() {
            bail!("fills.f64: cell index {cell} outside cells.txt");
        }
        if !in_month(r[2]) {
            continue;
        }
        run.fills[cell].push(Fill {
            coin: r[1] as u32,
            t_in: r[2],
            t_out: r[3],
            net: r[4],
            mfe: r[5],
            mae: r[6],
            sd: r[7],
            how: r[8],
            d: r[9],
            cut: r[10],
        });
    }
    read_m(&mut run, &dir.join("m.f64"))?;
    Ok(run)
}

type FillKey = (u32, u64, u64, u64);

pub fn read_walk(dir: &Path, fills_tsv: &Path) -> Result<Run> {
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
        let coin = pf(f[ic], "coin")? as u32;
        let cap = pf(f[icap], "cap")?;
        coin_rows.insert(coin, (f[isym].to_string(), cap));
        join.insert(
            (
                coin,
                pf(f[id], "D")?.to_bits(),
                pf(f[is], "src")?.to_bits(),
                pf(f[ie], "ie")?.to_bits(),
            ),
            (pf(f[it], "t_in")?, pf(f[isd], "sd")?),
        );
    }
    let rows: Vec<(u32, String, f64)> = coin_rows.into_iter().map(|(k, v)| (k, v.0, v.1)).collect();
    let cells = read_cells(&dir.join("cells.txt"))?;
    let mut run = Run::new(cells, table_with(&rows));
    let w = read_f64_matrix(&dir.join("rows.f64"), 13)?;
    for r in w.chunks_exact(13) {
        let cell = r[0] as usize;
        if cell >= run.cells.len() {
            bail!("rows.f64: cell index {cell} outside cells.txt");
        }
        let coin = r[1] as u32;
        let &(t_in, sd) = join
            .get(&(coin, r[2].to_bits(), r[3].to_bits(), r[4].to_bits()))
            .ok_or_else(|| {
                anyhow!(
                    "walked fill (coin {coin}, D {}, src {}, ie {}) is not in the fills file",
                    r[2],
                    r[3],
                    r[4]
                )
            })?;
        if !in_month(t_in) {
            continue;
        }
        run.fills[cell].push(Fill {
            coin,
            t_in,
            t_out: r[6],
            net: r[9],
            mfe: r[10],
            mae: r[11],
            sd,
            how: r[8],
            d: r[2],
            cut: r[12],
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
        if f.len() != 7 {
            bail!(
                "jobs line {}: need phase cell ref excl qkind qcell modes",
                n + 1
            );
        }
        let modes = f[6]
            .split(',')
            .map(|m| match m {
                "episode" => Ok(Mode::Episode),
                "fill" => Ok(Mode::Fill),
                x => Err(anyhow!("jobs line {}: unknown mode {x:?}", n + 1)),
            })
            .collect::<Result<Vec<_>>>()?;
        if !matches!(f[4], "share" | "share-guard" | "money") {
            bail!("jobs line {}: unknown qkind {:?}", n + 1, f[4]);
        }
        out.push(JobSpec {
            phase: f[0].to_string(),
            cell: f[1].to_string(),
            reference: f[2].to_string(),
            excl: f[3].to_string(),
            qkind: f[4].to_string(),
            qcell: f[5].to_string(),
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
