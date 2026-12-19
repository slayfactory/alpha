//! TK-1125 per-coin protocol v6 (PS-1423, L-1021), the run: inputs of the walks and the per-coin records (Rust, rule В-339).
//!
//! Owner words: «задача стояла такая что каждая монета индивидуальна» · «Центр, как сейчас».
//! * `capfile`: the gate cap rewrite (§ 6.2 F3 / G2): the `cap` column of a fills file is replaced by the coin's capital of its LATEST fit month with a capital; the gates read R = 1 % of it;
//! * `kx`: the NATR size constant of a coin, `K_x = N_x / sum(1 / natf)` over the coin's own fit-month fills of the base (§ 6.1 N1);
//! * `records`: per part, coin and option: the observed dd and net of S and of the option (the stored walks), the affected fills (§ 6.3, n_aff), and the leave-one-fill-out gain range (§ 6.3, § 6.7 (d)):
//!   the single affected fill is removed from S and from the option by a coin re-walk (the walker's own code, `selnull::thinned`), so the range is exact; for a gate the option already lacks the fill.

use super::agg::{read_f64, M_COLS, ROW_COLS};
use super::cache;
use super::io::{read_cells, read_fills, Cell};
use super::kernel::{P_OFFD, P_SCUTR};
use super::mtm::series_dd_sparse;
use super::num::{i64_from_f64, u32_from_f64, usize_from_f64};
use super::run::{read_cut_caps, walk_coin_ext, walk_window, Prep, WalkExt, WinWalk};
use super::selnull::{cell_of, par_map, resident, thinned, CoinWork, Resident};
use super::sizeinputs::read_b_capitals;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

/// The base S of the protocol (§ 0).
pub const S_CELL: &str = "stk-rgk0.25-offw";
/// The NATR size cell (N1 is walked on it with the coin's own K).
pub const NS_CELL: &str = "stk-rgk0.25-offw-natrsz";
/// Position size, $.
const POS: f64 = 500.0;

/// The 17 options, in the grid order of § 6.1 (index 0 is S itself): the walker cell that holds each one.
pub const OPTIONS: [&str; 17] = [
    "L1",
    "L2",
    "L3",
    "L4",
    "D1",
    "D2",
    "D3",
    "D4",
    "B1",
    "B2",
    "stk-rgk0.25-offw-scut1-f0.25",
    "stk-rgk0.25-offw-scut1-f0.5",
    "stk-rgk0.25-offw-scut1-f0.75",
    "stk-rgk0.25-offw-scut2-f0.25",
    "stk-rgk0.25-offw-scut2-f0.5",
    "stk-rgk0.25-offw-scut2-f0.75",
    NS_CELL,
];

/// The short names of the options (the table headers).
pub const OPTION_NAMES: [&str; 17] = [
    "L1", "L2", "L3", "L4", "D1", "D2", "D3", "D4", "B1", "B2", "C1", "C2", "C3", "C4", "C5", "C6",
    "N1",
];

/// Index of the first cut option and of N1 in [`OPTIONS`].
pub const FIRST_CUT: usize = 10;
pub const N1: usize = 16;

fn s(x: &str) -> String {
    x.to_string()
}

// ------------------------------------------------------------------------------------------------ capfile

/// Rewrite the `cap` column of the fills files: the coin's capital of the latest month of `caps` (in the order given, later wins) in which it has one; a coin with none keeps its own `cap`.
pub fn capfile(caps: &[(String, PathBuf)], fills: &[PathBuf], out: &Path) -> Result<()> {
    let mut latest: BTreeMap<String, (f64, usize)> = BTreeMap::new();
    for (mi, (_, path)) in caps.iter().enumerate() {
        for (sym, c) in read_b_capitals(path)? {
            latest.insert(sym, (c, mi));
        }
    }
    fs::create_dir_all(out).with_context(|| format!("create {}", out.display()))?;
    let (mut rewritten, mut kept, mut rows_n) = (BTreeSet::new(), BTreeSet::new(), 0usize);
    for f in fills {
        let text = fs::read_to_string(f).with_context(|| format!("read {}", f.display()))?;
        let mut lines = text.lines();
        let meta = lines
            .next()
            .ok_or_else(|| anyhow!("{}: empty", f.display()))?;
        let head = lines
            .next()
            .ok_or_else(|| anyhow!("{}: no column line", f.display()))?;
        let cols: Vec<&str> = head.split('\t').collect();
        let isym = cols.iter().position(|c| *c == "sym");
        let icap = cols.iter().position(|c| *c == "cap");
        let (Some(isym), Some(icap)) = (isym, icap) else {
            bail!("{}: no sym or cap column", f.display());
        };
        let mut o = String::with_capacity(text.len() + 1024);
        let _ = writeln!(o, "{meta}");
        let _ = writeln!(o, "{head}");
        for l in lines {
            let mut cells: Vec<String> = l.split('\t').map(str::to_string).collect();
            let sym = cells.get(isym).cloned().unwrap_or_default();
            if let Some(&(c, _)) = latest.get(&sym) {
                if let Some(slot) = cells.get_mut(icap) {
                    *slot = format!("{c:?}");
                }
                rewritten.insert(sym);
            } else {
                kept.insert(sym);
            }
            rows_n += 1;
            let _ = writeln!(o, "{}", cells.join("\t"));
        }
        let name = f
            .file_name()
            .ok_or_else(|| anyhow!("{}: no file name", f.display()))?;
        fs::write(out.join(name), o).with_context(|| format!("write {}", out.display()))?;
    }
    println!(
        "{{\"cmd\":\"percoin capfile\",\"months\":{},\"files\":{},\"rows\":{},\"coins_rewritten\":{},\"coins_kept\":{}}}",
        caps.len(),
        fills.len(),
        rows_n,
        rewritten.len(),
        kept.len()
    );
    Ok(())
}

// ------------------------------------------------------------------------------------------------ kx

/// `K_x` per (coin, base): n / sum(1 / natf) over the fills of the fit months; the input is `base=fills path` per file (all phases and months). Output `kx.tsv`: `sym base K n`.
pub fn kx(files: &[(String, PathBuf)], out: &Path) -> Result<()> {
    let mut acc: BTreeMap<(String, String), (f64, f64)> = BTreeMap::new();
    for (base, path) in files {
        let ff = read_fills(path)?;
        for r in &ff.rows {
            if !(r.natf.is_finite() && r.natf > 0.0) {
                continue;
            }
            let sym = ff.syms.get(&r.coin).cloned().unwrap_or_default();
            let e = acc.entry((sym, base.clone())).or_insert((0.0, 0.0));
            e.0 += 1.0;
            e.1 += 1.0 / r.natf;
        }
    }
    let mut o = String::from("sym\tbase\tK\tn\n");
    for ((sym, base), (n, inv)) in &acc {
        if *inv > 0.0 {
            let _ = writeln!(o, "{sym}\t{base}\t{:?}\t{n}", n / inv);
        }
    }
    fs::write(out, o).with_context(|| format!("write {}", out.display()))?;
    println!("{{\"cmd\":\"percoin kx\",\"coin_bases\":{}}}", acc.len());
    Ok(())
}

fn read_kx(path: &Path) -> Result<HashMap<(String, String), f64>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut m = HashMap::new();
    for l in text.lines().skip(1) {
        let mut it = l.split('\t');
        if let (Some(sym), Some(base), Some(k)) = (it.next(), it.next(), it.next()) {
            if let Ok(k) = k.parse::<f64>() {
                m.insert((s(sym), s(base)), k);
            }
        }
    }
    Ok(m)
}

// ------------------------------------------------------------------------------------------------ how3

/// E7 (§ 10): the rows with `how.trunc() == 3` (the forced taker close at the end of the tape) of every cell of every walk directory; prints one line per directory and cell with a non-zero count, and the total.
pub fn how3(dirs: &[PathBuf]) -> Result<usize> {
    let mut total = 0usize;
    for d in dirs {
        let names: Vec<String> = fs::read_to_string(d.join("cells.txt"))
            .with_context(|| format!("read {}/cells.txt", d.display()))?
            .lines()
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect();
        let mut per: BTreeMap<usize, usize> = BTreeMap::new();
        let mut rows_n = 0usize;
        for r in read_f64(&d.join("rows.f64"), ROW_COLS)? {
            rows_n += 1;
            if r.get(8).copied().is_some_and(|h| (3.0..4.0).contains(&h)) {
                *per.entry(r.first().copied().map_or(0, usize_from_f64))
                    .or_default() += 1;
            }
        }
        for (ci, n) in &per {
            total += n;
            println!(
                "HOW3 {} cell {}: {n}",
                d.display(),
                names.get(*ci).map_or("?", String::as_str)
            );
        }
        eprintln!(
            "percoin how3: {} {} cells, {rows_n} rows",
            d.display(),
            names.len()
        );
    }
    println!(
        "{{\"cmd\":\"percoin how3\",\"dirs\":{},\"how3_rows\":{total}}}",
        dirs.len()
    );
    Ok(total)
}

// ------------------------------------------------------------------------------------------------ cellcmp

/// The rows and the `m.f64` lines of one cell of a walk directory, the cell column dropped.
fn cell_payload(dir: &Path, name: &str, only: &[u32]) -> Result<(Vec<Vec<f64>>, Vec<Vec<f64>>)> {
    let st = load_stored(dir)?;
    let ci = st
        .cell(name)
        .ok_or_else(|| anyhow!("{}: no cell {name}", dir.display()))?;
    let want = |r: &[f64]| {
        r.first().is_some_and(|&c| usize_from_f64(c) == ci)
            && (only.is_empty() || r.get(1).is_some_and(|&k| only.contains(&u32_from_f64(k))))
    };
    let rows: Vec<Vec<f64>> = read_f64(&dir.join("rows.f64"), ROW_COLS)?
        .into_iter()
        .filter(|r| want(r))
        .map(|r| r.into_iter().skip(1).collect())
        .collect();
    let m: Vec<Vec<f64>> = read_f64(&dir.join("m.f64"), M_COLS)?
        .into_iter()
        .filter(|r| want(r))
        .map(|r| r.into_iter().skip(1).collect())
        .collect();
    Ok((rows, m))
}

/// E1 / E2 / E3 (§ 10): the rows and `m.f64` of the named cells of two walk directories are equal, bit for bit; the cell column is dropped (the two walks may list the cells in another order); `only` limits the coins (coin ids of the fills file; empty = all). Returns the number of differing cells.
pub fn cellcmp(a: &Path, b: &Path, cells: &[String], only: &[u32]) -> Result<usize> {
    let mut bad = 0usize;
    for name in cells {
        let (ra, ma) = cell_payload(a, name, only)?;
        let (rb, mb) = cell_payload(b, name, only)?;
        let same = ra == rb && ma == mb;
        println!(
            "CELLCMP {} vs {} cell {name}: rows {} / {}, m {} / {}: {}",
            a.display(),
            b.display(),
            ra.len(),
            rb.len(),
            ma.len(),
            mb.len(),
            if same { "equal" } else { "DIFFERENT" }
        );
        if !same {
            bad += 1;
        }
    }
    Ok(bad)
}

// ------------------------------------------------------------------------------------------------ records

type Key = (i64, i64, i64);

/// One walk directory read: the cell names, the rows grouped by (cell, coin) and the dd of (cell, coin).
struct Stored {
    names: Vec<String>,
    rows: HashMap<(usize, u32), Vec<Vec<f64>>>,
    dd: HashMap<(usize, u32), f64>,
}

fn load_stored(dir: &Path) -> Result<Stored> {
    let names: Vec<String> = fs::read_to_string(dir.join("cells.txt"))
        .with_context(|| format!("read {}/cells.txt", dir.display()))?
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    let rows_all = read_f64(&dir.join("rows.f64"), ROW_COLS)?;
    let m_all = read_f64(&dir.join("m.f64"), M_COLS)?;
    let mut rows: HashMap<(usize, u32), Vec<Vec<f64>>> = HashMap::new();
    for r in rows_all {
        if let (Some(&c), Some(&k)) = (r.first(), r.get(1)) {
            rows.entry((usize_from_f64(c), u32_from_f64(k)))
                .or_default()
                .push(r);
        }
    }
    let mut dd = HashMap::new();
    for m in m_all {
        if let [c, k, d, ..] = m.as_slice() {
            dd.insert((usize_from_f64(*c), u32_from_f64(*k)), *d);
        }
    }
    Ok(Stored { names, rows, dd })
}

impl Stored {
    fn cell(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|n| n == name)
    }
    fn rows_of(&self, ci: usize, coin: u32) -> &[Vec<f64>] {
        self.rows.get(&(ci, coin)).map_or(&[], Vec::as_slice)
    }
    fn dd_of(&self, ci: usize, coin: u32) -> f64 {
        self.dd.get(&(ci, coin)).copied().unwrap_or(0.0)
    }
}

fn key_of(r: &[f64]) -> Key {
    (
        r.get(2).copied().map_or(0, i64_from_f64),
        r.get(3).copied().map_or(0, i64_from_f64),
        r.get(4).copied().map_or(0, i64_from_f64),
    )
}

fn money_of(rows: &[Vec<f64>]) -> f64 {
    rows.iter()
        .map(|r| POS * r.get(9).copied().unwrap_or(0.0) / 1e4)
        .sum()
}

fn x_differs(a: &[f64], b: &[f64]) -> bool {
    a.iter()
        .zip(b)
        .skip(5)
        .any(|(x, y)| (x - y).abs() > 1e-9 * x.abs().max(y.abs()).max(1.0))
}

/// What the manifest names for one part: `tag fills cache walkA walkG cells cut_caps natr_k`.
struct PartSpec {
    tag: String,
    fills: PathBuf,
    cache: PathBuf,
    walk_a: PathBuf,
    walk_g: PathBuf,
    cells: PathBuf,
    cut_caps: PathBuf,
}

fn read_manifest(path: &Path) -> Result<Vec<PartSpec>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut v = Vec::new();
    for l in text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let f: Vec<&str> = l.split('\t').collect();
        let [tag, fills, cache, wa, wg, cells, caps] = f.as_slice() else {
            bail!("manifest line {l:?}: expected 7 tab separated fields");
        };
        v.push(PartSpec {
            tag: s(tag),
            fills: PathBuf::from(fills),
            cache: PathBuf::from(cache),
            walk_a: PathBuf::from(wa),
            walk_g: PathBuf::from(wg),
            cells: PathBuf::from(cells),
            cut_caps: PathBuf::from(caps),
        });
    }
    Ok(v)
}

/// The walk of one coin over thinned windows: (dd MTM $, net $, fills).
struct Rewalk<'a> {
    res: &'a Resident<'a>,
}

impl Rewalk<'_> {
    #[allow(clippy::too_many_arguments)]
    fn run(
        &self,
        wk: &CoinWork,
        i: usize,
        cell: &Cell,
        removed: &[(usize, usize)],
        knat: Option<f64>,
        cut_cap: Option<f64>,
        su: &mut [f64],
        ss: &mut [f64],
    ) -> (f64, f64) {
        let mut preps = thinned(wk, removed);
        if let Some(k) = knat {
            for p in &mut preps {
                p.knat = k;
            }
        }
        let mut ext = WalkExt {
            cut_cap,
            ..WalkExt::default()
        };
        let cap = self.res.caps.get(i).copied().unwrap_or(0.0);
        let o = walk_coin_ext(
            0,
            &preps,
            std::slice::from_ref(cell),
            cap,
            self.res.ms0,
            self.res.off,
            self.res.ns_series,
            su,
            ss,
            &mut ext,
        );
        let (dd, _, money) = cell_of(&o, 0);
        (dd, money)
    }
}

/// Wall time (ns) and number of the leave-one-fill-out walks by class, summed over the threads of the process: 0 / 1 = S observed / without a fill, 2 / 3 = N1, 4 / 5 = cut cells, 6 = base builds (window mode).
static LF_NS: [AtomicU64; 7] = [
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
];
static LF_N: [AtomicU64; 7] = [
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
];

fn lf_add(class: usize, t0: Instant) {
    if let (Some(a), Some(b)) = (LF_NS.get(class), LF_N.get(class)) {
        a.fetch_add(
            u64::try_from(t0.elapsed().as_nanos()).unwrap_or(u64::MAX),
            Ordering::Relaxed,
        );
        b.fetch_add(1, Ordering::Relaxed);
    }
}

/// `"t_<name>_s":seconds,"n_<name>":count` for the JSON line of `records`.
fn lf_json() -> String {
    const NAMES: [&str; 7] = [
        "s_obs",
        "s_minus",
        "n1_obs",
        "n1_minus",
        "cut_obs",
        "cut_minus",
        "base_build",
    ];
    let mut o = String::new();
    for (i, n) in NAMES.iter().enumerate() {
        let ns = LF_NS.get(i).map_or(0, |a| a.load(Ordering::Relaxed));
        let c = LF_N.get(i).map_or(0, |a| a.load(Ordering::Relaxed));
        let _ = write!(
            o,
            ",\"t_{n}_s\":{:.3},\"n_{n}\":{c}",
            std::time::Duration::from_nanos(ns).as_secs_f64()
        );
    }
    o
}

/// The window `pr` without its fill `fi` (the single-window form of `selnull::thinned`).
fn thin_one<'a>(pr: &Prep<'a>, fi: usize) -> Prep<'a> {
    let keep: Vec<usize> = (0..pr.fills.len()).filter(|&i| i != fi).collect();
    let pick = |v: &[f64]| -> Vec<f64> { keep.iter().filter_map(|&i| v.get(i).copied()).collect() };
    Prep {
        w: pr.w,
        fills: keep
            .iter()
            .filter_map(|&i| pr.fills.get(i).copied())
            .collect(),
        natf: pick(&pr.natf),
        rg: keep.iter().filter_map(|&i| pr.rg.get(i).copied()).collect(),
        ie_abs: pick(&pr.ie_abs),
        src: pr.src,
        rung: pick(&pr.rung),
        nrung: pr.nrung,
        knat: pr.knat,
        lat: pr.lat,
    }
}

/// One coin under one cell with every window walked once (the tapes of the additions to the coin's two series). A leave-one-fill-out re-walks only the window of the removed fill and replays the others: the same additions in the same
/// order as a walk of the whole coin (`sizenull::reuse_coin`), so the drawdown and the money equal the full re-walk bit for bit (a window of a cell with `P_OFFD` <= 0 does not depend on another window).
struct WinBase {
    cell: Cell,
    cap_cell: f64,
    wins: Vec<WinWalk>,
}

/// Window mode needs the windows of a coin to be independent of one another. A cell whose ladder-off time is carried across windows (`P_OFFD` > 0) breaks that: it is refused (an error, never a silent difference).
pub(super) fn window_ok(cell: &Cell) -> Result<()> {
    let off = cell.par.get(P_OFFD).copied().unwrap_or(0.0);
    if off > 0.0 {
        bail!(
            "window leave-one-out: cell {} has P_OFFD {off} > 0 (the ladder-off time crosses windows); use --lofo coin",
            cell.name
        );
    }
    Ok(())
}

impl WinBase {
    fn build(
        res: &Resident,
        preps: &[Prep],
        cell: &Cell,
        cap: f64,
        cut_cap: Option<f64>,
    ) -> Result<Self> {
        window_ok(cell)?;
        let cap_cell = if cell.par[P_SCUTR] > 0.0 {
            cut_cap.unwrap_or(cap)
        } else {
            cap
        };
        let wins = preps
            .iter()
            .map(|pr| walk_window(pr, cell, cap_cell, None, res.ms0, res.off, res.ns_series))
            .collect();
        Ok(Self {
            cell: cell.clone(),
            cap_cell,
            wins,
        })
    }

    /// (dd $, money $) of the coin with window `swap.0` replaced by `swap.1` (`None` = the window is gone).
    fn replay(
        &self,
        swap: Option<(usize, Option<&WinWalk>)>,
        su: &mut [f64],
        ss: &mut [f64],
    ) -> (f64, f64) {
        let mut touched: Vec<(usize, usize)> = Vec::new();
        let mut money = 0.0f64;
        for (j, w0) in self.wins.iter().enumerate() {
            let w = match swap {
                Some((wi, fresh)) if wi == j => match fresh {
                    Some(f) => f,
                    None => continue,
                },
                _ => w0,
            };
            for &nb in &w.net {
                money += POS * nb / 1e4;
            }
            w.tape.replay(su, ss);
            w.tape.touched(&mut touched);
        }
        (series_dd_sparse(su, ss, &mut touched), money)
    }

    fn minus(
        &self,
        res: &Resident,
        preps: &[Prep],
        at: (usize, usize),
        su: &mut [f64],
        ss: &mut [f64],
    ) -> (f64, f64) {
        let fresh = preps.get(at.0).filter(|pr| pr.fills.len() > 1).map(|pr| {
            walk_window(
                &thin_one(pr, at.1),
                &self.cell,
                self.cap_cell,
                None,
                res.ms0,
                res.off,
                res.ns_series,
            )
        });
        self.replay(Some((at.0, fresh.as_ref())), su, ss)
    }
}

/// The leave-one-fill-out walks of one coin: `win` = windows replayed (the default), else the whole coin re-walked (`Rewalk`, the first version of the records).
struct Lofo<'a, 'b> {
    win: bool,
    res: &'b Resident<'a>,
    rw: &'b Rewalk<'b>,
    wk: &'b CoinWork<'a>,
    i: usize,
    cap: f64,
    bases: HashMap<usize, WinBase>,
    n1_preps: Option<Vec<Prep<'a>>>,
}

impl<'a, 'b> Lofo<'a, 'b> {
    /// `class`: 0 = S, 1 = N1, 2 = a cut cell; `key` names the cell for the base (0 S, 1 N1, 2 + cut index).
    #[allow(clippy::too_many_arguments)]
    fn walk(
        &mut self,
        class: usize,
        key: usize,
        cell: &Cell,
        removed: Option<(usize, usize)>,
        knat: Option<f64>,
        cut_cap: Option<f64>,
        su: &mut [f64],
        ss: &mut [f64],
    ) -> (f64, f64) {
        let rem: Vec<(usize, usize)> = removed.into_iter().collect();
        let t0 = Instant::now();
        let windowed = self.win && window_ok(cell).is_ok();
        let out = if windowed {
            if class == 1 && self.n1_preps.is_none() {
                let mut v = self.wk.preps.clone();
                for p in &mut v {
                    p.knat = knat.unwrap_or(p.knat);
                }
                self.n1_preps = Some(v);
            }
            if !self.bases.contains_key(&key) {
                let tb = Instant::now();
                let preps: &[Prep] = if class == 1 {
                    self.n1_preps.as_deref().unwrap_or(&[])
                } else {
                    &self.wk.preps
                };
                if let Ok(b) = WinBase::build(self.res, preps, cell, self.cap, cut_cap) {
                    self.bases.insert(key, b);
                }
                lf_add(6, tb);
            }
            let preps: &[Prep] = if class == 1 {
                self.n1_preps.as_deref().unwrap_or(&[])
            } else {
                &self.wk.preps
            };
            match (self.bases.get(&key), removed) {
                (Some(b), None) => b.replay(None, su, ss),
                (Some(b), Some(at)) => b.minus(self.res, preps, at, su, ss),
                (None, _) => self
                    .rw
                    .run(self.wk, self.i, cell, &rem, knat, cut_cap, su, ss),
            }
        } else {
            self.rw
                .run(self.wk, self.i, cell, &rem, knat, cut_cap, su, ss)
        };
        lf_add(class * 2 + usize::from(removed.is_some()), t0);
        out
    }
}

/// The window and fill index of every (D, src, ie) of a coin's windows.
fn fill_index(wk: &CoinWork) -> HashMap<Key, (usize, usize, f64)> {
    let mut m = HashMap::new();
    for (wi, pr) in wk.preps.iter().enumerate() {
        for fi in 0..pr.fills.len() {
            let k = (
                i64_from_f64(pr.w.d),
                i64_from_f64(pr.src),
                pr.ie_abs.get(fi).copied().map_or(0, i64_from_f64),
            );
            m.insert(k, (wi, fi, pr.natf.get(fi).copied().unwrap_or(f64::NAN)));
        }
    }
    m
}

struct CoinRec {
    lines: Vec<String>,
    how3: usize,
}

/// `alpha-wick percoin records`: see the module doc. One TSV line per (part, coin, option 0 – 17); option 0 is S (`dd_o` = `dd_s`).
pub fn records(
    manifest: &Path,
    kx_path: &Path,
    out: &Path,
    threads: usize,
    win: bool,
) -> Result<()> {
    let parts = read_manifest(manifest)?;
    let kxm = read_kx(kx_path)?;
    let mut o = String::from(
        "part\tsym\topt\tcap\tdd_s\tnet_s\tn_s\tdd_o\tnet_o\tn_aff\taff\tgain_lo_pp\tgain_hi_pp\n",
    );
    let (mut how3_total, mut e6_diff, mut e6_n, mut rewalks) = (0usize, 0usize, 0usize, 0usize);
    for p in &parts {
        let ff = read_fills(&p.fills)?;
        let cw = cache::read_all(
            &mut fs::File::open(&p.cache).with_context(|| format!("open {}", p.cache.display()))?,
        )?;
        let res = resident(&ff, &cw, None)?;
        let cells = read_cells(&p.cells)?;
        let cell_by = |name: &str| -> Result<Cell> {
            cells
                .iter()
                .find(|c| c.name == name)
                .cloned()
                .ok_or_else(|| anyhow!("{}: no cell {name}", p.cells.display()))
        };
        let cut_caps = read_cut_caps(&p.cut_caps)?;
        let wa = load_stored(&p.walk_a)?;
        let wg = load_stored(&p.walk_g)?;
        let base = p.tag.split('-').next().unwrap_or("").to_string();
        let s_a = wa
            .cell(S_CELL)
            .ok_or_else(|| anyhow!("walk A of {}: no S cell", p.tag))?;
        let s_g = wg
            .cell(S_CELL)
            .ok_or_else(|| anyhow!("walk G of {}: no S cell", p.tag))?;
        // option -> (walk, cell index) (N1 is walked here, not read)
        let mut opt_cell: Vec<Option<(bool, usize)>> = Vec::new();
        for (oi, name) in OPTIONS.iter().enumerate() {
            opt_cell.push(if oi == N1 {
                None
            } else if oi < FIRST_CUT {
                wg.cell(name).map(|c| (true, c))
            } else {
                wa.cell(name).map(|c| (false, c))
            });
        }
        let s_cell = cell_by(S_CELL)?;
        let ns_cell = cell_by(NS_CELL)?;
        let cut_cells: Vec<Option<Cell>> = OPTIONS
            .iter()
            .enumerate()
            .map(|(oi, n)| {
                if (FIRST_CUT..N1).contains(&oi) {
                    cell_by(n).ok()
                } else {
                    None
                }
            })
            .collect();
        let rw = Rewalk { res: &res };
        if win {
            // the windows of a coin must be independent for the replay: refuse a cell that carries state across windows
            for c in [&s_cell, &ns_cell]
                .into_iter()
                .chain(cut_cells.iter().flatten())
            {
                window_ok(c)?;
            }
        }
        let recs: Vec<CoinRec> = par_map(res.works.len(), threads, res.ns_series, |i, su, ss| {
            let (Some(wk), Some(&coin), Some(&cap)) =
                (res.works.get(i), res.coins.get(i), res.caps.get(i))
            else {
                return CoinRec {
                    lines: Vec::new(),
                    how3: 0,
                };
            };
            let sym = ff.syms.get(&coin).cloned().unwrap_or_default();
            let mut lines = Vec::new();
            let srows = wa.rows_of(s_a, coin);
            let how3 = srows
                .iter()
                .filter(|r| r.get(8).copied().is_some_and(|h| (h - 3.0).abs() < 0.5))
                .count();
            if cap <= 0.0 || srows.is_empty() {
                return CoinRec { lines, how3 };
            }
            let dd_s = wa.dd_of(s_a, coin);
            let net_s = money_of(srows);
            let n_s = srows.len();
            let smap: HashMap<Key, &Vec<f64>> = srows.iter().map(|r| (key_of(r), r)).collect();
            let fidx = fill_index(wk);
            let mut lf = Lofo {
                win,
                res: &res,
                rw: &rw,
                wk,
                i,
                cap,
                bases: HashMap::new(),
                n1_preps: None,
            };
            let tin: HashMap<Key, i64> = ff
                .rows
                .iter()
                .filter(|r| r.coin == coin)
                .map(|r| {
                    (
                        (
                            i64_from_f64(r.d),
                            i64_from_f64(r.src),
                            i64::try_from(r.ie).unwrap_or(0),
                        ),
                        r.t_in,
                    )
                })
                .collect();
            let mut line0 = String::new();
            let _ = write!(
                line0,
                "{}\t{}\t0\t{:?}\t{:?}\t{:?}\t{n_s}\t{:?}\t{:?}\t0\t\tNaN\tNaN",
                p.tag, sym, cap, dd_s, net_s, dd_s, net_s
            );
            lines.push(line0);
            // S without one fill, memoised per fill
            let mut s_minus: HashMap<usize, (f64, f64)> = HashMap::new();
            for oi in 0..OPTIONS.len() {
                let kx_coin = kxm.get(&(sym.clone(), base.clone())).copied();
                // observed dd and net of the option, and the affected fills
                let (dd_o, net_o, aff): (f64, f64, Vec<Key>);
                if oi == N1 {
                    let Some(k) = kx_coin else { continue };
                    let (d, m) = lf.walk(1, 1, &ns_cell, None, Some(k), None, su, ss);
                    dd_o = d;
                    net_o = m;
                    aff = smap
                        .keys()
                        .filter(|key| {
                            fidx.get(key).is_some_and(|&(_, _, nf)| {
                                nf.is_finite() && nf > 0.0 && (k / nf - 1.0).abs() >= 0.10
                            })
                        })
                        .copied()
                        .collect();
                } else {
                    let Some(Some((is_g, ci))) = opt_cell.get(oi).copied() else {
                        continue;
                    };
                    let w = if is_g { &wg } else { &wa };
                    let orows = w.rows_of(ci, coin);
                    dd_o = w.dd_of(ci, coin);
                    net_o = money_of(orows);
                    let omap: HashMap<Key, &Vec<f64>> =
                        orows.iter().map(|r| (key_of(r), r)).collect();
                    aff = smap
                        .iter()
                        .filter(|(key, sr)| omap.get(key).is_none_or(|or| x_differs(sr, or)))
                        .map(|(key, _)| *key)
                        .collect();
                }
                let mut aff = aff;
                aff.sort_unstable();
                let gain = (dd_s - dd_o) / cap * 100.0;
                let (mut lo, mut hi) = (f64::NAN, f64::NAN);
                if !aff.is_empty() && gain.abs() >= 1.0 {
                    let (mut glo, mut ghi) = (f64::INFINITY, f64::NEG_INFINITY);
                    for key in &aff {
                        let Some(&(wi, fi, _)) = fidx.get(key) else {
                            continue;
                        };
                        let id = wi * 100_000 + fi;
                        let dsm = if let Some(v) = s_minus.get(&id) {
                            v.0
                        } else {
                            let v = lf.walk(0, 0, &s_cell, Some((wi, fi)), None, None, su, ss);
                            s_minus.insert(id, v);
                            v.0
                        };
                        let dom = if oi < FIRST_CUT {
                            dd_o
                        } else if oi == N1 {
                            let k = kx_coin.unwrap_or(1.0);
                            lf.walk(1, 1, &ns_cell, Some((wi, fi)), Some(k), None, su, ss)
                                .0
                        } else {
                            let cc = cut_caps.get(&sym).copied();
                            match (cut_cells.get(oi).and_then(Option::as_ref), cc) {
                                (Some(cell), Some(c)) => {
                                    lf.walk(2, oi, cell, Some((wi, fi)), None, Some(c), su, ss)
                                        .0
                                }
                                _ => dd_o,
                            }
                        };
                        let g = (dsm - dom) / cap * 100.0;
                        glo = glo.min(g);
                        ghi = ghi.max(g);
                    }
                    if glo.is_finite() {
                        lo = glo;
                        hi = ghi;
                    }
                }
                let keys: Vec<String> = aff
                    .iter()
                    .map(|k| format!("{}:{}", k.0, tin.get(k).copied().unwrap_or(0)))
                    .collect();
                let mut ln = String::new();
                let _ = write!(
                    ln,
                    "{}\t{}\t{}\t{:?}\t{:?}\t{:?}\t{n_s}\t{:?}\t{:?}\t{}\t{}\t{:?}\t{:?}",
                    p.tag,
                    sym,
                    oi + 1,
                    cap,
                    dd_s,
                    net_s,
                    dd_o,
                    net_o,
                    aff.len(),
                    keys.join(";"),
                    lo,
                    hi
                );
                lines.push(ln);
            }
            CoinRec { lines, how3 }
        });
        // E6: the S cell of the gate walk equals the S cell of walk A (rows and dd), per coin
        for r in &recs {
            how3_total += r.how3;
        }
        for &coin in &res.coins {
            let (a, g) = (wa.rows_of(s_a, coin), wg.rows_of(s_g, coin));
            e6_n += 1;
            if a.len() != g.len()
                || a.iter().zip(g).any(|(x, y)| x.get(1..) != y.get(1..)) // column 0 is the cell's index in its own walk (S is cell 10 of the size-lever walk, 0 of the gate walk)
                || (wa.dd_of(s_a, coin) - wg.dd_of(s_g, coin)).abs() > 1e-9
            {
                e6_diff += 1;
            }
        }
        for r in recs {
            for l in r.lines {
                o.push_str(&l);
                o.push('\n');
            }
        }
        rewalks += res.works.len();
        eprintln!("percoin records: part {} done", p.tag);
    }
    fs::write(out, o).with_context(|| format!("write {}", out.display()))?;
    println!(
        "{{\"cmd\":\"percoin records\",\"parts\":{},\"coins_walked\":{},\"how3_rows_of_S\":{},\"e6_coin_parts\":{},\"e6_diff\":{},\"lofo\":\"{}\"{}}}",
        parts.len(),
        rewalks,
        how3_total,
        e6_n,
        e6_diff,
        if win { "window" } else { "coin" },
        lf_json()
    );
    Ok(())
}

/// `alpha-wick percoin lofo-check`: for the coins asked (all coins of the part when empty) and every cell class (S, N1, the cut cells with a cut cap), every fill removed once: the whole-coin re-walk (`Rewalk`) against the window
/// replay ([`WinBase`]), the difference of the dd and of the money in $ and the wall of both; for S also the money by subtracting the removed fill's own net from the coin's net (no walk), against the re-walk.
pub fn lofo_check(manifest: &Path, kx_path: &Path, syms: &str, limit: usize) -> Result<()> {
    let parts = read_manifest(manifest)?;
    let kxm = read_kx(kx_path)?;
    let want: BTreeSet<String> = syms
        .split(',')
        .filter(|x| !x.is_empty())
        .map(str::to_string)
        .collect();
    for p in &parts {
        let ff = read_fills(&p.fills)?;
        let cw = cache::read_all(
            &mut fs::File::open(&p.cache).with_context(|| format!("open {}", p.cache.display()))?,
        )?;
        let res = resident(&ff, &cw, None)?;
        let cells = read_cells(&p.cells)?;
        let cell_by = |name: &str| -> Result<Cell> {
            cells
                .iter()
                .find(|c| c.name == name)
                .cloned()
                .ok_or_else(|| anyhow!("{}: no cell {name}", p.cells.display()))
        };
        let cut_caps = read_cut_caps(&p.cut_caps)?;
        let wa = load_stored(&p.walk_a)?;
        let s_a = wa
            .cell(S_CELL)
            .ok_or_else(|| anyhow!("walk A of {}: no S cell", p.tag))?;
        let base = p.tag.split('-').next().unwrap_or("").to_string();
        let s_cell = cell_by(S_CELL)?;
        let ns_cell = cell_by(NS_CELL)?;
        let rw = Rewalk { res: &res };
        let mut su = vec![0.0f64; res.ns_series];
        let mut ss = vec![0.0f64; res.ns_series];
        for (i, wk) in res.works.iter().enumerate() {
            let (Some(&coin), Some(&cap)) = (res.coins.get(i), res.caps.get(i)) else {
                continue;
            };
            let sym = ff.syms.get(&coin).cloned().unwrap_or_default();
            if (!want.is_empty() && !want.contains(&sym)) || cap <= 0.0 {
                continue;
            }
            let srows = wa.rows_of(s_a, coin);
            if srows.is_empty() {
                continue;
            }
            let net_s = money_of(srows);
            let smap: HashMap<Key, &Vec<f64>> = srows.iter().map(|r| (key_of(r), r)).collect();
            // (name, class, key, cell, knat, cut cap)
            let mut cats: Vec<(String, usize, usize, Cell, Option<f64>, Option<f64>)> =
                vec![("S".into(), 0, 0, s_cell.clone(), None, None)];
            if let Some(&k) = kxm.get(&(sym.clone(), base.clone())) {
                cats.push(("N1".into(), 1, 1, ns_cell.clone(), Some(k), None));
            }
            if let Some(&c) = cut_caps.get(&sym) {
                for oi in FIRST_CUT..N1 {
                    if let Some(cell) = OPTIONS.get(oi).and_then(|n| cell_by(n).ok()) {
                        cats.push((
                            OPTION_NAMES.get(oi).copied().unwrap_or("C").to_string(),
                            2,
                            oi,
                            cell,
                            None,
                            Some(c),
                        ));
                    }
                }
            }
            for (name, class, key, cell, knat, cut_cap) in &cats {
                let mut lf = Lofo {
                    win: true,
                    res: &res,
                    rw: &rw,
                    wk,
                    i,
                    cap,
                    bases: HashMap::new(),
                    n1_preps: None,
                };
                // the observed walk: whole coin against the replay (and against the stored walk for S)
                let t0 = Instant::now();
                let o_old = rw.run(wk, i, cell, &[], *knat, *cut_cap, &mut su, &mut ss);
                let mut t_old = t0.elapsed().as_secs_f64();
                let t0 = Instant::now();
                let o_new = lf.walk(*class, *key, cell, None, *knat, *cut_cap, &mut su, &mut ss);
                let mut t_new = t0.elapsed().as_secs_f64();
                let t_build = t_new;
                let (mut n, mut bit, mut bad) = (0usize, 0usize, 0usize);
                let (mut mx_dd, mut mx_net, mut mx_pnl, mut bad_pnl) =
                    (0.0f64, 0.0f64, 0.0f64, 0usize);
                'fills: for (wi, pr) in wk.preps.iter().enumerate() {
                    for fi in 0..pr.fills.len() {
                        if n >= limit {
                            break 'fills;
                        }
                        n += 1;
                        let t0 = Instant::now();
                        let a = rw.run(wk, i, cell, &[(wi, fi)], *knat, *cut_cap, &mut su, &mut ss);
                        t_old += t0.elapsed().as_secs_f64();
                        let t0 = Instant::now();
                        let b = lf.walk(
                            *class,
                            *key,
                            cell,
                            Some((wi, fi)),
                            *knat,
                            *cut_cap,
                            &mut su,
                            &mut ss,
                        );
                        t_new += t0.elapsed().as_secs_f64();
                        if a.0.to_bits() == b.0.to_bits() && a.1.to_bits() == b.1.to_bits() {
                            bit += 1;
                        }
                        let (dd, dn) = ((a.0 - b.0).abs(), (a.1 - b.1).abs());
                        mx_dd = mx_dd.max(dd);
                        mx_net = mx_net.max(dn);
                        if dd > 0.005 || dn > 0.005 {
                            bad += 1;
                        }
                        if *class == 0 {
                            let k = (
                                i64_from_f64(pr.w.d),
                                i64_from_f64(pr.src),
                                pr.ie_abs.get(fi).copied().map_or(0, i64_from_f64),
                            );
                            let own = smap
                                .get(&k)
                                .map_or(0.0, |r| POS * r.get(9).copied().unwrap_or(0.0) / 1e4);
                            let dp = (a.1 - (net_s - own)).abs();
                            mx_pnl = mx_pnl.max(dp);
                            if dp > 0.005 {
                                bad_pnl += 1;
                                // the removed fill's exit mode (`how`, column 8 of its row) and the modes of the legs of its window: which fill moves the stack's stop
                                let how_of =
                                    |r: &Vec<f64>| r.get(8).copied().map_or(-1, i64_from_f64);
                                let mut win_legs: Vec<(i64, i64, i64)> = smap
                                    .iter()
                                    .filter(|(kk, _)| kk.0 == k.0 && kk.1 == k.1)
                                    .map(|(kk, r)| {
                                        (
                                            kk.2,
                                            how_of(r),
                                            i64_from_f64(r.get(5).copied().unwrap_or(0.0)),
                                        )
                                    })
                                    .collect();
                                win_legs.sort_unstable();
                                println!(
                                    "COUPLED {} {sym} {name}: removed fill window {} src {} entry {} how {}; subtraction off by {dp:.2} $ (own net {own:.2} $); legs of the window (entry, how, exit index): {win_legs:?}",
                                    p.tag,
                                    k.0,
                                    k.1,
                                    k.2,
                                    smap.get(&k).map_or(-1, |r| how_of(r))
                                );
                            }
                        }
                    }
                }
                println!(
                    "LOFO {} {} {name}: fills {n}; observed old/new dd {:.6} / {:.6} net {:.6} / {:.6}; re-walk wall old {t_old:.3} s, window {t_new:.3} s (first call incl. base {t_build:.3} s); max |dd diff| {mx_dd:.6} $, max |net diff| {mx_net:.6} $, bit-equal {bit}/{n}, > 0.005 $: {bad}{}",
                    p.tag,
                    sym,
                    o_old.0,
                    o_new.0,
                    o_old.1,
                    o_new.1,
                    if *class == 0 {
                        format!("; P&L subtraction (net only): max |net diff| {mx_pnl:.6} $, fills differing > 0.005 $: {bad_pnl}/{n}")
                    } else {
                        String::new()
                    }
                );
                if *class == 0 {
                    let stored = (wa.dd_of(s_a, coin), net_s);
                    println!(
                        "LOFO {} {} S stored walk: dd {:.6} net {:.6} (observed replay dd {:.6}, net {:.6})",
                        p.tag, sym, stored.0, stored.1, o_new.0, o_new.1
                    );
                }
            }
        }
    }
    Ok(())
}
