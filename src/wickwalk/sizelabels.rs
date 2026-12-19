//! TK-1125 size levers (В-339): what READS the walk of the size-lever cells, in Rust (the Python label reader of the month run, `size_month_glue.py`, is gone).
//!
//! Owner: «всё в раст» · «ты тестил стоп торговлю, шортлист, стоп лист, снижение объёма, смена весов в сетках трейлов, зависимость объёма от натра, цель по достижению прибыли рискревард».
//! * `alpha-wick sizecounts --runs RUNS.tsv --cells CELLS.tsv --out DIR --pair HOST:CELL:NAME ...`: the observed counts of a lever cell (`size-null.csv`, `size-null-parts.csv` of `sizenull --draws 0`) READ from the files of the walk
//!   (`m.f64`, `rows.f64`, `size.tsv`, `cells.txt` of every run dir) instead of walking the host and the cell again in memory: the walk already holds every cell, the in-memory walk of a pair repeated it (308 s of the 445 s of the month run).
//!   The statistics and the count rule are `sizenull`'s own functions (`host_ref`, `part_stat`, `counts`, `write_block`), fed with the per-coin drawdown and money of the walk's files; the dd of a coin is `m.f64` column 2, its money the sum of `POS * net / 1e4`
//!   over the coin's rows of the cell in file order, as `selnull::cell_of` sums them. One call reads the files once for every `--pair`.
//! * `alpha-wick sizelabels --runs RUNS.tsv --cells CELLS.tsv --counts DIR --null-dir DIR --out DIR [--hosts H1,H2] [--ctrl ctrl-live]`: the label of every lever cell by the pre-registered rule (prereg § 11, the first that applies), from the counts
//!   (`DIR/<cell>/`, `DIR/<cell>-vs-ctrl/`), the nulls (`null-dir/<cell>/`, only a cell that ran one), `size.tsv` (exposure) of every run: `labels.csv`, `parts.csv`, `labels.md`.
//!   The thesis rule of § 6 is evaluated again per part from the printed rows (`size-null-parts.csv`) only to name WHICH condition failed; its count must equal `sizenull`'s own `k_cell` (a mismatch is printed in the row).
//! * `alpha-wick sizemult --runs RUNS.tsv`: the multiplier range per coin of every `-natrsz` cell and part, named when above 5 or below 0.2 (prereg § 10 item 4), on stdout.

use super::io::{read_cells, read_f64, read_fills, FillsFile};
use super::kernel::POS;
use super::num::{f64_from_usize, i64_from_f64, u32_from_f64, usize_from_f64};
use super::run::Causal;
use super::selnull::CoinWork;
use super::sizenull::{
    block, host_ref, kind_of, part_stat, write_block, PartResult, SizeParams, CARRIERS, MARGIN_PP,
    MONEY_KEEP,
};
use super::tables::{read_runs, UAI};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::time::Instant;

/// The family bar of the 18 trials (prereg § 7 / § 11) and the nominal bar.
const Q_BAR: f64 = 0.003;
const Q_NOMINAL: f64 = 0.05;
/// Columns of the walk's matrices.
const M_COLS: usize = 7;
const ROW_COLS: usize = 13;

// ---------------------------------------------------------------- counts read from the walk's files

/// One part of a walk read from its files: the coins in ascending id (the order of `selnull::resident`), their capital of the dd % and UAI flag, and per cell the dd $ and the money $ of every coin.
pub struct WalkPart {
    label: String,
    uai: Vec<bool>,
    cap_pct: Vec<f64>,
    cells: Vec<String>,
    dd: Vec<Vec<f64>>,
    money: Vec<Vec<f64>>,
    cut_stacks: HashMap<String, usize>,
}

/// The cell index and the coin slot of a matrix row.
fn slot(at: &HashMap<u32, usize>, c: f64, coin: f64, ncells: usize) -> Result<(usize, usize)> {
    let ci = usize_from_f64(c);
    let k = at
        .get(&u32_from_f64(coin))
        .copied()
        .ok_or_else(|| anyhow!("coin {coin} of the walk is not in the fills file"))?;
    if ci >= ncells {
        bail!("cell index {ci} of the walk, {ncells} cells in cells.txt");
    }
    Ok((ci, k))
}

/// A part of a walk from the fills file, the cell names and the two matrices (`m`: 7 columns, `rows`: 13).
pub fn walk_part(
    label: &str,
    ff: &FillsFile,
    names: &[String],
    m: &[Vec<f64>],
    rows: &[Vec<f64>],
    cut_stacks: HashMap<String, usize>,
) -> Result<WalkPart> {
    let mut cap_first: BTreeMap<u32, f64> = BTreeMap::new();
    for r in &ff.rows {
        cap_first.entry(r.coin).or_insert(r.cap);
    }
    let at: HashMap<u32, usize> = cap_first.keys().enumerate().map(|(i, &c)| (c, i)).collect();
    let uai: Vec<bool> = cap_first
        .keys()
        .map(|c| ff.syms.get(c).is_some_and(|s| s == UAI))
        .collect();
    let zero = vec![vec![0.0f64; cap_first.len()]; names.len()];
    let (mut dd, mut money) = (zero.clone(), zero);
    for r in m {
        let [c, coin, d, ..] = r.as_slice() else {
            continue; // `read_f64` hands over whole rows of 7 columns
        };
        let (ci, k) = slot(&at, *c, *coin, names.len())?;
        if let Some(v) = dd.get_mut(ci).and_then(|x| x.get_mut(k)) {
            *v = *d;
        }
    }
    for r in rows {
        let [c, coin, ..] = r.as_slice() else {
            continue; // `read_f64` hands over whole rows of 13 columns
        };
        let (ci, k) = slot(&at, *c, *coin, names.len())?;
        let net = r.get(9).copied().unwrap_or(0.0);
        if let Some(v) = money.get_mut(ci).and_then(|x| x.get_mut(k)) {
            *v += POS * net / 1e4;
        }
    }
    Ok(WalkPart {
        label: label.to_string(),
        uai,
        cap_pct: cap_first.values().copied().collect(),
        cells: names.to_vec(),
        dd,
        money,
        cut_stacks,
    })
}

/// The per-coin row of one cell.
fn cell_row<'a>(v: &'a [Vec<f64>], i: usize, label: &str) -> Result<&'a [f64]> {
    v.get(i)
        .map(Vec::as_slice)
        .ok_or_else(|| anyhow!("{label}: no row of cell {i}"))
}

/// The host and the lever cell of one part, as `sizenull` observes them (the statistics and the five largest coins of the host), from the walk's files.
pub(super) fn pair_part(wp: &WalkPart, host: &str, cell: &str) -> Result<PartResult> {
    let find = |n: &str| {
        wp.cells
            .iter()
            .position(|c| c == n)
            .ok_or_else(|| anyhow!("{}: cell {n} is not in cells.txt of the walk", wp.label))
    };
    let (hi, ci) = (find(host)?, find(cell)?);
    let (hdd, hmoney) = (
        cell_row(&wp.dd, hi, &wp.label)?,
        cell_row(&wp.money, hi, &wp.label)?,
    );
    let (cdd, cmoney) = (
        cell_row(&wp.dd, ci, &wp.label)?,
        cell_row(&wp.money, ci, &wp.label)?,
    );
    let works: Vec<CoinWork> = wp
        .uai
        .iter()
        .zip(&wp.cap_pct)
        .map(|(&uai, &cap_pct)| CoinWork {
            uai,
            cap_pct,
            preps: Vec::new(),
        })
        .collect();
    let h = host_ref(&works, hdd, hmoney);
    let observed = part_stat(&works, &h, hdd, cdd, cmoney);
    Ok(PartResult {
        label: wp.label.clone(),
        host: h,
        observed,
        draws: Vec::new(),
        cut_target: wp.cut_stacks.get(cell).copied().unwrap_or(0),
        cut_realised: Vec::new(),
        walk_s: 0.0,
        null_s: 0.0,
        rewalks: 0,
        n_coins: works.len(),
        n_cut_coins: 0,
        win_walks: 0,
        win_replays: 0,
        check: None,
    })
}

/// `size.tsv` of a run: the column `col` of every cell's row, as text.
fn read_size_col(path: &Path, col: &str) -> Result<HashMap<String, String>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines
        .next()
        .ok_or_else(|| anyhow!("{} is empty", path.display()))?
        .split('\t')
        .collect();
    let ic = head.iter().position(|h| *h == "cell").unwrap_or(0);
    let iv = head
        .iter()
        .position(|h| *h == col)
        .ok_or_else(|| anyhow!("{}: no column {col}", path.display()))?;
    let mut out = HashMap::new();
    for ln in lines.filter(|l| !l.is_empty()) {
        let f: Vec<&str> = ln.split('\t').collect();
        if let (Some(c), Some(v)) = (f.get(ic), f.get(iv)) {
            out.insert((*c).to_string(), (*v).to_string());
        }
    }
    Ok(out)
}

/// The run dir's cell names (`cells.txt`, one per line).
fn read_names(dir: &Path) -> Result<Vec<String>> {
    Ok(fs::read_to_string(dir.join("cells.txt"))
        .with_context(|| format!("read {}/cells.txt", dir.display()))?
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect())
}

/// `sizecounts`: the observed counts of every `HOST:CELL:NAME` pair, from the files of the walk of every run.
pub fn counts_run(runs: &Path, cells_path: &Path, out: &Path, pairs: &[String]) -> Result<()> {
    let t0 = Instant::now();
    let specs = read_runs(runs)?;
    let cells = read_cells(cells_path)?;
    let mut walks = Vec::with_capacity(specs.len());
    for s in &specs {
        let dir = Path::new(&s.dir);
        let ff = read_fills(Path::new(&s.fills))?;
        let cut: HashMap<String, usize> = read_size_col(&dir.join("size.tsv"), "cut_stacks")?
            .into_iter()
            .map(|(c, v)| {
                v.parse::<f64>()
                    .map(|x| (c, usize_from_f64(x)))
                    .map_err(|e| anyhow!("{}: cut_stacks {v:?}: {e}", s.label))
            })
            .collect::<Result<_>>()?;
        walks.push(walk_part(
            &s.label,
            &ff,
            &read_names(dir)?,
            &read_f64(&dir.join("m.f64"), M_COLS)?,
            &read_f64(&dir.join("rows.f64"), ROW_COLS)?,
            cut,
        )?);
    }
    let read_s = t0.elapsed().as_secs_f64();
    for pr in pairs {
        let f: Vec<&str> = pr.split(':').collect();
        let [host, cell, name] = f.as_slice() else {
            bail!("--pair {pr:?}: expected HOST:CELL:NAME");
        };
        let lever = cells
            .iter()
            .find(|c| c.name == *cell)
            .ok_or_else(|| anyhow!("cell {cell} is not in the cells file"))?;
        let kind = kind_of(lever)?;
        let parts = walks
            .iter()
            .map(|w| pair_part(w, host, cell))
            .collect::<Result<Vec<_>>>()?;
        let p = SizeParams {
            host: (*host).to_string(),
            cell: (*cell).to_string(),
            draws: 0,
            seed0: 7,
            threads: 1,
            causal: Causal {
                natr_k: None,
                cut_caps: None,
                exit_msgs: false,
            },
            natr_k_by_base: HashMap::new(),
            full: false,
            check_full: false,
        };
        let dir = out.join(name);
        fs::create_dir_all(&dir)?;
        let blk = block(&p, &parts);
        write_block(&dir, &p, kind, &parts, &blk)?;
        println!(
            "{{\"stage\":\"sizecounts\",\"host\":\"{host}\",\"cell\":\"{cell}\",\"name\":\"{name}\",\"parts\":{},\"k_cell\":{}}}",
            parts.len(),
            blk.ko
        );
    }
    println!(
        "{{\"stage\":\"sizecounts-all\",\"pairs\":{},\"read_s\":{read_s:.2},\"wall_s\":{:.2}}}",
        pairs.len(),
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}

// ---------------------------------------------------------------- the labels

/// One of the two rows of a part in `size-null-parts.csv` (host / cell): the printed values.
#[derive(Clone, Copy, Debug, Default)]
pub struct StatRow {
    pub dd_all: f64,
    pub dd_ex: f64,
    pub w5: f64,
    pub money: f64,
    pub low5: f64,
    pub low5_mat: f64,
}

/// The host and the cell of one part.
#[derive(Clone, Copy, Debug, Default)]
pub struct PartPair {
    pub host: StatRow,
    pub cell: StatRow,
}

/// The three conditions of § 6 for one part.
#[derive(Clone, Copy, Debug)]
pub struct Conds {
    pub dd: bool,
    pub money: bool,
    pub carriers: bool,
}

impl Conds {
    pub fn all(self) -> bool {
        self.dd && self.money && self.carriers
    }
}

/// The three conditions of one part from the printed host / cell rows; `mat`: every «lower» by at least `MARGIN_PP` (the material variant).
pub fn conds(host: &StatRow, cell: &StatRow, mat: bool) -> Conds {
    let lower = |h: f64, c: f64| if mat { h - c >= MARGIN_PP } else { c < h };
    let car = if mat { cell.low5_mat } else { cell.low5 };
    Conds {
        dd: lower(host.dd_all, cell.dd_all) && lower(host.dd_ex, cell.dd_ex),
        money: host.money > 0.0 && cell.money >= MONEY_KEEP * host.money,
        carriers: car >= f64_from_usize(CARRIERS) && lower(host.w5, cell.w5),
    }
}

/// The null's summary row of a cell (`size-null.csv` of a run with draws).
#[derive(Clone, Copy, Debug)]
pub struct NullSum {
    pub q_c: f64,
    pub q_c1: f64,
    pub q_mat: f64,
    pub n_ge: usize,
    pub draws: usize,
}

/// What the label counted.
#[derive(Clone, Debug, Default)]
pub struct Detail {
    pub k: usize,
    pub kmat: usize,
    pub n_dd: usize,
    pub n_c2: usize,
    pub n_c3: usize,
    pub r2: usize,
    pub r3: usize,
    pub money_fail_of_dd: usize,
    pub n_dd_money: usize,
    pub carry_fail: usize,
    pub mismatch: String,
}

/// The label of a cell (prereg § 11, the first that applies) and what it counted. `k_sizenull` is the text of `k_cell` of the counts' own summary, `bases` the base of every part (`r2`, `r3`), `expo` the exposure.
pub fn label_of(
    k_sizenull: &str,
    parts: &[PartPair],
    bases: &[String],
    expo: f64,
    null: Option<&NullSum>,
) -> (&'static str, Detail) {
    let per: Vec<(Conds, Conds)> = parts
        .iter()
        .map(|p| {
            (
                conds(&p.host, &p.cell, false),
                conds(&p.host, &p.cell, true),
            )
        })
        .collect();
    let count = |f: &dyn Fn(&(Conds, Conds)) -> bool| per.iter().filter(|x| f(x)).count();
    let k = count(&|x| x.0.all());
    let kmat = count(&|x| x.1.all());
    let n_dd = count(&|x| x.0.dd);
    let by_base = |b: &str| {
        per.iter()
            .zip(bases)
            .filter(|(x, base)| base.as_str() == b && x.0.all())
            .count()
    };
    let money_fail = count(&|x| x.0.dd && !x.0.money);
    let n_dd_money = count(&|x| x.0.dd && x.0.money);
    let carry_fail = count(&|x| x.0.dd && x.0.money && !x.0.carriers);
    let mut detail = Detail {
        k,
        kmat,
        n_dd,
        n_c2: count(&|x| x.0.money),
        n_c3: count(&|x| x.0.carriers),
        r2: by_base("r2"),
        r3: by_base("r3"),
        money_fail_of_dd: money_fail,
        n_dd_money,
        carry_fail,
        mismatch: String::new(),
    };
    if k_sizenull.trim().parse::<usize>().ok() != Some(k) {
        detail.mismatch = format!("sizenull k_cell {k_sizenull} vs glue {k}");
    }
    let q = null.map(|n| n.q_c);
    let label = if expo < 0.9 {
        "LESS-SIZE"
    } else if expo > 1.1 {
        "MORE-SIZE"
    } else if k >= 5
        && kmat >= 5
        && q.is_some_and(|q| q <= Q_BAR)
        && detail.r2 >= 2
        && detail.r3 >= 2
    {
        "SIGNAL-BY-COUNT"
    } else if k >= 5 && kmat >= 5 && q.is_some_and(|q| q > Q_BAR && q <= Q_NOMINAL) {
        "NULL-NOMINAL"
    } else if k >= 5 {
        "COUNT-ONLY"
    } else if n_dd >= 5 && money_fail >= 4 {
        "DD-BOUGHT-WITH-MONEY"
    } else if n_dd_money >= 5 && carry_fail >= 4 {
        "CARRIED-BY-FEW"
    } else if n_dd >= 5 {
        "MIXED"
    } else {
        "NO-DD-EFFECT"
    };
    (label, detail)
}

/// The text of `f64` as Python's `repr` prints it (shortest round trip; `1e-07`, `1e+16`).
pub fn py_repr(x: f64) -> String {
    if x.is_nan() {
        return "nan".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf" } else { "-inf" }.to_string();
    }
    let s = format!("{x:?}");
    match s.split_once('e') {
        None => s,
        Some((m, e)) => {
            let (sign, digits) = e.strip_prefix('-').map_or(('+', e), |d| ('-', d));
            format!("{m}e{sign}{digits:0>2}")
        }
    }
}

/// `{x:.prec}` as Python prints it (`nan` in lower case).
fn fx(x: f64, prec: usize) -> String {
    if x.is_nan() {
        "nan".to_string()
    } else {
        format!("{x:.prec$}")
    }
}

/// A CSV field as Python's `csv` module writes it (quoted only when it holds a comma, a quote or a line break).
fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn csv_line(fields: &[String]) -> String {
    let mut s = fields
        .iter()
        .map(|f| csv_field(f))
        .collect::<Vec<_>>()
        .join(",");
    s.push('\n');
    s
}

/// A comma separated file: the header and the rows as text.
fn read_table(path: &Path) -> Result<(Vec<String>, Vec<Vec<String>>)> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut lines = text.lines();
    let head: Vec<String> = lines
        .next()
        .ok_or_else(|| anyhow!("{} is empty", path.display()))?
        .split(',')
        .map(str::to_string)
        .collect();
    let rows = lines
        .filter(|l| !l.is_empty())
        .map(|l| l.split(',').map(str::to_string).collect())
        .collect();
    Ok((head, rows))
}

/// The first data row of a one-row summary, by column name.
fn read_summary(path: &Path) -> Result<HashMap<String, String>> {
    let (head, rows) = read_table(path)?;
    let row = rows
        .into_iter()
        .next()
        .ok_or_else(|| anyhow!("{} has no data row", path.display()))?;
    Ok(head.into_iter().zip(row).collect())
}

fn num(m: &HashMap<String, String>, k: &str, path: &Path) -> Result<f64> {
    m.get(k)
        .ok_or_else(|| anyhow!("{}: no column {k}", path.display()))?
        .parse::<f64>()
        .with_context(|| format!("{}: column {k}", path.display()))
}

/// `size-null-parts.csv` of a cell: the host and the cell row of every part, in the order of `labels`.
fn read_parts_csv(path: &Path, labels: &[String]) -> Result<Vec<PartPair>> {
    let (head, rows) = read_table(path)?;
    let col = |n: &str| {
        head.iter()
            .position(|h| h == n)
            .ok_or_else(|| anyhow!("{}: no column {n}", path.display()))
    };
    let (ip, id) = (col("part")?, col("draw")?);
    let names = [
        "dd_all",
        "dd_ex",
        "w5_ex",
        "money_ex_usd",
        "low5",
        "low5_mat",
    ];
    let idx = names.iter().map(|n| col(n)).collect::<Result<Vec<_>>>()?;
    let mut seen: HashMap<(String, bool), StatRow> = HashMap::new();
    for r in &rows {
        let (Some(part), Some(draw)) = (r.get(ip), r.get(id)) else {
            continue;
        };
        if draw != "host" && draw != "cell" {
            continue;
        }
        let v = idx
            .iter()
            .map(|&i| {
                r.get(i)
                    .ok_or_else(|| anyhow!("{}: short row", path.display()))
                    .and_then(|x| x.parse::<f64>().map_err(Into::into))
            })
            .collect::<Result<Vec<f64>>>()?;
        let [dd_all, dd_ex, w5, money, low5, low5_mat] = v.as_slice() else {
            bail!("{}: columns", path.display());
        };
        seen.insert(
            (part.clone(), draw == "host"),
            StatRow {
                dd_all: *dd_all,
                dd_ex: *dd_ex,
                w5: *w5,
                money: *money,
                low5: *low5,
                low5_mat: *low5_mat,
            },
        );
    }
    labels
        .iter()
        .map(|l| {
            let host = seen.get(&(l.clone(), true));
            let cell = seen.get(&(l.clone(), false));
            match (host, cell) {
                (Some(&host), Some(&cell)) => Ok(PartPair { host, cell }),
                _ => bail!("{}: part {l} has no host / cell rows", path.display()),
            }
        })
        .collect()
}

/// The host of a lever cell: the first host whose name followed by `-` starts the cell's name.
fn host_of<'a>(cell: &str, hosts: &'a [String]) -> Option<&'a str> {
    hosts
        .iter()
        .find(|h| cell.starts_with(&format!("{h}-")))
        .map(String::as_str)
}

/// Mean over the parts of cell / host of one statistic (the parts with a host value of 0 left out).
fn mean_ratio(parts: &[PartPair], pick: impl Fn(&StatRow) -> f64) -> f64 {
    let v: Vec<f64> = parts
        .iter()
        .filter(|p| pick(&p.host) != 0.0)
        .map(|p| pick(&p.cell) / pick(&p.host))
        .collect();
    if v.is_empty() {
        f64::NAN
    } else {
        v.iter().fold(0.0, |a, x| a + x) / f64_from_usize(v.len())
    }
}

/// The mean cell / host of dd all, dd ex, w5 and the range of money ex-UAI in %, as one text field.
fn ratios_of(parts: &[PartPair]) -> String {
    let mon: Vec<f64> = parts
        .iter()
        .filter(|p| p.host.money != 0.0)
        .map(|p| p.cell.money / p.host.money * 100.0)
        .collect();
    let lo = mon.iter().copied().reduce(f64::min).unwrap_or(f64::NAN);
    let hi = mon.iter().copied().reduce(f64::max).unwrap_or(f64::NAN);
    format!(
        "dd_all {}; dd_ex {}; w5 {}; money % {} - {}",
        fx(mean_ratio(parts, |r| r.dd_all), 3),
        fx(mean_ratio(parts, |r| r.dd_ex), 3),
        fx(mean_ratio(parts, |r| r.w5), 3),
        fx(lo, 1),
        fx(hi, 1)
    )
}

/// Mean over the parts of (dd all ratio) / (exposure ratio) and (money ratio) / (exposure ratio): the reading the LESS-SIZE / MORE-SIZE label asks for first.
fn per_unit_of(parts: &[PartPair], ex_per: &[f64]) -> String {
    let (mut dd, mut mo) = (Vec::new(), Vec::new());
    for (p, &e) in parts.iter().zip(ex_per) {
        let (h, c) = (&p.host, &p.cell);
        if e != 0.0 && h.dd_all != 0.0 && h.money != 0.0 {
            dd.push(c.dd_all / h.dd_all / e);
            mo.push(c.money / h.money / e);
        }
    }
    let mean = |v: &[f64]| {
        if v.is_empty() {
            f64::NAN
        } else {
            v.iter().fold(0.0, |a, x| a + x) / f64_from_usize(v.len())
        }
    };
    format!("dd {}; money {}", fx(mean(&dd), 3), fx(mean(&mo), 3))
}

/// The exposure of a cell against its host: over all the parts (sum of $-seconds), the smallest and the largest part, and every part.
fn exposure(ds: &[HashMap<String, f64>], cell: &str, host: &str) -> (f64, f64, f64, Vec<f64>) {
    let (mut tot_c, mut tot_h) = (0.0f64, 0.0f64);
    let mut per = Vec::with_capacity(ds.len());
    for d in ds {
        let c = d.get(cell).copied().unwrap_or(f64::NAN);
        let h = d.get(host).copied().unwrap_or(f64::NAN);
        tot_c += c;
        tot_h += h;
        per.push(if h != 0.0 { c / h } else { f64::NAN });
    }
    let lo = per.iter().copied().reduce(f64::min).unwrap_or(f64::NAN);
    let hi = per.iter().copied().reduce(f64::max).unwrap_or(f64::NAN);
    (
        if tot_h != 0.0 {
            tot_c / tot_h
        } else {
            f64::NAN
        },
        lo,
        hi,
        per,
    )
}

/// One row of `labels.csv`.
struct LabelRow {
    cell: String,
    host: String,
    label: &'static str,
    d: Detail,
    k_sizenull: usize,
    ratios: String,
    per_unit: String,
    k_vs_ctrl: Option<usize>,
    parts_counted: String,
    null: Option<NullSum>,
    exposure: f64,
    ex_lo: f64,
    ex_hi: f64,
}

/// Where the inputs of the labels are and where they go.
pub struct LabelArgs<'a> {
    pub runs: &'a Path,
    pub cells: &'a Path,
    pub counts: &'a Path,
    pub null_dir: &'a Path,
    pub out: &'a Path,
    pub hosts: &'a [String],
    pub ctrl: &'a str,
}

fn read_null_sum(path: &Path) -> Result<NullSum> {
    let s = read_summary(path)?;
    Ok(NullSum {
        q_c: num(&s, "q_c", path)?,
        q_c1: num(&s, "q_c_plus1", path)?,
        q_mat: num(&s, "q_c_mat", path)?,
        n_ge: usize_from_f64(num(&s, "n_draws_ge", path)?),
        draws: usize_from_f64(num(&s, "draws", path)?),
    })
}

/// `sizelabels`: `labels.csv`, `parts.csv`, `labels.md` of every lever cell.
pub fn labels_run(a: &LabelArgs) -> Result<()> {
    let specs = read_runs(a.runs)?;
    let labels: Vec<String> = specs.iter().map(|s| s.label.clone()).collect();
    let bases: Vec<String> = specs.iter().map(|s| s.base.clone()).collect();
    let ds: Vec<HashMap<String, f64>> = specs
        .iter()
        .map(|s| {
            read_size_col(&Path::new(&s.dir).join("size.tsv"), "dollar_seconds")?
                .into_iter()
                .map(|(c, v)| {
                    v.parse::<f64>()
                        .map(|x| (c, x))
                        .map_err(|e| anyhow!("{}: dollar_seconds {v:?}: {e}", s.label))
                })
                .collect::<Result<HashMap<_, _>>>()
        })
        .collect::<Result<_>>()?;
    let cells = read_cells(a.cells)?;
    let levers: Vec<(&str, &str)> = cells
        .iter()
        .filter_map(|c| host_of(&c.name, a.hosts).map(|h| (c.name.as_str(), h)))
        .collect();
    let (mut rows, mut detail_rows): (Vec<LabelRow>, Vec<String>) = (Vec::new(), Vec::new());
    let mut fam_sum = 0.0f64;
    let mut n_null = 0usize;
    for &(cell, host) in &levers {
        let cdir = a.counts.join(cell);
        let summ = read_summary(&cdir.join("size-null.csv"))?;
        let parts = read_parts_csv(&cdir.join("size-null-parts.csv"), &labels)?;
        let nullp = a.null_dir.join(cell).join("size-null.csv");
        let null = if nullp.exists() {
            let n = read_null_sum(&nullp)?;
            fam_sum += n.q_c;
            n_null += 1;
            Some(n)
        } else {
            None
        };
        for (l, p) in labels.iter().zip(&parts) {
            let c = conds(&p.host, &p.cell, false);
            let (h, v) = (&p.host, &p.cell);
            detail_rows.push(csv_line(&[
                cell.to_string(),
                host.to_string(),
                l.clone(),
                py_repr(h.dd_all),
                py_repr(v.dd_all),
                py_repr(h.dd_ex),
                py_repr(v.dd_ex),
                py_repr(h.w5),
                py_repr(v.w5),
                py_repr(h.money),
                py_repr(v.money),
                i64_from_f64(v.low5).to_string(),
                u8::from(c.dd).to_string(),
                u8::from(c.money).to_string(),
                u8::from(c.carriers).to_string(),
            ]));
        }
        let (ex, ex_lo, ex_hi, ex_per) = exposure(&ds, cell, host);
        let k_text = summ.get("k_cell").cloned().unwrap_or_default();
        let (label, d) = label_of(&k_text, &parts, &bases, ex, null.as_ref());
        let vs = if host == a.ctrl {
            None
        } else {
            let p2 = a
                .counts
                .join(format!("{cell}-vs-ctrl"))
                .join("size-null.csv");
            if p2.exists() {
                let s2 = read_summary(&p2)?;
                Some(usize_from_f64(num(&s2, "k_cell", &p2)?))
            } else {
                None
            }
        };
        rows.push(LabelRow {
            cell: cell.to_string(),
            host: host.to_string(),
            label,
            k_sizenull: usize_from_f64(
                k_text
                    .trim()
                    .parse::<f64>()
                    .with_context(|| format!("{cell}: k_cell {k_text:?}"))?,
            ),
            ratios: ratios_of(&parts),
            per_unit: per_unit_of(&parts, &ex_per),
            k_vs_ctrl: vs,
            parts_counted: summ.get("parts_counted").cloned().unwrap_or_default(),
            null,
            exposure: ex,
            ex_lo,
            ex_hi,
            d,
        });
    }
    fs::create_dir_all(a.out)?;
    let mut csv = csv_line(
        &[
            "cell",
            "host",
            "label",
            "k",
            "k_sizenull",
            "k_mat",
            "k_r2",
            "k_r3",
            "dd_lower",
            "money_ok",
            "carriers_ok",
            "ratios",
            "per_unit",
            "money_fail_in_dd",
            "carry_fail",
            "k_vs_ctrl",
            "parts_counted",
            "q_c",
            "q_c_plus1",
            "q_c_mat",
            "n_draws_ge",
            "draws",
            "exposure",
            "exposure_min",
            "exposure_max",
            "mismatch",
        ]
        .map(str::to_string),
    );
    let q5 = |r: &LabelRow, f: fn(&NullSum) -> f64| {
        r.null.as_ref().map_or(String::new(), |n| fx(f(n), 5))
    };
    for r in &rows {
        csv.push_str(&csv_line(&[
            r.cell.clone(),
            r.host.clone(),
            r.label.to_string(),
            r.d.k.to_string(),
            r.k_sizenull.to_string(),
            r.d.kmat.to_string(),
            r.d.r2.to_string(),
            r.d.r3.to_string(),
            r.d.n_dd.to_string(),
            r.d.n_c2.to_string(),
            r.d.n_c3.to_string(),
            r.ratios.clone(),
            r.per_unit.clone(),
            r.d.money_fail_of_dd.to_string(),
            r.d.carry_fail.to_string(),
            r.k_vs_ctrl.map_or(String::new(), |k| k.to_string()),
            r.parts_counted.clone(),
            q5(r, |n| n.q_c),
            q5(r, |n| n.q_c1),
            q5(r, |n| n.q_mat),
            r.null
                .as_ref()
                .map_or(String::new(), |n| n.n_ge.to_string()),
            r.null
                .as_ref()
                .map_or(String::new(), |n| n.draws.to_string()),
            fx(r.exposure, 4),
            fx(r.ex_lo, 4),
            fx(r.ex_hi, 4),
            r.d.mismatch.clone(),
        ]));
    }
    fs::write(a.out.join("labels.csv"), csv)?;
    let mut pcsv = csv_line(
        &[
            "cell",
            "host",
            "part",
            "host_dd_all",
            "cell_dd_all",
            "host_dd_ex",
            "cell_dd_ex",
            "host_w5",
            "cell_w5",
            "host_money",
            "cell_money",
            "carriers",
            "c1_dd_lower",
            "c2_money_ok",
            "c3_carriers_w5",
        ]
        .map(str::to_string),
    );
    for l in &detail_rows {
        pcsv.push_str(l);
    }
    fs::write(a.out.join("parts.csv"), pcsv)?;
    let mut md = String::from(
        "| cell | label | k / 8 | k material | r2 / r3 (of 4) | dd lower / money ok / carriers+w5 ok (of 8) | k vs ctrl-live (H1) | q_c | exposure (min - max per part) | mean cell / host | per unit of exposure (dd; money) |\n|---|---|---|---|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let q = q5(r, |n| n.q_c);
        writeln!(
            md,
            "| {} | {} | {} | {} | {} / {} | {} / {} / {} | {} | {} | {} ({} - {}) | {} | {} |",
            r.cell,
            r.label,
            r.d.k,
            r.d.kmat,
            r.d.r2,
            r.d.r3,
            r.d.n_dd,
            r.d.n_c2,
            r.d.n_c3,
            r.k_vs_ctrl.map_or(String::new(), |k| k.to_string()),
            if q.is_empty() { "not nulled" } else { &q },
            fx(r.exposure, 4),
            fx(r.ex_lo, 4),
            fx(r.ex_hi, 4),
            r.ratios,
            r.per_unit
        )?;
    }
    let nominal_bar = Q_NOMINAL / f64_from_usize(rows.len());
    md.push('\n');
    writeln!(
        md,
        "Cells {}; nulled {n_null}; family: Bonferroni bar 0.05 / {} = {} (the protocol bar {Q_BAR}); sum of q_c over the nulled cells {}; cells with k >= 5: {}; sizenull-vs-glue count mismatches: {}.",
        rows.len(),
        rows.len(),
        fx(nominal_bar, 5),
        fx(fam_sum, 5),
        rows.iter().filter(|r| r.d.k >= 5).count(),
        rows.iter().filter(|r| !r.d.mismatch.is_empty()).count()
    )?;
    fs::write(a.out.join("labels.md"), &md)?;
    print!("{md}");
    Ok(())
}

// ---------------------------------------------------------------- the multipliers

/// `sizemult`: the (part, cell, coin) rows of a `-natrsz` cell with a multiplier above 5 or below 0.2 (prereg § 10 item 4), as the text printed.
pub fn mult_text(runs: &Path) -> Result<String> {
    let mut out: Vec<String> = Vec::new();
    for s in read_runs(runs)? {
        let ff = read_fills(Path::new(&s.fills))?;
        let path = Path::new(&s.dir).join("size-coin.tsv");
        let text = fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
        let mut lines = text.lines();
        let head: Vec<&str> = lines
            .next()
            .ok_or_else(|| anyhow!("{} is empty", path.display()))?
            .split('\t')
            .collect();
        let col = |n: &str| {
            head.iter()
                .position(|h| *h == n)
                .ok_or_else(|| anyhow!("{}: no column {n}", path.display()))
        };
        let (ic, ico, ifl) = (col("cell")?, col("coin")?, col("fills")?);
        let (imin, imax, imean) = (col("min_size")?, col("max_size")?, col("mean_size")?);
        for ln in lines.filter(|l| !l.is_empty()) {
            let f: Vec<&str> = ln.split('\t').collect();
            let get = |i: usize| {
                f.get(i)
                    .copied()
                    .ok_or_else(|| anyhow!("{}: short row", path.display()))
            };
            let cell = get(ic)?;
            if !cell.ends_with("-natrsz") {
                continue;
            }
            let fills: f64 = get(ifl)?.parse()?;
            if fills <= 0.0 {
                continue;
            }
            let (lo, hi, mean): (f64, f64, f64) = (
                get(imin)?.parse()?,
                get(imax)?.parse()?,
                get(imean)?.parse()?,
            );
            if hi > 5.0 || lo < 0.2 {
                let coin = u32_from_f64(get(ico)?.parse()?);
                let sym = ff.syms.get(&coin).map_or("?", String::as_str);
                out.push(format!(
                    "   {} {cell} {sym} {} {} {}",
                    s.label,
                    py_repr(lo),
                    py_repr(hi),
                    py_repr(mean)
                ));
            }
        }
    }
    let mut text = format!(
        "multipliers: {} (part, cell, coin) rows with a multiplier above 5 or below 0.2\n",
        out.len()
    );
    for l in &out {
        text.push_str(l);
        text.push('\n');
    }
    Ok(text)
}
