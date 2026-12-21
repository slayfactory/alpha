//! TK-1125 retune run K (the limit-ladder grid and the impulse-extreme stop): every table of the report, computed here (В-339 and the owner's «На расте вссе пишется? Скоростная конвенция?»: Rust computes, the glue
//! `tools/p42/tk1125/retune/md_k.py` only turns the TSVs into markdown, no arithmetic).
//!
//! `alpha-wickentry retune ladder-tables` reads the stage `edge` of run K (`cells.tsv`, `book.tsv`), the reducer's `cells-scored.tsv` (the stored S, the band and the flags `a b c d e h p`), run J's rows for the
//! references (`cells-j-scored.tsv`: cell 0 = run J's best, cell 32 = run H's best), run J's `book.tsv` for the equality of the re-run cells, and, once the dump pass ran, `fills.tsv`; it writes:
//!
//! * `checks.tsv`, `equality.tsv`: S recomputed from the book (`net_pct30`: median over phases of the lowest block minus half the spread) against the reducer's; the rows of run K's cells 0 / 1 / 4 against run J's `edge:0` / `15` / `23`;
//! * `bars.tsv`, `cells-k-scored.tsv`, `top-s.tsv`, `top-own.tsv`, `months-top.tsv`: the bars, every cell, the top distinct books by S and by S_own and their calendar months;
//! * `levels.tsv`, `levels-by-ihs.tsv`, `stop-pairs.tsv`, `edges.tsv`, `rule.tsv`: S by level of each axis, the same by stop level, the stop against its own twin (same ladder, stop off), the best book against the edges of the grid, the reading rules of L-1049 with run J's best;
//! * `dump-ids.txt`: the cells of the dump pass (`--marks --dump-fills`); `fills-rung.tsv`, `fills-rung-usd.tsv`, `stops.tsv`: the lots per rung index and the stop exits of the dumped cells (when `--fills` is given);
//! * `speed.tsv`: the wall, the cells per second and the busy share of the threads, from the walls and the CPU time the caller measured (`--speed-in`).
//!
//! Run L (the ladder past the edges of run K, `--run l`): the same tables against run K's rows (`--ref-scored` = run K's `cells-k-scored.tsv`, `--ref-best 2874`, `--ref-best2 2901`), the equality of the re-run cells against run J (`--eq`) and run K (`--eq2`), the best S per pair of axes
//! (`pair-*.tsv`) and the top books by S WITH and WITHOUT the rejecting bars (`top-s.tsv` / `top-s-all.tsv`, В-350).
//!
//! The axes of a cell are read from its base string (`ls`, `lk`, `ln`, `lr`, `ihs`: a missing `lr` / `ihs` is 0 = the stored list / the stop off) and from the column `V_E14` (the same-side cap, 0 = none).

use super::volcut::{fld, fmt_f, fmt_g, fo, median, num, write_file, Tsv};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

/// The account of the run: D0 = 10 000 $.
const D0: f64 = 10_000.0;
/// The axes in the order of the tables: ladder scale, inner rungs dropped, rung count, spacing (0 = the stored list), same-side cap (0 = none), impulse-extreme stop in % of the price (0 = off).
pub const AXES: [&str; 6] = ["ls", "lk", "ln", "lr", "cap", "ihs"];
const NAX: usize = 6;
const IHS: usize = 5;
/// The flags of `cells-scored.tsv` in the order of the string `flags`: a b c d e h p.
const FLAG_NAMES: [&str; 7] = ["a", "b", "c", "d", "e", "h", "p"];
const VIS_COLS: [&str; 8] = [
    "d_rs_unit",
    "d_rs_floor",
    "d_rs_depth",
    "d_rs_thru",
    "d_rs_touch",
    "d_rs_far",
    "d_rs_none",
    "d_att",
];
const TOP_S: usize = 20;
const TOP_OWN: usize = 12;
const MAX_RUNG: usize = 12;

/// Run M (`--run m`): the tables M1 - M6 of PS-1437 and its amendment PS-1438.
#[path = "ladder_m.rs"]
mod m_tables;

/// What `alpha-wickentry retune ladder-tables` reads.
pub struct LadderArgs {
    /// run K's stage dir: `cells.tsv`, `book.tsv`
    pub edge: PathBuf,
    /// the reducer's `cells-scored.tsv` (the `edge:<id>` rows are read)
    pub scored: PathBuf,
    /// run J's `cells-j-scored.tsv`
    pub ref_scored: PathBuf,
    /// run J's stage dir (its `book.tsv`) for the equality
    pub ref_edge: PathBuf,
    /// `0=0,1=15,4=23`: run K's cell = run J's cell
    pub eq: String,
    pub fills: Option<PathBuf>,
    /// the cells with an id below this one go to the dump pass (the centre and its cross), with the top books
    pub dump_first: u32,
    /// `stage<TAB>wall_s<TAB>cpu_s<TAB>threads<TAB>cells<TAB>base_wall_s<TAB>base_cells`
    pub speed_in: Option<PathBuf>,
    pub out: PathBuf,
    /// `k` (run K against run J, the default of the command) or `l` (run L against run K): names the references and the scored file
    pub run: String,
    /// the cell of `ref_scored` that is the reference best by S (run K: `0` = run J's best; run L: `2874` = run K's best)
    pub ref_best: String,
    /// the second reference cell of `ref_scored` (run K: `32` = run H's best; run L: `2901` = run K's best by S_own)
    pub ref_best2: String,
    /// a second stage dir for the equality (run L: run K's `edge`) and its pairs `<this run's cell>=<that run's cell>`
    pub ref_edge2: Option<PathBuf>,
    pub eq2: String,
    /// a third stage dir for the equality (run M: run L's `edge`) and its pairs
    pub ref_edge3: Option<PathBuf>,
    pub eq3: String,
    /// how many of the top distinct books by S go to the dump pass
    pub dump_top: usize,
}

struct BRow {
    n_pos: f64,
    net: f64,
    pct: f64,
    dd: f64,
}

struct Cell {
    id: u32,
    ax: [f64; NAX],
    base: String,
    /// `rows[part * blocks + block]`
    rows: Vec<Option<BRow>>,
    fp: String,
    peak: f64,
    pos_med: f64,
    depth: f64,
    visits: f64,
    s: f64,
    band: f64,
    flags: String,
    net_usd: f64,
    pos30_min: f64,
    min_block: String,
    s_re: f64,
}

struct Grid {
    parts: Vec<String>,
    blocks: Vec<String>,
}

impl Cell {
    fn flag(&self, i: usize) -> bool {
        self.flags.as_bytes().get(i) == Some(&b'1')
    }

    /// Passes the three bars that reject (a), (e), (p).
    fn elig(&self) -> bool {
        self.flag(0) && self.flag(4) && self.flag(6)
    }

    fn s_own(&self) -> f64 {
        self.s * D0 / self.peak
    }

    /// The share of the visits that the stop gate refused, in %.
    fn gated(&self) -> f64 {
        if self.visits > 0.0 {
            self.depth / self.visits * 100.0
        } else {
            f64::NAN
        }
    }

    /// The bars that reject, as `(a)(e)(p)` of those the cell fails, `none` when it passes all three.
    fn rejecting(&self) -> String {
        let f: String = [("a", 0), ("e", 4), ("p", 6)]
            .iter()
            .filter(|(_, i)| !self.flag(*i))
            .map(|(n, _)| format!("({n})"))
            .collect();
        if f.is_empty() {
            "none".to_string()
        } else {
            f
        }
    }

    fn failing(&self) -> String {
        let f: String = ["b", "c", "d", "h"]
            .iter()
            .filter_map(|n| {
                let i = FLAG_NAMES.iter().position(|x| x == n)?;
                (!self.flag(i)).then(|| format!("({n})"))
            })
            .collect();
        if f.is_empty() {
            "none".to_string()
        } else {
            f
        }
    }

    fn row(&self, g: &Grid, p: usize, b: usize) -> Option<&BRow> {
        self.rows
            .get(p * g.blocks.len() + b)
            .and_then(Option::as_ref)
    }

    /// The month of block `b`: positions (median over phases), the net as % of D0 (median, lowest, highest phase), % of the book's own peak open (median), realised drawdown % of D0 (median, worst phase).
    fn month(&self, g: &Grid, b: usize) -> [f64; 7] {
        let rs: Vec<&BRow> = (0..g.parts.len())
            .filter_map(|p| self.row(g, p, b))
            .collect();
        let pos = median(&rs.iter().map(|r| r.n_pos).collect::<Vec<_>>());
        let usd: Vec<f64> = rs.iter().map(|r| r.net).collect();
        let dd: Vec<f64> = rs.iter().map(|r| r.dd).collect();
        let lo = usd.iter().copied().fold(f64::NAN, f64::min);
        let hi = usd.iter().copied().fold(f64::NAN, f64::max);
        let ddw = dd.iter().copied().fold(f64::NAN, f64::max);
        [
            pos,
            median(&usd) / D0 * 100.0,
            lo / D0 * 100.0,
            hi / D0 * 100.0,
            median(&usd) / self.peak * 100.0,
            median(&dd) / D0 * 100.0,
            ddw / D0 * 100.0,
        ]
    }
}

/// The value of `key=<number>` in a base string.
fn base_key(base: &str, key: &str) -> Option<f64> {
    base.split(';').find_map(|p| {
        let (k, v) = p.split_once('=')?;
        if k == key {
            v.parse().ok()
        } else {
            None
        }
    })
}

fn need_key(base: &str, key: &str) -> Result<f64> {
    base_key(base, key).ok_or_else(|| anyhow!("base string without `{key}=`: {base}"))
}

fn ax_cols(c: &Cell) -> Vec<String> {
    c.ax.iter().map(|&x| fmt_g(x, 6)).collect()
}

fn put(out: &Path, name: &str, head: &[&str], rows: &[Vec<String>]) -> Result<()> {
    let mut s = head.join("\t");
    s.push('\n');
    for r in rows {
        s.push_str(&r.join("\t"));
        s.push('\n');
    }
    write_file(&out.join(name), &s)
}

fn load(a: &LadderArgs) -> Result<(Vec<Cell>, Grid)> {
    let cells = Tsv::read(&a.edge.join("cells.tsv"))?;
    let (ic, ib, ie14) = (cells.col("cell")?, cells.col("base")?, cells.col("V_E14")?);
    let mut by_id: BTreeMap<u32, Cell> = BTreeMap::new();
    for r in &cells.rows {
        let id: u32 = fld(r, ic).parse().context("cell id")?;
        let base = fld(r, ib).to_string();
        let ax = [
            need_key(&base, "ls")?,
            need_key(&base, "lk")?,
            need_key(&base, "ln")?,
            base_key(&base, "lr").unwrap_or(0.0),
            num(fld(r, ie14))?,
            base_key(&base, "ihs").unwrap_or(0.0),
        ];
        let c = Cell {
            id,
            ax,
            base,
            rows: Vec::new(),
            fp: String::new(),
            peak: f64::NAN,
            pos_med: f64::NAN,
            depth: 0.0,
            visits: 0.0,
            s: f64::NAN,
            band: f64::NAN,
            flags: String::new(),
            net_usd: f64::NAN,
            pos30_min: f64::NAN,
            min_block: String::new(),
            s_re: f64::NAN,
        };
        if by_id.insert(id, c).is_some() {
            bail!("cells.tsv: cell {id} twice");
        }
    }
    let sc = Tsv::read(&a.scored)?;
    let (c_cell, c_s, c_lo, c_hi) = (
        sc.col("cell")?,
        sc.col("S")?,
        sc.col("band_lo")?,
        sc.col("band_hi")?,
    );
    let (c_net, c_p30, c_mb) = (
        sc.col("net_usd")?,
        sc.col("pos30_min")?,
        sc.col("min_block")?,
    );
    let fl: Vec<usize> = FLAG_NAMES
        .iter()
        .map(|n| sc.col(n))
        .collect::<Result<_>>()?;
    for r in &sc.rows {
        let Some(id) = fld(r, c_cell)
            .strip_prefix("edge:")
            .and_then(|x| x.parse::<u32>().ok())
        else {
            continue;
        };
        let Some(c) = by_id.get_mut(&id) else {
            continue;
        };
        c.s = num(fld(r, c_s))?;
        c.band = num(fld(r, c_hi))? - num(fld(r, c_lo))?;
        c.net_usd = num(fld(r, c_net))?;
        c.pos30_min = num(fld(r, c_p30))?;
        c.min_block = fld(r, c_mb).to_string();
        c.flags = fl.iter().map(|&i| fld(r, i)).collect();
    }
    if let Some(c) = by_id.values().find(|c| c.flags.is_empty()) {
        bail!(
            "cell {} has no row `edge:{}` in the reducer's file",
            c.id,
            c.id
        );
    }
    let bk = Tsv::read(&a.edge.join("book.tsv"))?;
    let (kc, kp, kb) = (bk.col("cell")?, bk.col("part")?, bk.col("block")?);
    let (kn, knet, kpct, kdd) = (
        bk.col("n_pos")?,
        bk.col("net")?,
        bk.col("net_pct30")?,
        bk.col("dd")?,
    );
    let (kpk, kfp, kdep) = (
        bk.col("peak_open")?,
        bk.col("fp_all")?,
        bk.col("d_rs_depth")?,
    );
    let vis: Vec<usize> = VIS_COLS.iter().map(|n| bk.col(n)).collect::<Result<_>>()?;
    let parts: BTreeSet<String> = bk.rows.iter().map(|r| fld(r, kp).to_string()).collect();
    let blocks: BTreeSet<String> = bk.rows.iter().map(|r| fld(r, kb).to_string()).collect();
    let g = Grid {
        parts: parts.into_iter().collect(),
        blocks: blocks.into_iter().collect(),
    };
    let nb = g.blocks.len();
    let mut fps: HashMap<u32, Vec<String>> = HashMap::new();
    for c in by_id.values_mut() {
        c.rows = (0..g.parts.len() * nb).map(|_| None).collect();
    }
    for r in &bk.rows {
        let id: u32 = fld(r, kc).parse().context("book cell id")?;
        let Some(c) = by_id.get_mut(&id) else {
            continue;
        };
        let p = g.parts.binary_search_by(|x| x.as_str().cmp(fld(r, kp)));
        let b = g.blocks.binary_search_by(|x| x.as_str().cmp(fld(r, kb)));
        let (Ok(p), Ok(b)) = (p, b) else {
            bail!("book: part / block not in the grid");
        };
        let slot = c
            .rows
            .get_mut(p * nb + b)
            .ok_or_else(|| anyhow!("book: slot"))?;
        *slot = Some(BRow {
            n_pos: num(fld(r, kn))?,
            net: num(fld(r, knet))?,
            pct: num(fld(r, kpct))?,
            dd: num(fld(r, kdd))?,
        });
        c.depth += num(fld(r, kdep))?;
        for &i in &vis {
            c.visits += num(fld(r, i))?;
        }
        let pk = num(fld(r, kpk))?;
        c.peak = if c.peak.is_nan() { pk } else { c.peak.max(pk) };
        fps.entry(id)
            .or_default()
            .push(format!("{p}.{b}={}", fld(r, kfp)));
    }
    let mut out: Vec<Cell> = by_id.into_values().collect();
    for c in &mut out {
        if c.rows.iter().any(Option::is_none) {
            bail!(
                "cell {}: a (phase, block) row of the book is missing, bar (p)",
                c.id
            );
        }
        let mut f = fps.remove(&c.id).unwrap_or_default();
        f.sort();
        c.fp = f.join("|");
        let np = g.parts.len();
        let pm: Vec<f64> = (0..np)
            .map(|p| {
                (0..nb)
                    .filter_map(|b| c.row(&g, p, b))
                    .map(|r| r.n_pos)
                    .sum::<f64>()
            })
            .collect();
        c.pos_med = median(&pm);
        let mins: Vec<f64> = (0..np)
            .map(|p| {
                (0..nb)
                    .filter_map(|b| c.row(&g, p, b))
                    .map(|r| r.pct)
                    .fold(f64::NAN, f64::min)
            })
            .collect();
        c.s_re = s_of(&mins);
    }
    Ok((out, g))
}

fn levels_of<'a>(cells: impl IntoIterator<Item = &'a Cell>, a: usize) -> Vec<f64> {
    let mut v: Vec<f64> = cells
        .into_iter()
        .filter_map(|c| c.ax.get(a).copied())
        .collect();
    v.sort_by(f64::total_cmp);
    v.dedup();
    v
}

fn distinct_top<'a>(sorted: &[&'a Cell], n: usize) -> Vec<&'a Cell> {
    let mut seen: HashSet<&str> = HashSet::new();
    let mut out: Vec<&Cell> = Vec::new();
    for &c in sorted {
        if seen.insert(c.fp.as_str()) {
            out.push(c);
            if out.len() == n {
                break;
            }
        }
    }
    out
}

const STAT_HEAD: [&str; 12] = [
    "cells",
    "eligible",
    "peak_le_D0",
    "median_S_all",
    "median_S_elig",
    "best_S_elig",
    "best_S_cell",
    "median_S_own_elig",
    "best_S_own_elig",
    "median_peak_over_D0",
    "min_peak_over_D0",
    "median_gated_pct",
];

fn stat_cols(cs: &[&Cell]) -> Vec<String> {
    let el: Vec<&Cell> = cs.iter().copied().filter(|c| c.elig()).collect();
    let s_el: Vec<f64> = el.iter().map(|c| c.s).collect();
    let o_el: Vec<f64> = el.iter().map(|c| c.s_own()).collect();
    let s_all: Vec<f64> = cs.iter().map(|c| c.s).collect();
    let pk: Vec<f64> = cs.iter().map(|c| c.peak / D0).collect();
    let gs: Vec<f64> = cs
        .iter()
        .map(|c| c.gated())
        .filter(|x| !x.is_nan())
        .collect();
    let best_s = el
        .iter()
        .max_by(|a, b| a.s.total_cmp(&b.s).then(b.id.cmp(&a.id)));
    let best_o = el
        .iter()
        .max_by(|a, b| a.s_own().total_cmp(&b.s_own()).then(b.id.cmp(&a.id)));
    vec![
        cs.len().to_string(),
        el.len().to_string(),
        cs.iter().filter(|c| c.flag(4)).count().to_string(),
        fo(median(&s_all), 2),
        fo(median(&s_el), 2),
        best_s.map_or(String::new(), |c| fmt_f(c.s, 2)),
        best_s.map_or(String::new(), |c| c.id.to_string()),
        fo(median(&o_el), 2),
        best_o.map_or(String::new(), |c| fmt_f(c.s_own(), 2)),
        fo(median(&pk), 2),
        fo(pk.iter().copied().fold(f64::NAN, f64::min), 2),
        fo(median(&gs), 3),
    ]
}

struct Refs {
    s: f64,
    band: f64,
    peak: f64,
    own: f64,
    /// the ladder scale and the spacing of the reference cell, NaN when the file has no such column (run J's scored file)
    ls: f64,
    lr: f64,
}

/// The two reference cells `best` and `best2` of a scored file with the columns `cell S band peak_open_usd S_own` (and `ls`, `lr` when the file carries the axes).
fn read_refs(path: &Path, best: &str, best2: &str) -> Result<(Refs, Refs)> {
    let t = Tsv::read(path)?;
    let (ic, is, ib, ip, io) = (
        t.col("cell")?,
        t.col("S")?,
        t.col("band")?,
        t.col("peak_open_usd")?,
        t.col("S_own")?,
    );
    let (ils, ilr) = (t.col("ls").ok(), t.col("lr").ok());
    let opt = |r: &[String], i: Option<usize>| {
        i.map_or(f64::NAN, |i| fld(r, i).parse().unwrap_or(f64::NAN))
    };
    let mut got: HashMap<String, Refs> = HashMap::new();
    for r in &t.rows {
        got.insert(
            fld(r, ic).to_string(),
            Refs {
                s: num(fld(r, is))?,
                band: num(fld(r, ib))?,
                peak: num(fld(r, ip))?,
                own: num(fld(r, io))?,
                ls: opt(r, ils),
                lr: opt(r, ilr),
            },
        );
    }
    let j = got
        .remove(best)
        .ok_or_else(|| anyhow!("{}: no cell {best}", path.display()))?;
    let h = got
        .remove(best2)
        .ok_or_else(|| anyhow!("{}: no cell {best2}", path.display()))?;
    Ok((j, h))
}

/// The score of a book: the median over the phases of the lowest block's month % per 30 days, minus half the spread of those minima (the reducer's S).
fn s_of(mins: &[f64]) -> f64 {
    let (lo, hi) = (
        mins.iter().copied().fold(f64::NAN, f64::min),
        mins.iter().copied().fold(f64::NAN, f64::max),
    );
    median(mins) - 0.5 * (hi - lo)
}

/// What the report calls the references in the rule table.
struct Names {
    best: &'static str,
    best2: &'static str,
    key1: &'static str,
}

fn names(run: &str) -> Names {
    if run == "l" {
        Names {
            best: "run K's best",
            best2: "run K's best by S_own",
            key1: "run_K_best",
        }
    } else {
        Names {
            best: "run J's best",
            best2: "run H's best",
            key1: "run_J_best",
        }
    }
}

/// `alpha-wickentry retune ladder-tables`.
pub fn cmd_ladder_tables(a: &LadderArgs) -> Result<()> {
    std::fs::create_dir_all(&a.out)?;
    let (cells, g) = load(a)?;
    let (jref, href) = read_refs(&a.ref_scored, &a.ref_best, &a.ref_best2)?;
    let all: Vec<&Cell> = cells.iter().collect();
    let elig: Vec<&Cell> = all.iter().copied().filter(|c| c.elig()).collect();
    let mut sorted: Vec<&Cell> = elig.clone();
    sorted.sort_by(|a, b| b.s.total_cmp(&a.s).then(a.id.cmp(&b.id)));
    let top = distinct_top(&sorted, TOP_S);
    // WITHOUT the rejecting bars (В-350): the top distinct books by S over every cell, the bars (a), (e), (p) printed beside
    let mut sorted_all: Vec<&Cell> = all.clone();
    sorted_all.sort_by(|a, b| b.s.total_cmp(&a.s).then(a.id.cmp(&b.id)));
    let top_all = distinct_top(&sorted_all, TOP_S);
    let mut own_sorted = elig.clone();
    own_sorted.sort_by(|a, b| b.s_own().total_cmp(&a.s_own()).then(a.id.cmp(&b.id)));
    let top_own = distinct_top(&own_sorted, TOP_OWN);
    let rk_own: HashMap<u32, usize> = own_sorted
        .iter()
        .enumerate()
        .map(|(i, c)| (c.id, i + 1))
        .collect();
    let best = top
        .first()
        .copied()
        .ok_or_else(|| anyhow!("no cell passes (a), (e), (p)"))?;
    let best_own = top_own.first().copied().unwrap_or(best);

    checks(a, &cells, &g)?;
    bars(a, &all, &cells)?;
    scored_table(a, &cells, &g)?;
    top_tables(a, &top, &top_own, &rk_own)?;
    top_all_table(a, &top_all, &rk_own)?;
    if a.run == "m" {
        // run M: the grid rows are the ids 1 - 240 (row 0 = the centre, 241 - 243 = references: controls, not grid)
        let grid = cells.get(1..=m_tables::GRID_LAST as usize).unwrap_or(&[]);
        levels_tables(a, grid)?;
        for (i, j, name) in [(0, 3, "ls-lr"), (2, 4, "ln-cap")] {
            pair_table(a, grid, (i, j), name, true)?;
            pair_table(a, grid, (i, j), &format!("{name}-all"), false)?;
        }
        m_tables::run(a, &cells, &g, (&jref, &href))?;
        if let Some(f) = &a.fills {
            fills_tables(a, f, &cells)?;
        }
        if let Some(sp) = &a.speed_in {
            speed_table(a, sp)?;
        }
        return Ok(());
    }
    let mut mk: Vec<&Cell> = top.iter().take(5).copied().collect();
    let best_stop = sorted.iter().find(|c| c.ax[IHS] > 0.0).copied();
    for c in [Some(best_own), best_stop, cells.first()]
        .into_iter()
        .flatten()
    {
        if !mk.iter().any(|m| m.id == c.id) {
            mk.push(c);
        }
    }
    months_table(a, &mk, &g)?;
    // run L: row 0 is the centre re-run (the equality control), not a cell of the grid: the levels, the pairs and the edges are those of the grid rows
    let grid: &[Cell] = match cells.split_first() {
        Some((c, rest)) if a.run == "l" && c.id == 0 => rest,
        _ => &cells,
    };
    levels_tables(a, grid)?;
    stop_pairs(a, &cells)?;
    edges_table(a, grid, best, "edges.tsv")?;
    edges_table(a, grid, best_own, "edges-own.tsv")?;
    for (i, j, name) in [(0, 3, "ls-lr"), (1, 2, "lk-ln")] {
        pair_table(a, grid, (i, j), name, true)?;
        pair_table(a, grid, (i, j), &format!("{name}-all"), false)?;
    }
    rule_table(a, &cells, &sorted, &elig, (best, best_own), (&jref, &href))?;
    dump_ids(a, &cells, (&top, &top_all), best_own, best_stop)?;
    if let Some(f) = &a.fills {
        fills_tables(a, f, &cells)?;
    }
    if let Some(sp) = &a.speed_in {
        speed_table(a, sp)?;
    }
    println!(
        "ok {} cells, {} eligible, {} distinct books, best {} S {}",
        cells.len(),
        elig.len(),
        cells
            .iter()
            .map(|c| c.fp.as_str())
            .collect::<HashSet<_>>()
            .len(),
        best.id,
        fmt_f(best.s, 4)
    );
    Ok(())
}

fn checks(a: &LadderArgs, cells: &[Cell], g: &Grid) -> Result<()> {
    let recon = cells
        .iter()
        .map(|c| (c.s_re - c.s).abs())
        .fold(0.0f64, f64::max);
    let bases: HashSet<&str> = cells.iter().map(|c| c.base.as_str()).collect();
    let books: HashSet<&str> = cells.iter().map(|c| c.fp.as_str()).collect();
    let off_gated = cells
        .iter()
        .filter(|c| c.ax[IHS] == 0.0 && c.depth > 0.0)
        .count();
    let on = cells.iter().filter(|c| c.ax[IHS] > 0.0).count();
    let on_gated = cells
        .iter()
        .filter(|c| c.ax[IHS] > 0.0 && c.depth > 0.0)
        .count();
    let rows = vec![
        vec![
            "cells in the edge stage".to_string(),
            cells.len().to_string(),
        ],
        vec![
            "phases x blocks per cell".to_string(),
            format!("{} x {}", g.parts.len(), g.blocks.len()),
        ],
        vec!["distinct base strings".to_string(), bases.len().to_string()],
        vec![
            "distinct books (fp_all of every phase and block)".to_string(),
            books.len().to_string(),
        ],
        vec![
            "S recomputed from book.tsv against the reducer's S, all cells: largest difference"
                .to_string(),
            format!("{recon:.2e}"),
        ],
        vec![
            "agree to 4 digits".to_string(),
            if recon < 5e-5 { "yes" } else { "NO" }.to_string(),
        ],
        vec![
            "eligible cells (a, e, p)".to_string(),
            cells.iter().filter(|c| c.elig()).count().to_string(),
        ],
        vec![
            "cells with the stop off and a gated rung-second above 0 (must be 0)".to_string(),
            off_gated.to_string(),
        ],
        vec!["cells with the stop on".to_string(), on.to_string()],
        vec![
            "cells with the stop on and a gated rung-second above 0".to_string(),
            on_gated.to_string(),
        ],
    ];
    put(&a.out, "checks.tsv", &["check", "value"], &rows)?;
    // equality of the re-run cells with the books of earlier runs, column by column
    let kb = Tsv::read(&a.edge.join("book.tsv"))?;
    let mut eq_rows = equality_rows(cells, &kb, &a.ref_edge, &a.eq, "run J")?;
    if let Some(dir2) = &a.ref_edge2 {
        eq_rows.extend(equality_rows(cells, &kb, dir2, &a.eq2, "run K")?);
    }
    if let Some(dir3) = &a.ref_edge3 {
        eq_rows.extend(equality_rows(cells, &kb, dir3, &a.eq3, "run L")?);
    }
    let l = a.run == "l" || a.run == "m";
    let head: Vec<&str> = if l {
        vec![
            "run_l_cell",
            "ref_run",
            "ref_cell",
            "rows",
            "equal_rows",
            "differing_columns",
            "S_run_l",
            "S_ref_from_book",
        ]
    } else {
        vec![
            "run_k_cell",
            "run_j_cell",
            "rows",
            "equal_rows",
            "differing_columns",
            "S_run_k",
            "S_run_j",
        ]
    };
    let rows: Vec<Vec<String>> = eq_rows
        .into_iter()
        .map(|mut r| {
            if !l {
                r.remove(1);
            }
            r
        })
        .collect();
    put(&a.out, "equality.tsv", &head, &rows)
}

/// The rows of `a.run`'s book against the rows of the cells named in `spec` (`k=j,k=j`: this run's cell = the reference's cell) in the reference stage dir `dir`: how many (phase, block) rows are byte-equal, which columns differ and by how much, S of both.
/// A row is `[edge:<k>, <ref name>, edge:<j>, rows, equal rows, differing columns, S this run (the reducer's), S of the reference book recomputed]`.
fn equality_rows(
    cells: &[Cell],
    kb: &Tsv,
    dir: &Path,
    spec: &str,
    ref_name: &str,
) -> Result<Vec<Vec<String>>> {
    let jb = Tsv::read(&dir.join("book.tsv"))?;
    let kcell = kb.col("cell")?;
    let jcell = jb.col("cell")?;
    let common: Vec<(String, usize, usize)> = kb
        .head
        .iter()
        .enumerate()
        .filter(|(_, n)| n.as_str() != "cell")
        .filter_map(|(i, n)| Some((n.clone(), i, jb.head.iter().position(|x| x == n)?)))
        .collect();
    let (kp, kbk) = (kb.col("part")?, kb.col("block")?);
    let (jp, jbk) = (jb.col("part")?, jb.col("block")?);
    let jpct = jb.col("net_pct30")?;
    let mut eq_rows: Vec<Vec<String>> = Vec::new();
    for pair in spec.split(',').filter(|p| !p.is_empty()) {
        let (k, j) = pair
            .split_once('=')
            .ok_or_else(|| anyhow!("--eq: `k=j,k=j`"))?;
        let jrows: HashMap<(&str, &str), &Vec<String>> = jb
            .rows
            .iter()
            .filter(|r| fld(r, jcell) == j)
            .map(|r| ((fld(r, jp), fld(r, jbk)), r))
            .collect();
        let (mut n, mut same) = (0usize, 0usize);
        let mut diff: BTreeMap<String, (usize, f64)> = BTreeMap::new();
        for r in kb.rows.iter().filter(|r| fld(r, kcell) == k) {
            n += 1;
            let Some(o) = jrows.get(&(fld(r, kp), fld(r, kbk))) else {
                diff.entry("missing".to_string()).or_insert((0, 0.0)).0 += 1;
                continue;
            };
            let mut any = false;
            for (name, ki, ji) in &common {
                let (x, y) = (fld(r, *ki), fld(o, *ji));
                if x != y {
                    any = true;
                    let d = match (x.parse::<f64>(), y.parse::<f64>()) {
                        (Ok(p), Ok(q)) => (p - q).abs(),
                        _ => f64::NAN,
                    };
                    let e = diff.entry(name.clone()).or_insert((0, 0.0));
                    e.0 += 1;
                    e.1 = if d.is_nan() || e.1.is_nan() {
                        f64::NAN
                    } else {
                        e.1.max(d)
                    };
                }
            }
            same += usize::from(!any);
        }
        let kid: u32 = k.parse().context("--eq cell")?;
        let sk = cells.iter().find(|c| c.id == kid).map_or(f64::NAN, |c| c.s);
        // the reference's S from its own book: the lowest block of each phase, the median minus half the spread
        let mut by_part: BTreeMap<&str, f64> = BTreeMap::new();
        for ((p, _), o) in &jrows {
            let x: f64 = fld(o, jpct).parse().unwrap_or(f64::NAN);
            let m = by_part.entry(p).or_insert(f64::NAN);
            *m = if m.is_nan() { x } else { m.min(x) };
        }
        let mins: Vec<f64> = by_part.values().copied().collect();
        eq_rows.push(vec![
            format!("edge:{k}"),
            ref_name.to_string(),
            format!("edge:{j}"),
            n.to_string(),
            same.to_string(),
            if diff.is_empty() {
                "none".to_string()
            } else {
                diff.iter()
                    .map(|(x, (c, m))| format!("{x}: {c} rows, max abs diff {m:.2e}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            },
            fmt_f(sk, 4),
            if mins.is_empty() {
                String::new()
            } else {
                fmt_f(s_of(&mins), 4)
            },
        ]);
    }
    Ok(eq_rows)
}

fn bars(a: &LadderArgs, all: &[&Cell], cells: &[Cell]) -> Result<()> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let defs = [
        (
            "a",
            "(a) net $ < 0 in a tune block of some phase",
            "REJECTS",
        ),
        ("e", "(e) peak open notional above D0 = 10 000 $", "REJECTS"),
        ("p", "(p) a phase the header lists has no rows", "REJECTS"),
        (
            "b",
            "(b) positions per 30 days < 100 in some tune block of some phase",
            "label",
        ),
        ("c", "(c) net $ without the 3 best coins < 0", "label"),
        (
            "d",
            "(d) end-of-tape exits > 5 % of fills or > 10 % of |net|",
            "label",
        ),
        (
            "h",
            "(h) net $ per 1 000 $ of mean open notional < 0.9 x the live control's",
            "label",
        ),
    ];
    for (n, what, kind) in defs {
        let i = FLAG_NAMES.iter().position(|x| *x == n).unwrap_or(0);
        let mut f: Vec<&Cell> = all.iter().copied().filter(|c| !c.flag(i)).collect();
        f.sort_by(|x, y| y.s.total_cmp(&x.s).then(x.id.cmp(&y.id)));
        rows.push(vec![
            what.to_string(),
            kind.to_string(),
            format!("{} of {}", f.len(), cells.len()),
            f.iter()
                .take(8)
                .map(|c| c.id.to_string())
                .collect::<Vec<_>>()
                .join(", "),
        ]);
    }
    let rej = all.iter().filter(|c| !c.elig()).count();
    let pk: Vec<f64> = all.iter().map(|c| c.peak / D0).collect();
    rows.push(vec![
        "rejected by (a), (e) or (p)".to_string(),
        "REJECTS".to_string(),
        format!("{rej} of {}", cells.len()),
        format!(
            "peak open / D0: min {}, median {}, max {}",
            fmt_f(pk.iter().copied().fold(f64::NAN, f64::min), 2),
            fmt_f(median(&pk), 2),
            fmt_f(pk.iter().copied().fold(f64::NAN, f64::max), 2)
        ),
    ]);
    put(
        &a.out,
        "bars.tsv",
        &["bar", "in_this_run", "cells_failing", "first8_by_S_or_note"],
        &rows,
    )
}

fn scored_table(a: &LadderArgs, cells: &[Cell], g: &Grid) -> Result<()> {
    let mut all: Vec<&Cell> = cells.iter().collect();
    all.sort_by(|x, y| y.s.total_cmp(&x.s).then(x.id.cmp(&y.id)));
    let nb = g.blocks.len();
    let mut head: Vec<String> = vec!["cell".to_string()];
    head.extend(AXES.iter().map(|s| (*s).to_string()));
    for h in [
        "S",
        "lowest_block",
        "band",
        "positions_med",
        "net_usd_tune",
        "pos30_min",
        "flags_abcdehp(1=pass)",
        "peak_open_usd",
        "peak_over_D0",
        "S_own",
        "gated_pct",
    ] {
        head.push(h.to_string());
    }
    for b in 0..nb {
        head.push(format!("block{b}_pct_D0"));
    }
    for b in 0..nb {
        head.push(format!("block{b}_pct_own_peak"));
    }
    for b in 0..nb {
        head.push(format!("block{b}_dd_real_pct"));
    }
    head.push("book_fp_class".to_string());
    let classes: BTreeMap<&str, usize> = {
        let mut m = BTreeMap::new();
        for c in &all {
            let n = m.len();
            m.entry(c.fp.as_str()).or_insert(n);
        }
        m
    };
    let mut rows: Vec<Vec<String>> = Vec::new();
    for c in &all {
        let mut r = vec![c.id.to_string()];
        r.extend(ax_cols(c));
        r.extend([
            fmt_f(c.s, 4),
            c.min_block.clone(),
            fmt_f(c.band, 3),
            fmt_f(c.pos_med, 0),
            fmt_f(c.net_usd, 2),
            fmt_f(c.pos30_min, 0),
            c.flags.clone(),
            fmt_f(c.peak, 0),
            fmt_f(c.peak / D0, 3),
            fmt_f(c.s_own(), 4),
            fo(c.gated(), 3),
        ]);
        let ms: Vec<[f64; 7]> = (0..nb).map(|b| c.month(g, b)).collect();
        r.extend(ms.iter().map(|m| fmt_f(m[1], 2)));
        r.extend(ms.iter().map(|m| fmt_f(m[4], 2)));
        r.extend(ms.iter().map(|m| fmt_f(m[5], 2)));
        r.push(classes.get(c.fp.as_str()).copied().unwrap_or(0).to_string());
        rows.push(r);
    }
    let h: Vec<&str> = head.iter().map(String::as_str).collect();
    put(&a.out, &format!("cells-{}-scored.tsv", a.run), &h, &rows)
}

fn top_row(rank: usize, c: &Cell, rk_own: &HashMap<u32, usize>) -> Vec<String> {
    let mut r = vec![rank.to_string(), c.id.to_string()];
    r.extend(ax_cols(c));
    r.extend([
        fmt_f(c.s, 2),
        c.min_block.split(' ').next().unwrap_or("").to_string(),
        fmt_f(c.band, 2),
        fmt_f(c.peak, 0),
        fmt_f(c.peak / D0, 2),
        fmt_f(c.s_own(), 2),
        rk_own.get(&c.id).map_or(String::new(), ToString::to_string),
        fmt_f(c.pos_med, 0),
        fmt_f(c.net_usd, 0),
        fmt_f(c.pos30_min, 0),
        c.failing(),
        fo(c.gated(), 2),
    ]);
    r
}

fn top_tables(
    a: &LadderArgs,
    top: &[&Cell],
    top_own: &[&Cell],
    rk_own: &HashMap<u32, usize>,
) -> Result<()> {
    let head = [
        "rank",
        "cell",
        "ls",
        "lk",
        "ln",
        "lr",
        "cap",
        "ihs",
        "S",
        "lowest_block",
        "band",
        "peak_open_usd",
        "peak_over_D0",
        "S_own",
        "rank_by_S_own",
        "positions",
        "net_usd",
        "pos30_min",
        "labels_failing",
        "gated_pct",
    ];
    let r1: Vec<Vec<String>> = top
        .iter()
        .enumerate()
        .map(|(i, c)| top_row(i + 1, c, rk_own))
        .collect();
    put(&a.out, "top-s.tsv", &head, &r1)?;
    let r2: Vec<Vec<String>> = top_own
        .iter()
        .enumerate()
        .map(|(i, c)| top_row(i + 1, c, rk_own))
        .collect();
    put(&a.out, "top-own.tsv", &head, &r2)
}

/// The top distinct books by S over EVERY cell, the bars (a), (e), (p) not applied (the WITHOUT table of В-350; `top-s.tsv` is the WITH table): the same columns, the last one names the rejecting bars.
fn top_all_table(a: &LadderArgs, top: &[&Cell], rk_own: &HashMap<u32, usize>) -> Result<()> {
    let head = [
        "rank",
        "cell",
        "ls",
        "lk",
        "ln",
        "lr",
        "cap",
        "ihs",
        "S",
        "lowest_block",
        "band",
        "peak_open_usd",
        "peak_over_D0",
        "S_own",
        "rank_by_S_own_among_eligible",
        "positions",
        "net_usd",
        "pos30_min",
        "labels_failing",
        "gated_pct",
        "rejected_by",
    ];
    let rows: Vec<Vec<String>> = top
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let mut r = top_row(i + 1, c, rk_own);
            r.push(c.rejecting());
            r
        })
        .collect();
    put(&a.out, "top-s-all.tsv", &head, &rows)
}

/// The best S of the cells at each pair of levels of two axes (rows: axis `i`, columns: axis `j`): the best S among the cells that pass (a), (e), (p) with their count (`elig_only`), or the best S over every cell with the count of the cells (the WITHOUT table).
fn pair_table(
    a: &LadderArgs,
    cells: &[Cell],
    (i, j): (usize, usize),
    name: &str,
    elig_only: bool,
) -> Result<()> {
    let (li, lj) = (levels_of(cells, i), levels_of(cells, j));
    let mut head: Vec<String> = vec![format!(
        "{}\\{}",
        AXES.get(i).copied().unwrap_or(""),
        AXES.get(j).copied().unwrap_or("")
    )];
    head.extend(lj.iter().map(|x| fmt_g(*x, 6)));
    let mut rows: Vec<Vec<String>> = Vec::new();
    for &x in &li {
        let mut r = vec![fmt_g(x, 6)];
        for &y in &lj {
            let cs: Vec<&Cell> = cells
                .iter()
                .filter(|c| {
                    let at = |k: usize| c.ax.get(k).map(|v| v.to_bits());
                    at(i) == Some(x.to_bits()) && at(j) == Some(y.to_bits())
                })
                .filter(|c| !elig_only || c.elig())
                .collect();
            let best = cs
                .iter()
                .max_by(|p, q| p.s.total_cmp(&q.s).then(q.id.cmp(&p.id)));
            r.push(best.map_or("-".to_string(), |c| {
                format!(
                    "{} ({} cells, peak {})",
                    fmt_f(c.s, 2),
                    cs.len(),
                    fmt_f(c.peak / D0, 2)
                )
            }));
        }
        rows.push(r);
    }
    let h: Vec<&str> = head.iter().map(String::as_str).collect();
    put(&a.out, &format!("pair-{name}.tsv"), &h, &rows)
}

fn months_table(a: &LadderArgs, books: &[&Cell], g: &Grid) -> Result<()> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    for c in books {
        for (b, name) in g.blocks.iter().enumerate() {
            let m = c.month(g, b);
            let mut r = vec![c.id.to_string(), name.clone()];
            r.push(fmt_f(m[0], 0));
            r.extend(m.iter().skip(1).map(|x| fmt_f(*x, 2)));
            r.push(fmt_f(c.peak, 0));
            r.push(fmt_f(c.s, 2));
            r.push(fmt_f(c.s_own(), 2));
            rows.push(r);
        }
    }
    put(
        &a.out,
        "months-top.tsv",
        &[
            "cell",
            "block",
            "positions_med",
            "pct_D0_med",
            "pct_D0_min_phase",
            "pct_D0_max_phase",
            "pct_own_peak_med",
            "dd_real_pct_D0_med",
            "dd_real_pct_D0_worst_phase",
            "peak_open_usd",
            "S",
            "S_own",
        ],
        &rows,
    )
}

fn levels_tables(a: &LadderArgs, cells: &[Cell]) -> Result<()> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut rows2: Vec<Vec<String>> = Vec::new();
    let ihs_levels = levels_of(cells, IHS);
    for (ai, name) in AXES.iter().enumerate() {
        for v in levels_of(cells, ai) {
            let cs: Vec<&Cell> = cells.iter().filter(|c| c.ax.get(ai) == Some(&v)).collect();
            let mut r = vec![(*name).to_string(), fmt_g(v, 6)];
            r.extend(stat_cols(&cs));
            rows.push(r);
            if ai == IHS {
                continue;
            }
            for &h in &ihs_levels {
                let cs: Vec<&Cell> = cs
                    .iter()
                    .copied()
                    .filter(|c| c.ax.get(IHS) == Some(&h))
                    .collect();
                let mut r = vec![(*name).to_string(), fmt_g(v, 6), fmt_g(h, 6)];
                r.extend(stat_cols(&cs));
                rows2.push(r);
            }
        }
    }
    let mut h1: Vec<&str> = vec!["axis", "level"];
    h1.extend(STAT_HEAD);
    put(&a.out, "levels.tsv", &h1, &rows)?;
    let mut h2: Vec<&str> = vec!["axis", "level", "ihs"];
    h2.extend(STAT_HEAD);
    put(&a.out, "levels-by-ihs.tsv", &h2, &rows2)
}

/// The stop against its own twin: the same ladder (ls, lk, ln, lr, cap) with the stop off.
fn stop_pairs(a: &LadderArgs, cells: &[Cell]) -> Result<()> {
    let key = |c: &Cell| -> [u64; 5] {
        let mut k = [0u64; 5];
        for (i, x) in c.ax.iter().take(5).enumerate() {
            if let Some(s) = k.get_mut(i) {
                *s = x.to_bits();
            }
        }
        k
    };
    let off: HashMap<[u64; 5], &Cell> = cells
        .iter()
        .filter(|c| c.ax[IHS] == 0.0)
        .map(|c| (key(c), c))
        .collect();
    let mut rows: Vec<Vec<String>> = Vec::new();
    for h in levels_of(cells, IHS).into_iter().filter(|h| *h > 0.0) {
        let mut pairs = 0usize;
        let (mut both, mut pos, mut big, mut only_on, mut only_off) =
            (0usize, 0usize, 0usize, 0usize, 0usize);
        let (mut ds, mut down, mut dpk, mut gs) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for c in cells.iter().filter(|c| c.ax[IHS].to_bits() == h.to_bits()) {
            let Some(o) = off.get(&key(c)) else {
                continue;
            };
            pairs += 1;
            dpk.push((c.peak - o.peak) / D0);
            if !c.gated().is_nan() {
                gs.push(c.gated());
            }
            match (c.elig(), o.elig()) {
                (true, true) => {
                    both += 1;
                    ds.push(c.s - o.s);
                    down.push(c.s_own() - o.s_own());
                    pos += usize::from(c.s > o.s);
                    big += usize::from(c.s - o.s > c.band.max(o.band));
                }
                (true, false) => only_on += 1,
                (false, true) => only_off += 1,
                (false, false) => {}
            }
        }
        rows.push(vec![
            fmt_g(h, 6),
            pairs.to_string(),
            both.to_string(),
            fo(median(&ds), 2),
            fo(median(&down), 2),
            pos.to_string(),
            big.to_string(),
            only_on.to_string(),
            only_off.to_string(),
            fo(median(&dpk), 3),
            fo(median(&gs), 3),
        ]);
    }
    put(
        &a.out,
        "stop-pairs.tsv",
        &[
            "ihs",
            "pairs_with_stop_off_twin",
            "both_eligible",
            "median_dS",
            "median_dS_own",
            "dS_above_0",
            "dS_above_larger_band",
            "only_stop_eligible",
            "only_off_eligible",
            "median_d_peak_over_D0",
            "median_gated_pct",
        ],
        &rows,
    )
}

/// Where a level sits in the sorted levels of its axis. With `zero_is_off` (the spacing `lr`: 0 = the stored list, not a ratio) the lowest POSITIVE level is the edge of the geometric levels, not an interior point.
pub(crate) fn edge_label(v: f64, lv: &[f64], zero_is_off: bool) -> &'static str {
    let (lo, hi) = (
        lv.first().copied().unwrap_or(f64::NAN),
        lv.last().copied().unwrap_or(f64::NAN),
    );
    let lo_geo = if zero_is_off {
        lv.iter().copied().find(|x| *x > 0.0).unwrap_or(lo)
    } else {
        lo
    };
    // the levels and the best cell come from the same strings: the same bits
    let same = |x: f64, y: f64| x.to_bits() == y.to_bits();
    if same(v, lo) {
        "low edge"
    } else if same(v, hi) {
        "high edge"
    } else if same(v, lo_geo) {
        "low edge of the geometric levels (0 = the stored list, a different family)"
    } else {
        "interior"
    }
}

fn edges_table(a: &LadderArgs, cells: &[Cell], best: &Cell, file: &str) -> Result<()> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    for (ai, name) in AXES.iter().enumerate() {
        let lv = levels_of(cells, ai);
        let v = best.ax.get(ai).copied().unwrap_or(f64::NAN);
        let (lo, hi) = (
            lv.first().copied().unwrap_or(f64::NAN),
            lv.last().copied().unwrap_or(f64::NAN),
        );
        let at = if lv.len() < 2 {
            "not varied"
        } else {
            edge_label(v, &lv, *name == "lr")
        };
        let mut nb: Vec<&Cell> = cells
            .iter()
            .filter(|c| {
                (0..NAX)
                    .filter(|&b| b != ai)
                    .all(|b| c.ax.get(b) == best.ax.get(b))
            })
            .collect();
        let axv = |c: &Cell| c.ax.get(ai).copied().unwrap_or(f64::NAN);
        nb.sort_by(|x, y| axv(x).total_cmp(&axv(y)));
        let nbs = nb
            .iter()
            .map(|c| {
                format!(
                    "{}: S {} / S_own {} {}",
                    fmt_g(axv(c), 6),
                    fmt_f(c.s, 2),
                    fmt_f(c.s_own(), 2),
                    ["a", "e", "p"]
                        .iter()
                        .map(
                            |n| if c.flag(FLAG_NAMES.iter().position(|x| x == n).unwrap_or(0)) {
                                "1"
                            } else {
                                "0"
                            }
                        )
                        .collect::<String>()
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        rows.push(vec![
            format!("cell {}", best.id),
            (*name).to_string(),
            format!("{} ... {}", fmt_g(lo, 6), fmt_g(hi, 6)),
            fmt_g(v, 6),
            at.to_string(),
            nbs,
        ]);
    }
    put(
        &a.out,
        file,
        &[
            "centre_of_the_cross",
            "axis",
            "range_in_the_grid",
            "level",
            "sits_at",
            "one_axis_neighbours (level: S / S_own, flags a e p)",
        ],
        &rows,
    )
}

fn kv(k: &str, v: String, d: String) -> Vec<String> {
    vec![k.to_string(), v, d]
}

fn axes_text(c: &Cell) -> String {
    AXES.iter()
        .zip(c.ax.iter())
        .map(|(n, x)| format!("{n} {}", fmt_g(*x, 6)))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The reading rules of L-1049 with run J's best in the place of run I's (the amendment of run K); a label, not a verdict.
fn rule_table(
    a: &LadderArgs,
    cells: &[Cell],
    sorted: &[&Cell],
    elig: &[&Cell],
    (best, best_own): (&Cell, &Cell),
    (j, hr): (&Refs, &Refs),
) -> Result<()> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let nm = names(&a.run);
    let band_j_own = j.band * D0 / j.peak;
    let band_h_own = hr.band * D0 / hr.peak;
    let thr = best.band.max(j.band);
    let d2 = best.s - j.s;
    let improves = d2 > thr;
    rows.push(kv(
        "best_by_S",
        format!("cell {} S {}", best.id, fmt_f(best.s, 4)),
        format!(
            "{}; peak open {} $ = {} of D0; S_own {}; band {}",
            axes_text(best),
            fmt_f(best.peak, 0),
            fmt_f(best.peak / D0, 2),
            fmt_f(best.s_own(), 2),
            fmt_f(best.band, 3)
        ),
    ));
    rows.push(kv(
        nm.key1,
        format!("S {}", fmt_f(j.s, 4)),
        format!(
            "peak open {} $; S_own {}; band {}",
            fmt_f(j.peak, 0),
            fmt_f(j.own, 2),
            fmt_f(j.band, 3)
        ),
    ));
    rows.push(kv(
        "rule_2",
        format!("difference {:+.2}, larger band {}", d2, fmt_f(thr, 2)),
        if improves {
            format!("improves on {}", nm.best)
        } else {
            format!("does not improve on {}", nm.best)
        },
    ));
    for (name, r, bo) in [(nm.best, j, band_j_own), (nm.best2, hr, band_h_own)] {
        let gain = best.s_own() - r.own;
        let bar = (best.band * D0 / best.peak).max(bo);
        rows.push(kv(
            &format!("rule_3_vs_{}", name.replace(' ', "_").replace('\'', "")),
            format!("own gain {gain:+.2}, bar {}", fmt_f(bar, 2)),
            format!(
                "S_own of the best-by-S book {} against {} {}: {}",
                fmt_f(best.s_own(), 2),
                name,
                fmt_f(r.own, 2),
                if gain > bar {
                    "holds on the own peak open"
                } else {
                    "does not hold on the own peak open"
                }
            ),
        ));
    }
    let gain_o = best_own.s_own() - j.own;
    let bar_o = (best_own.band * D0 / best_own.peak).max(band_j_own);
    rows.push(kv(
        "best_by_S_own",
        format!("cell {} S_own {}", best_own.id, fmt_f(best_own.s_own(), 2)),
        format!(
            "{}; S {}; peak open {} $; gain over {} {:+.2}, bar {}: {}",
            axes_text(best_own),
            fmt_f(best_own.s, 2),
            fmt_f(best_own.peak, 0),
            nm.best,
            gain_o,
            fmt_f(bar_o, 2),
            if gain_o > bar_o {
                "holds"
            } else {
                "does not hold"
            }
        ),
    ));
    if a.run == "l" {
        // rule 5 of run L: past the edge of the reference best (its `ls` was the top level, its `lr` the lowest geometric one) S keeps rising or turns (a label)
        let past = best.ax[0] > j.ls || (best.ax[3] > 0.0 && best.ax[3] < j.lr);
        rows.push(kv(
            "rule_5_thesis",
            format!(
                "best by S has ls {} (reference {}) and lr {} (reference {})",
                fmt_g(best.ax[0], 6),
                fmt_g(j.ls, 6),
                fmt_g(best.ax[3], 6),
                fmt_g(j.lr, 6)
            ),
            if improves && past {
                "KEEPS RISING: the best of rule 2 lies past the edge of the reference best".to_string()
            } else if improves {
                "the best of rule 2 improves but is not past the edge (ls not above, lr not below the reference's)".to_string()
            } else {
                "TURNS: no cell improves on the reference best by rule 2".to_string()
            },
        ));
    }
    // rule 5: the stop, per level, against the reference best by the rule of (2)
    for h in levels_of(cells, IHS).into_iter().filter(|_| a.run != "l") {
        let b = sorted.iter().find(|c| c.ax[IHS].to_bits() == h.to_bits());
        match b {
            Some(c) => {
                let t = c.band.max(j.band);
                let d = c.s - j.s;
                rows.push(kv(
                    &format!("rule_5_best_eligible_ihs_{}", fmt_g(h, 6)),
                    format!("cell {} S {}", c.id, fmt_f(c.s, 2)),
                    format!(
                        "{}; difference to run J's best {:+.2}, larger band {}: {}; S_own {}, peak {} of D0",
                        axes_text(c),
                        d,
                        fmt_f(t, 2),
                        if d > t { "improves" } else { "does not improve" },
                        fmt_f(c.s_own(), 2),
                        fmt_f(c.peak / D0, 2)
                    ),
                ));
            }
            None => rows.push(kv(
                &format!("rule_5_best_eligible_ihs_{}", fmt_g(h, 6)),
                "no eligible cell".to_string(),
                String::new(),
            )),
        }
    }
    if a.run != "l" {
        rows.push(kv(
            "rule_5",
            format!("best of rule 2 has ihs {}", fmt_g(best.ax[IHS], 6)),
            if improves && best.ax[IHS] > 0.0 {
                "the stop improves (the best of rule 2 carries a stop)".to_string()
            } else if improves {
                "a cell improves but it has no stop: the stop does not".to_string()
            } else {
                "no cell improves on run J's best, so the stop does not".to_string()
            },
        ));
    }
    rows.push(kv(
        "eligible_cells",
        elig.len().to_string(),
        "cells that pass (a), (e), (p)".to_string(),
    ));
    put(&a.out, "rule.tsv", &["item", "value", "detail"], &rows)
}

fn dump_ids(
    a: &LadderArgs,
    cells: &[Cell],
    (top, top_all): (&[&Cell], &[&Cell]),
    best_own: &Cell,
    best_stop: Option<&Cell>,
) -> Result<()> {
    let mut ids: BTreeSet<u32> = cells
        .iter()
        .filter(|c| c.id < a.dump_first)
        .map(|c| c.id)
        .collect();
    ids.extend(top.iter().take(a.dump_top).map(|c| c.id));
    // run L: the top books WITHOUT the bars (rejected ones among them): their rungs show what the rejected ladders do
    if a.run == "l" {
        ids.extend(top_all.iter().take(3).map(|c| c.id));
    }
    ids.insert(best_own.id);
    if let Some(c) = best_stop {
        ids.insert(c.id);
    }
    let text: String = ids.iter().map(|i| format!("{i}\n")).collect();
    write_file(&a.out.join("dump-ids.txt"), &text)
}

#[derive(Default)]
struct Acc {
    phases: BTreeSet<String>,
    lots: u64,
    usd: f64,
    rung_n: Vec<u64>,
    rung_usd: Vec<f64>,
    how: BTreeMap<String, (u64, f64)>,
    pos: HashMap<String, (bool, f64)>,
}

// counts of lots and positions per phase: far below 2^52, the division is exact enough for a one-decimal table
#[allow(clippy::cast_precision_loss)]
fn fills_tables(a: &LadderArgs, path: &Path, cells: &[Cell]) -> Result<()> {
    let f = std::fs::File::open(path).with_context(|| format!("open {}", path.display()))?;
    let mut lines = BufReader::new(f).lines();
    let head: Vec<String> = lines
        .next()
        .ok_or_else(|| anyhow!("fills.tsv: empty"))??
        .split('\t')
        .map(str::to_string)
        .collect();
    let ix = |n: &str| {
        head.iter()
            .position(|h| h == n)
            .ok_or_else(|| anyhow!("fills.tsv: no column {n}"))
    };
    let (ic, iph, ij, ico, ipo) = (
        ix("cell")?,
        ix("phase")?,
        ix("job")?,
        ix("coin")?,
        ix("pos")?,
    );
    let (ir, ih, iu) = (ix("rung")?, ix("how")?, ix("net_usd")?);
    let mut accs: BTreeMap<u32, Acc> = BTreeMap::new();
    for line in lines {
        let line = line?;
        let t: Vec<&str> = line.split('\t').collect();
        let at = |i: usize| t.get(i).copied().unwrap_or("");
        let id: u32 = at(ic).parse().context("fills: cell")?;
        let rung: usize = at(ir).parse().context("fills: rung")?;
        let usd: f64 = at(iu).parse().context("fills: net_usd")?;
        let how = at(ih).to_string();
        let acc = accs.entry(id).or_default();
        acc.phases.insert(at(iph).to_string());
        acc.lots += 1;
        acc.usd += usd;
        if rung >= acc.rung_n.len() {
            acc.rung_n.resize(rung + 1, 0);
            acc.rung_usd.resize(rung + 1, 0.0);
        }
        if let (Some(n), Some(u)) = (acc.rung_n.get_mut(rung), acc.rung_usd.get_mut(rung)) {
            *n += 1;
            *u += usd;
        }
        let stop = how == "4";
        let h = acc.how.entry(how).or_insert((0, 0.0));
        h.0 += 1;
        h.1 += usd;
        let p = acc
            .pos
            .entry(format!("{}|{}|{}|{}", at(iph), at(ij), at(ico), at(ipo)))
            .or_insert((false, 0.0));
        p.1 += usd;
        p.0 |= stop;
    }
    let by_id: HashMap<u32, &Cell> = cells.iter().map(|c| (c.id, c)).collect();
    // the rung columns: 12 as in every earlier run, more only when a wider ladder (run M) was dumped
    let width = accs
        .values()
        .map(|a| a.rung_n.len())
        .max()
        .unwrap_or(0)
        .max(MAX_RUNG);
    let mut rn: Vec<Vec<String>> = Vec::new();
    let mut ru: Vec<Vec<String>> = Vec::new();
    let mut st: Vec<Vec<String>> = Vec::new();
    for (id, acc) in &accs {
        let Some(c) = by_id.get(id) else {
            continue;
        };
        let np = acc.phases.len().max(1) as f64;
        let mut base = vec![id.to_string()];
        base.extend(ax_cols(c));
        base.push(acc.phases.len().to_string());
        let mut r1 = base.clone();
        let mut r2 = base.clone();
        r1.push(fmt_f(acc.lots as f64 / np, 1));
        r2.push(fmt_f(acc.usd / np, 1));
        for k in 0..width {
            r1.push(
                acc.rung_n
                    .get(k)
                    .map_or(String::new(), |n| fmt_f(*n as f64 / np, 1)),
            );
            r2.push(
                acc.rung_usd
                    .get(k)
                    .map_or(String::new(), |u| fmt_f(*u / np, 1)),
            );
        }
        rn.push(r1);
        ru.push(r2);
        let hw = |k: &str| acc.how.get(k).copied().unwrap_or((0, 0.0));
        let known: u64 = ["0", "1", "3", "4"].iter().map(|k| hw(k).0).sum();
        let stopped: Vec<&(bool, f64)> = acc.pos.values().filter(|p| p.0).collect();
        let stopped_usd: f64 = stopped.iter().map(|p| p.1).sum();
        let mut r3 = base;
        r3.extend([
            fmt_f(acc.lots as f64 / np, 1),
            fmt_f(acc.pos.len() as f64 / np, 1),
            fmt_f(acc.usd / np, 1),
            fmt_f(hw("0").0 as f64 / np, 1),
            fmt_f(hw("1").0 as f64 / np, 1),
            fmt_f(hw("3").0 as f64 / np, 1),
            fmt_f(hw("4").0 as f64 / np, 1),
            fmt_f((acc.lots - known) as f64 / np, 1),
            fmt_f(stopped.len() as f64 / np, 1),
            fmt_f(
                stopped.len() as f64 / acc.pos.len().max(1) as f64 * 100.0,
                2,
            ),
            fmt_f(hw("4").1 / np, 1),
            fmt_f(stopped_usd / np, 1),
            fo(hw("4").1 / hw("4").0 as f64, 2),
        ]);
        st.push(r3);
    }
    let rung_names: Vec<String> = (0..width).map(|k| format!("rung{k}")).collect();
    let mut hd = vec![
        "cell",
        "ls",
        "lk",
        "ln",
        "lr",
        "cap",
        "ihs",
        "phases",
        "lots_per_phase",
    ];
    hd.extend(rung_names.iter().map(String::as_str));
    put(&a.out, "fills-rung.tsv", &hd, &rn)?;
    if let Some(h) = hd.get_mut(8) {
        *h = "net_usd_per_phase";
    }
    put(&a.out, "fills-rung-usd.tsv", &hd, &ru)?;
    put(
        &a.out,
        "stops.tsv",
        &[
            "cell",
            "ls",
            "lk",
            "ln",
            "lr",
            "cap",
            "ihs",
            "phases",
            "lots_per_phase",
            "positions_per_phase",
            "net_usd_per_phase",
            "how0_maker_centre",
            "how1_taker_at_arrival",
            "how3_end_of_tape",
            "how4_stop",
            "how_other",
            "stopped_positions_per_phase",
            "stopped_positions_pct",
            "stop_lots_net_usd_per_phase",
            "stopped_positions_net_usd_per_phase",
            "mean_net_usd_per_stop_lot",
        ],
        &st,
    )
}

/// `speed.tsv` from the walls the caller measured: the cells per second, the seconds per cell, the busy share of the threads, the ratio to the base per cell.
fn speed_table(a: &LadderArgs, path: &Path) -> Result<()> {
    let t = Tsv::read(path)?;
    let (is, iw, ic, it, in_, ib, ibc) = (
        t.col("stage")?,
        t.col("wall_s")?,
        t.col("cpu_s")?,
        t.col("threads")?,
        t.col("cells")?,
        t.col("base_wall_s")?,
        t.col("base_cells")?,
    );
    let mut rows: Vec<Vec<String>> = Vec::new();
    for r in &t.rows {
        let wall = num(fld(r, iw))?;
        let cpu = fld(r, ic).parse::<f64>().unwrap_or(f64::NAN);
        let th = num(fld(r, it))?;
        let n = num(fld(r, in_))?;
        let base = fld(r, ib).parse::<f64>().unwrap_or(f64::NAN);
        let bn = fld(r, ibc).parse::<f64>().unwrap_or(f64::NAN);
        let per = wall / n;
        let bper = base / bn;
        rows.push(vec![
            fld(r, is).to_string(),
            fmt_f(wall, 1),
            fmt_f(n, 0),
            fmt_f(n / wall, 3),
            fmt_f(per, 4),
            fo(cpu, 1),
            fo(cpu / (wall * th) * 100.0, 1),
            fo(bper, 4),
            fo(per / bper, 2),
        ]);
    }
    put(
        &a.out,
        "speed.tsv",
        &[
            "stage",
            "wall_s",
            "cells",
            "cells_per_s",
            "s_per_cell",
            "cpu_s",
            "threads_busy_pct",
            "base_s_per_cell",
            "ratio_to_base",
        ],
        &rows,
    )
}
