//! TK-1125 trend filter: the checks of `kb/task/TK-1125/trend-filter/SPEC.md` § 9 that run the walker (E2, E3, E4) and the per-fill table of § 7 — `alpha-wick regimecheck --check e2|e3|e4|perfill`.
//!
//! Owner: «как закончишь начни считать варианты с отменой торговли на трендах, разного рода. надо несколько концепций придумать и их протитровать» · «у нас конвенция скорости».
//!
//! * **E2** mechanism: the `floor_natf` lever cell walked by the walker's gate equals the same fills dropped at FILE level (`natf < floor` or NaN) and walked plain: `rows.f64`, `m.f64`, `cells.txt` byte for byte, per part.
//! * **E3** control mechanics: `--draws` R1 draws per part and cell, the draw's refused fills REMOVED from the fills file and the file re-walked: per coin the re-walk's money and MTM drawdown (`m.f64`) against what the null reads off the stored rows (`regimenull`: `r1_ranks`, `r1_coin`, the same functions).
//! * **E4** unit: the fills a cell kept, walked with the two cells of `cells2.tsv` (`ctrl-live` and `ctrl-live-onepos`) and compared per coin by `onecmp`: money equal to the cent.
//! * **perfill** (spec § 7, «the net % of the REFUSED fills»): per coin of a cell, the stored base rows of the fills the cell refused against the fills it kept, in bps of the position and $.
//!
//! The base cell is `ctrl-live`; a fill the base cell drops (ladder-off time) is not supported (the mapping stored row → file row would shift): the run stops with a message.

use super::blocknull::{fnv, part_base, PartBase};
use super::cache;
use super::io::{read_cells, read_fills, FillsFile};
use super::kernel::POS;
use super::num::f64_from_usize;
use super::onecmp::run_onecmp;
use super::regimenull::{gate_counts, r1_coin, r1_ranks, walk_obs};
use super::run::{group, walk, Causal, CoinOpts};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

/// One line of the parts file: the label, the base fills file, the cache of its windows.
#[derive(Clone, Debug)]
pub struct PartIn {
    pub label: String,
    pub fills: PathBuf,
    pub cache: PathBuf,
}

/// `PARTS.tsv` = `label <TAB> fills <TAB> cache` per line (`#` lines and empty lines skipped).
pub fn read_parts(path: &Path) -> Result<Vec<PartIn>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut out = Vec::new();
    for ln in text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let f: Vec<&str> = ln.split('\t').collect();
        let [label, fills, cache, ..] = f.as_slice() else {
            bail!("parts line {ln:?}: expected label, fills, cache (tab separated)");
        };
        out.push(PartIn {
            label: (*label).to_string(),
            fills: PathBuf::from(fills),
            cache: PathBuf::from(cache),
        });
    }
    if out.is_empty() {
        bail!("no parts in {}", path.display());
    }
    Ok(out)
}

/// A fills file as text: the `#meta` line, the column line, and the rows exactly as they are (the walker's input).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FillsText {
    pub head: String,
    pub cols: String,
    pub rows: Vec<String>,
}

impl FillsText {
    /// The file with the rows `keep` accepts (`keep[i]` for row `i`; a row past the end of `keep` stays), as `regime_run` writes a filtered file.
    pub fn join(&self, keep: &[bool]) -> String {
        let mut s =
            String::with_capacity(self.rows.iter().map(|r| r.len() + 1).sum::<usize>() + 512);
        s.push_str(&self.head);
        s.push('\n');
        s.push_str(&self.cols);
        s.push('\n');
        for (i, r) in self.rows.iter().enumerate() {
            if keep.get(i).copied().unwrap_or(true) {
                s.push_str(r);
                s.push('\n');
            }
        }
        s
    }
}

/// Split a fills file; the rows are the non-empty lines after the column line, in the order `read_fills` reads them.
pub fn split_fills(text: &str) -> Result<FillsText> {
    let mut it = text.lines();
    let head = it
        .next()
        .ok_or_else(|| anyhow!("empty fills file"))?
        .to_string();
    let cols = it
        .next()
        .ok_or_else(|| anyhow!("fills file has no column line"))?
        .to_string();
    Ok(FillsText {
        head,
        cols,
        rows: it.filter(|l| !l.is_empty()).map(str::to_string).collect(),
    })
}

/// The `q`-percent order statistic (`ceil(q x n)`, integer arithmetic) of the finite `natf` values of a fills file; NaN when there is none.
pub fn natf_floor(ff: &FillsFile, q_pct: usize) -> f64 {
    let mut v: Vec<f64> = ff
        .rows
        .iter()
        .map(|r| r.natf)
        .filter(|x| x.is_finite())
        .collect();
    v.sort_by(f64::total_cmp);
    let rank = (q_pct * v.len()).div_ceil(100).max(1);
    v.get(rank - 1).copied().unwrap_or(f64::NAN)
}

/// The walker's `floor_natf` rule applied to the file: a fill stays unless its `natf` is NaN or below the floor.
pub fn natf_keep(ff: &FillsFile, floor: f64) -> Vec<bool> {
    ff.rows
        .iter()
        .map(|r| !(r.natf.is_nan() || r.natf < floor))
        .collect()
}

/// The first value where two `f64` files differ (`(row, column)`), `None` when they are byte-equal; a length difference counts at the first missing value.
pub fn first_f64_diff(a: &[u8], b: &[u8], cols: usize) -> Option<(usize, usize)> {
    if a == b {
        return None;
    }
    let cols = cols.max(1);
    let n = a.len().min(b.len()) / 8;
    let k = (0..n)
        .find(|&i| a.get(8 * i..8 * i + 8) != b.get(8 * i..8 * i + 8))
        .unwrap_or(n);
    Some((k / cols, k % cols))
}

pub(super) fn read_text(path: &Path) -> Result<FillsText> {
    split_fills(&fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?)
}

/// `m.f64` without the rows of coins that have no fill left (column 6 = 0): a coin whose every fill the lever refused has a row in the lever walk and none in the plain walk of the dropped file.
pub fn m_without_empty(b: &[u8]) -> Vec<u8> {
    b.chunks_exact(56)
        .filter(|row| {
            row.get(48..56)
                .and_then(|x| <[u8; 8]>::try_from(x).ok())
                .is_none_or(|x| f64::from_le_bytes(x) != 0.0)
        })
        .flatten()
        .copied()
        .collect()
}

/// The directory a walk of `n_files` fills files writes the output of the file `stem` into (one file: `out` itself).
fn walk_dir_of(out: &Path, n_files: usize, stem: &str) -> PathBuf {
    if n_files == 1 {
        out.to_path_buf()
    } else {
        out.join(stem)
    }
}

/// Compare the three output files of two walks (`rows.f64`: 13 columns, `m.f64`: 7, `cells.txt`): the first difference of the rows, of `m.f64` as written, of `m.f64` without the empty coins, and whether `cells.txt` is equal.
type WalkDiff = (
    Option<(usize, usize)>,
    Option<(usize, usize)>,
    Option<(usize, usize)>,
    bool,
);

fn compare_walks(a: &Path, b: &Path) -> Result<WalkDiff> {
    let rd = |d: &Path, f: &str| {
        fs::read(d.join(f)).with_context(|| format!("read {}/{f}", d.display()))
    };
    let (ma, mb) = (rd(a, "m.f64")?, rd(b, "m.f64")?);
    Ok((
        first_f64_diff(&rd(a, "rows.f64")?, &rd(b, "rows.f64")?, 13),
        first_f64_diff(&ma, &mb, 7),
        first_f64_diff(&m_without_empty(&ma), &m_without_empty(&mb), 7),
        rd(a, "cells.txt")? == rd(b, "cells.txt")?,
    ))
}

/// What a run of a check prints.
#[derive(Clone, Debug, Default)]
pub struct Opts {
    pub parts: Vec<PartIn>,
    /// the walker's cells file (E2, E3: the base cell only; E4: `cells2.tsv`, `ctrl-live` and `ctrl-live-onepos`)
    pub cells: PathBuf,
    /// `alpha-wickfit regime` output of the month (`<label>/fills-<cell>.tsv`, `gate-<cell>.csv`)
    pub regime: PathBuf,
    /// the cells the check runs for (E3, E4, perfill)
    pub picks: Vec<String>,
    pub out: PathBuf,
    /// E2: the floor is this percent order statistic of the part's `natf`
    pub floor_q: usize,
    /// E3: R1 draws per part and cell
    pub draws: usize,
    pub seed0: u32,
    pub threads: usize,
    pub base: String,
}

/// E2 of one part, for the files and the test.
#[derive(Clone, Debug, PartialEq)]
pub struct E2Part {
    pub label: String,
    pub fills: usize,
    pub refused: usize,
    pub floor: f64,
    pub rows_diff: Option<(usize, usize)>,
    /// `m.f64` as written
    pub m_diff: Option<(usize, usize)>,
    /// `m.f64` without the coins that have no fill left
    pub m_nz_diff: Option<(usize, usize)>,
    pub cells_equal: bool,
}

impl E2Part {
    /// rows byte-equal, `m.f64` equal over the coins that have a fill, `cells.txt` equal
    pub fn equal(&self) -> bool {
        self.rows_diff.is_none() && self.m_nz_diff.is_none() && self.cells_equal
    }
}

/// The cells file with the base cell's `natf` column set to 1: a cell that does not read the fills' NATR passes the lever a NaN `natf` and the lever refuses every fill.
pub fn cells_reading_natf(text: &str, base: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ln in text.lines() {
        let mut f: Vec<&str> = ln.split('\t').collect();
        if !ln.starts_with('#') && f.first() == Some(&base) {
            if let Some(x) = f.get_mut(2) {
                *x = "1";
            }
        }
        out.push_str(&f.join("\t"));
        out.push('\n');
    }
    out
}

/// E2 over the parts: per part the lever walk (the unfiltered file, the `floor_natf` lever on the base cell) against the plain walk of the file with the refused rows dropped.
pub fn run_e2(o: &Opts) -> Result<Vec<E2Part>> {
    let mut res = Vec::new();
    let cells_text =
        fs::read_to_string(&o.cells).with_context(|| format!("read {}", o.cells.display()))?;
    let cells_natf = o.out.join("cells-natf.tsv");
    fs::create_dir_all(&o.out)?;
    fs::write(&cells_natf, cells_reading_natf(&cells_text, &o.base))?;
    let mut csv = String::from(
        "part,fills,refused,floor_natf,rows_equal,m_equal_as_written,m_equal_nonempty_coins,cells_equal\n",
    );
    for p in &o.parts {
        let dir = o.out.join(&p.label);
        fs::create_dir_all(&dir)?;
        let ff = read_fills(&p.fills)?;
        let ft = read_text(&p.fills)?;
        if ft.rows.len() != ff.rows.len() {
            bail!("{}: the text rows and the parsed rows differ", p.label);
        }
        let floor = natf_floor(&ff, o.floor_q);
        if !floor.is_finite() || floor <= 0.0 {
            bail!(
                "{}: no positive natf floor at the {}th percentile",
                p.label,
                o.floor_q
            );
        }
        let keep = natf_keep(&ff, floor);
        let dropped = dir.join("drop.tsv");
        fs::write(&dropped, ft.join(&keep))?;
        let coin = dir.join("coin.tsv");
        fs::write(&coin, format!("{}\t0\t0\t0\t0\t1\t0\t{floor}\n", o.base))?;
        let (lever, plain) = (dir.join("lever"), dir.join("plain"));
        let caus = Causal::default();
        walk(
            std::slice::from_ref(&p.fills),
            &p.cache,
            &cells_natf,
            &lever,
            o.threads,
            &[],
            &[],
            &CoinOpts {
                cells: Some(&coin),
                watch: None,
            },
            &caus,
        )?;
        walk(
            std::slice::from_ref(&dropped),
            &p.cache,
            &cells_natf,
            &plain,
            o.threads,
            &[],
            &[],
            &CoinOpts::default(),
            &caus,
        )?;
        let (rows_diff, m_diff, m_nz_diff, cells_equal) = compare_walks(&lever, &plain)?;
        let r = E2Part {
            label: p.label.clone(),
            fills: ff.rows.len(),
            refused: keep.iter().filter(|&&k| !k).count(),
            floor,
            rows_diff,
            m_diff,
            m_nz_diff,
            cells_equal,
        };
        let _ = writeln!(
            csv,
            "{},{},{},{},{},{},{},{}",
            r.label,
            r.fills,
            r.refused,
            r.floor,
            r.rows_diff.is_none(),
            r.m_diff.is_none(),
            r.m_nz_diff.is_none(),
            r.cells_equal
        );
        res.push(r);
    }
    fs::write(o.out.join("e2.csv"), csv)?;
    let ok = res.iter().filter(|r| r.equal()).count();
    println!(
        "E2: {ok} of {} parts equal (rows.f64, m.f64, cells.txt byte for byte)",
        res.len()
    );
    Ok(res)
}

/// The file rows of every coin's stored fills, in the order `part_base` builds them: coins by id, windows by `(D, src)`, rows by `ie` (stable), as `run::prepare` sorts them.
pub fn file_rows_by_coin(ff: &FillsFile) -> Vec<Vec<usize>> {
    group(ff)
        .values()
        .map(|wins| {
            let mut v = Vec::new();
            for rows in wins.values() {
                let mut rs = rows.clone();
                rs.sort_by_key(|&i| ff.rows.get(i).map_or(0, |r| r.ie));
                v.extend(rs);
            }
            v
        })
        .collect()
}

/// E3 of one (part, cell, draw), per coin.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct E3Row {
    pub part: String,
    pub cell: String,
    pub draw: usize,
    pub coins: usize,
    pub coins_thinned: usize,
    pub removed: usize,
    pub money_over_cent: usize,
    pub money_max: f64,
    pub dd_over_cent: usize,
    pub dd_max: f64,
}

/// The money and drawdown of a draw against its re-walk, per coin: `(money over a cent, largest money difference, dd over a cent, largest dd difference)`.
pub fn e3_compare(draw: &[(f64, f64)], rewalk: &[(f64, f64)]) -> (usize, f64, usize, f64) {
    let (mut mn, mut mm, mut dn, mut dm) = (0usize, 0.0f64, 0usize, 0.0f64);
    for (a, b) in draw.iter().zip(rewalk) {
        let (dmoney, ddd) = ((a.0 - b.0).abs(), (a.1 - b.1).abs());
        mn += usize::from(dmoney > 0.005);
        dn += usize::from(ddd > 0.005);
        mm = mm.max(dmoney);
        dm = dm.max(ddd);
    }
    (mn, mm, dn, dm)
}

/// E3: per part and cell, `draws` R1 draws; the removed fills dropped from the file, the file re-walked, the walker's money and drawdown against the null's.
pub fn run_e3(o: &Opts) -> Result<Vec<E3Row>> {
    let cells = read_cells(&o.cells)?;
    let base_cell = cells
        .iter()
        .find(|c| c.name == o.base)
        .ok_or_else(|| anyhow!("cell {} is not in {}", o.base, o.cells.display()))?;
    let mut out_rows = Vec::new();
    for p in &o.parts {
        let ff = read_fills(&p.fills)?;
        let ft = read_text(&p.fills)?;
        let cw = cache::read_all(
            &mut fs::File::open(&p.cache).with_context(|| format!("open {}", p.cache.display()))?,
        )?;
        let PartBase {
            works,
            built,
            ns_series,
            ..
        } = part_base(&ff, &cw, base_cell, o.threads)?;
        let n = works.len();
        let frows = file_rows_by_coin(&ff);
        for (i, (cm, _)) in built.iter().enumerate() {
            let have = frows.get(i).map_or(0, Vec::len);
            if have != cm.fills.len() {
                bail!(
                    "{}: coin {}: the base cell kept {} of {have} fills; the draw-to-file mapping needs the base cell to drop none",
                    p.label,
                    cm.sym,
                    cm.fills.len()
                );
            }
        }
        let sym_ix: HashMap<&str, usize> = works
            .iter()
            .enumerate()
            .map(|(i, w)| (w.sym.as_str(), i))
            .collect();
        let coin_ix: HashMap<u32, usize> =
            works.iter().enumerate().map(|(i, w)| (w.coin, i)).collect();
        let part_h = fnv(&p.label);
        let dir = o.out.join(&p.label);
        let wdir = dir.join("walk");
        fs::create_dir_all(&wdir)?;
        // every (cell, draw): the thinned file and the draw's per-coin (money, dd)
        let mut files: Vec<PathBuf> = Vec::new();
        let mut meta: Vec<(String, usize, Vec<(f64, f64)>, usize, usize)> = Vec::new();
        let (mut su, mut ss) = (vec![0.0f64; ns_series], vec![0.0f64; ns_series]);
        for cell in &o.picks {
            let gate = o.regime.join(&p.label).join(format!("gate-{cell}.csv"));
            let cnt = gate_counts(&gate, &sym_ix, n)?;
            for d in 0..o.draws {
                let seed = u64::from(o.seed0.wrapping_add(u32::try_from(d).unwrap_or(0)));
                let mut keep = vec![true; ft.rows.len()];
                let mut per_coin: Vec<(f64, f64)> = Vec::with_capacity(n);
                let (mut removed, mut thinned) = (0usize, 0usize);
                for (i, (cm, b)) in built.iter().enumerate() {
                    let k = cnt.get(i).map_or(0, |c| c.1).min(cm.fills.len());
                    if k == 0 {
                        per_coin.push((b.money, b.dd));
                        continue;
                    }
                    let rk = r1_ranks(seed, cm.key, part_h, cm.fills.len());
                    let o1 = r1_coin(&cm.fills, &rk, k, &mut su, &mut ss);
                    per_coin.push((o1.money, o1.dd));
                    thinned += 1;
                    for (ix, &r) in rk.iter().enumerate() {
                        if r < k {
                            if let Some(slot) = frows
                                .get(i)
                                .and_then(|f| f.get(ix))
                                .and_then(|&row| keep.get_mut(row))
                            {
                                *slot = false;
                                removed += 1;
                            }
                        }
                    }
                }
                let f = dir.join(format!("{cell}-d{d}.tsv"));
                fs::write(&f, ft.join(&keep))?;
                files.push(f);
                meta.push((cell.clone(), d, per_coin, removed, thinned));
            }
        }
        walk(
            &files,
            &p.cache,
            &o.cells,
            &wdir,
            o.threads,
            &[],
            std::slice::from_ref(&o.base),
            &CoinOpts::default(),
            &Causal::default(),
        )?;
        for (cell, d, per_coin, removed, thinned) in meta {
            let rd = walk_dir_of(&wdir, files.len(), &format!("{cell}-d{d}"));
            let rw = walk_obs(&rd, &o.base, &coin_ix, n)?;
            let rewalk: Vec<(f64, f64)> = rw.0.iter().copied().zip(rw.1.iter().copied()).collect();
            let (money_over_cent, money_max, dd_over_cent, dd_max) = e3_compare(&per_coin, &rewalk);
            out_rows.push(E3Row {
                part: p.label.clone(),
                cell,
                draw: d,
                coins: n,
                coins_thinned: thinned,
                removed,
                money_over_cent,
                money_max,
                dd_over_cent,
                dd_max,
            });
        }
        eprintln!("E3 {}: {} files re-walked", p.label, files.len());
    }
    let mut csv = String::from(
        "part,cell,draw,coins,coins_thinned,removed_fills,money_over_cent,money_max_abs,dd_over_cent,dd_max_abs\n",
    );
    for r in &out_rows {
        let _ = writeln!(
            csv,
            "{},{},{},{},{},{},{},{:.6},{},{:.6}",
            r.part,
            r.cell,
            r.draw,
            r.coins,
            r.coins_thinned,
            r.removed,
            r.money_over_cent,
            r.money_max,
            r.dd_over_cent,
            r.dd_max
        );
    }
    fs::write(o.out.join("e3.csv"), csv)?;
    let coin_parts: usize = out_rows.iter().map(|r| r.coins).sum();
    let (mo, dd): (usize, usize) = out_rows.iter().fold((0, 0), |a, r| {
        (a.0 + r.money_over_cent, a.1 + r.dd_over_cent)
    });
    println!(
        "E3: {} part-cell-draws, {coin_parts} coin-parts; money differs by more than a cent in {mo}, drawdown in {dd}",
        out_rows.len()
    );
    Ok(out_rows)
}

/// The columns of `compare-coin.csv` E4 reads, by name.
fn col_of(head: &str, name: &str) -> Result<usize> {
    head.split(',')
        .position(|c| c == name)
        .ok_or_else(|| anyhow!("compare-coin.csv has no column {name}"))
}

/// E4 of one (cell, part): the coins compared, the coins whose money differs by more than a cent, the money of both cells ($).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct E4Row {
    pub cell: String,
    pub part: String,
    pub coins: usize,
    pub over_cent: usize,
    pub money_a: f64,
    pub money_b: f64,
}

/// Read `compare-coin.csv` of `onecmp` into per-part rows (`cell` filled by the caller).
pub fn e4_from_compare(csv: &str) -> Result<Vec<E4Row>> {
    let mut lines = csv.lines();
    let head = lines
        .next()
        .ok_or_else(|| anyhow!("empty compare-coin.csv"))?;
    let (ip, ia, ib) = (
        col_of(head, "part")?,
        col_of(head, "net_usd_a")?,
        col_of(head, "net_usd_b")?,
    );
    let mut by: BTreeMap<String, E4Row> = BTreeMap::new();
    for l in lines.filter(|l| !l.is_empty()) {
        let f: Vec<&str> = l.split(',').collect();
        let part = f.get(ip).ok_or_else(|| anyhow!("short line {l:?}"))?;
        let pv = |i: usize| -> Result<f64> {
            f.get(i)
                .ok_or_else(|| anyhow!("short line {l:?}"))?
                .parse::<f64>()
                .map_err(Into::into)
        };
        let (a, b) = (pv(ia)?, pv(ib)?);
        let e = by.entry((*part).to_string()).or_default();
        e.part = (*part).to_string();
        e.coins += 1;
        e.over_cent += usize::from((a - b).abs() > 0.005);
        e.money_a += a;
        e.money_b += b;
    }
    Ok(by.into_values().collect())
}

/// E4: the cells' kept fills walked with `ctrl-live` and its `onepos` twin, compared per coin by `onecmp`.
pub fn run_e4(o: &Opts) -> Result<Vec<E4Row>> {
    let mut jobs: BTreeMap<String, Vec<(String, String, String)>> = BTreeMap::new();
    for p in &o.parts {
        let files: Vec<PathBuf> = o
            .picks
            .iter()
            .map(|c| o.regime.join(&p.label).join(format!("fills-{c}.tsv")))
            .collect();
        let wd = o.out.join("walk").join(&p.label);
        walk(
            &files,
            &p.cache,
            &o.cells,
            &wd,
            o.threads,
            &[],
            &[],
            &CoinOpts::default(),
            &Causal::default(),
        )?;
        for (c, f) in o.picks.iter().zip(&files) {
            jobs.entry(c.clone()).or_default().push((
                p.label.clone(),
                f.display().to_string(),
                walk_dir_of(&wd, files.len(), &format!("fills-{c}"))
                    .display()
                    .to_string(),
            ));
        }
    }
    let mut all = Vec::new();
    for (cell, parts) in &jobs {
        let cd = o.out.join("cmp").join(cell);
        run_onecmp(parts, "ctrl-live", "ctrl-live-onepos", &cd)?;
        let csv = fs::read_to_string(cd.join("compare-coin.csv"))?;
        for mut r in e4_from_compare(&csv)? {
            r.cell = cell.clone();
            all.push(r);
        }
    }
    let mut csv = String::from("cell,part,coins,coins_over_cent,money_ctrl_live,money_onepos\n");
    for r in &all {
        let _ = writeln!(
            csv,
            "{},{},{},{},{:.4},{:.4}",
            r.cell, r.part, r.coins, r.over_cent, r.money_a, r.money_b
        );
    }
    fs::write(o.out.join("e4.csv"), csv)?;
    let bad = all.iter().filter(|r| r.over_cent > 0).count();
    println!(
        "E4: {} cell-parts, {} with a coin whose money differs by more than a cent",
        all.len(),
        bad
    );
    Ok(all)
}

/// The rows of a cell's file among the base file's rows: `kept[i]` for base row `i`, matched in order by the row text (a filtered file keeps the rows as they were).
pub fn kept_rows(base: &FillsText, cell: &FillsText) -> Result<Vec<bool>> {
    let mut kept = vec![false; base.rows.len()];
    let mut j = 0usize;
    for (i, r) in base.rows.iter().enumerate() {
        if cell.rows.get(j) == Some(r) {
            if let Some(k) = kept.get_mut(i) {
                *k = true;
            }
            j += 1;
        }
    }
    if j != cell.rows.len() {
        bail!(
            "the cell's file holds {} rows, {j} of them found in order in the base file",
            cell.rows.len()
        );
    }
    Ok(kept)
}

/// Per cell, part and coin: the fills the cell refused and kept (count, sum of the stored net bps, so `$ = POS x bps / 1e4`) and the coin's capital ($).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PerFill {
    pub ref_n: usize,
    pub ref_bps: f64,
    pub kept_n: usize,
    pub kept_bps: f64,
    pub cap: f64,
}

/// perfill: the stored base rows of every coin split by the cell's verdict; `perfill.csv` per part, cell and coin.
pub fn run_perfill(o: &Opts) -> Result<()> {
    let cells = read_cells(&o.cells)?;
    let base_cell = cells
        .iter()
        .find(|c| c.name == o.base)
        .ok_or_else(|| anyhow!("cell {} is not in {}", o.base, o.cells.display()))?;
    fs::create_dir_all(&o.out)?;
    let mut csv = String::from("part,cell,coin,cap_usd,ref_fills,ref_net_usd,ref_bps_per_fill,kept_fills,kept_net_usd,kept_bps_per_fill\n");
    for p in &o.parts {
        let ff = read_fills(&p.fills)?;
        let ft = read_text(&p.fills)?;
        let cw = cache::read_all(
            &mut fs::File::open(&p.cache).with_context(|| format!("open {}", p.cache.display()))?,
        )?;
        let PartBase { works, built, .. } = part_base(&ff, &cw, base_cell, o.threads)?;
        let frows = file_rows_by_coin(&ff);
        for cell in &o.picks {
            let ct = read_text(&o.regime.join(&p.label).join(format!("fills-{cell}.tsv")))?;
            let kept = kept_rows(&ft, &ct)?;
            for (i, (cm, _)) in built.iter().enumerate() {
                let fr = frows.get(i).map_or(&[][..], Vec::as_slice);
                if fr.len() != cm.fills.len() {
                    bail!(
                        "{}: coin {}: mapping of stored rows to file rows",
                        p.label,
                        cm.sym
                    );
                }
                let mut pf = PerFill {
                    cap: works.get(i).map_or(0.0, |w| w.cap_pct),
                    ..PerFill::default()
                };
                for (f, &row) in cm.fills.iter().zip(fr) {
                    if kept.get(row).copied().unwrap_or(true) {
                        pf.kept_n += 1;
                        pf.kept_bps += f.net_bps;
                    } else {
                        pf.ref_n += 1;
                        pf.ref_bps += f.net_bps;
                    }
                }
                let per = |n: usize, bps: f64| {
                    if n > 0 {
                        bps / f64_from_usize(n)
                    } else {
                        f64::NAN
                    }
                };
                let _ = writeln!(
                    csv,
                    "{},{cell},{},{},{},{:.4},{:.3},{},{:.4},{:.3}",
                    p.label,
                    cm.sym,
                    pf.cap,
                    pf.ref_n,
                    POS * pf.ref_bps / 1e4,
                    per(pf.ref_n, pf.ref_bps),
                    pf.kept_n,
                    POS * pf.kept_bps / 1e4,
                    per(pf.kept_n, pf.kept_bps)
                );
            }
        }
        eprintln!("perfill {}: {} cells", p.label, o.picks.len());
    }
    fs::write(o.out.join("perfill.csv"), csv)?;
    Ok(())
}
