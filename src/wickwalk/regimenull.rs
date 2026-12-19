//! TK-1125 trend filter: the controls R1 and R2 of `kb/task/TK-1125/trend-filter/SPEC.md` § 6, over the STORED rows of the base cell (the `blocknull` convention), and the observed side of every regime variant.
//!
//! Owner: «как закончишь начни считать варианты с отменой торговли на трендах, разного рода. надо несколько концепций придумать и их протитровать» · «у нас конвенция скорости».
//! `alpha-wick regimenull --parts PARTS.tsv --cells CELLS.tsv --regime DIR --walk DIR --out DIR [--pattern block|scatter|both] [--seeds 500] [--seed 7] [--threads N] [--only a,b]`
//! (the `blocknull --pattern` of the spec § 10: the same base-cell pass, the same `placed` / `merge_iv` of `blocknull.rs`, a second pattern and the per-draw statistics of § 8).
//!
//! PARTS.tsv = `label <TAB> fills <TAB> cache` of the base fills of a part; `--regime` = the output of `alpha-wickfit regime` (`<label>/fills-<name>.tsv`, `gate-<name>.csv`, `blocks-<cell>.f64` kind 4);
//! `--walk` = `<label>/fills-<name>/` = the walk of that filtered fills file with the base cell (`cells.txt`, `m.f64`, `rows.f64`). A variant `<name>` is a regime cell, or `<cell>-r3` / `<cell>-r3b` (the comparators).
//!
//! * **R1 (`scatter`)**: per draw and coin the stored rows are ordered by a key of `(draw, coin, part)` ONLY; a cell refuses the first `n_c` of that order (`n_c` = the fills the cell refused of the coin-part): the cells of one draw are NESTED (spec § 6);
//! * **R2 (`block`)**: the cell's kind-4 blocks are re-placed by `blocknull::placed` at uniform random starts in the coin's active time (a function of (draw, coin, block j): the parts of one month see one pattern), the fills of the base that enter inside are refused;
//! * a draw adds the marks of the kept fills of the coins that lose a fill (the others keep the base's drawdown). Per (part, cell, pattern) the file `draws-<cell>-<r1|r2>.f64` has one row per draw: `refused, dd_p, delta $ of coin 0, 1, ...` (`dd_p` = the worst coin's MTM drawdown ex-UAIUSDT in % of its capital over ALL coins of the part;
//!   the delta of a coin = its kept money minus the base's money, $); `obs.csv` = `variant,sym,cap,fills,n_ref,net,dd` per variant and coin (`base` included; money and drawdown in $); `syms.txt` = the coin order.

use super::blocknull::{
    coin_dd_ix, fnv, in_iv, merge_iv, part_base, placed, read_f64, sm, Blk, CoinOut, FillM,
    PartBase,
};
use super::cache;
use super::cache::WinCache;
use super::io::{read_cells, read_fills, Cell, FillsFile};
use super::num::{f64_from_usize, u32_from_f64, usize_from_f64};
use super::selnull::par_map;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::time::Instant;

/// Which controls to draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    /// R2: the regime's blocks re-placed
    Block,
    /// R1: random fills, the same count per coin
    Scatter,
    Both,
}

impl Pattern {
    pub fn parse(s: &str) -> Result<Pattern> {
        match s {
            "block" => Ok(Pattern::Block),
            "scatter" => Ok(Pattern::Scatter),
            "both" => Ok(Pattern::Both),
            _ => bail!("--pattern: block | scatter | both, got {s:?}"),
        }
    }
    fn r1(self) -> bool {
        self != Pattern::Block
    }
    fn r2(self) -> bool {
        self != Pattern::Scatter
    }
}

/// What to run.
#[derive(Clone, Debug)]
pub struct Params {
    /// the walker cell of the filtered fills (`ctrl-live`)
    pub base: String,
    pub seeds: usize,
    pub seed0: u32,
    pub threads: usize,
    pub pattern: Pattern,
    /// the regime cells to draw for (empty = every plain cell of the part)
    pub only: Vec<String>,
}

/// The salts of the two controls (R1 and R2 are independent patterns).
const SALT_R1: u64 = 0x5EED_0001;
const SALT_R2: u64 = 0x5EED_0002;

/// The rank of every fill of a coin under the keys of one (draw, coin, part): `rank[i] < n` = fill `i` is among the `n` refused.
pub fn ranks_of(n: usize, seed: u64) -> Vec<usize> {
    let mut ord: Vec<(u64, usize)> = (0..n)
        .map(|i| (sm(seed ^ u64::try_from(i).unwrap_or(0)), i))
        .collect();
    ord.sort_unstable();
    let mut rank = vec![0usize; n];
    for (r, &(_, i)) in ord.iter().enumerate() {
        if let Some(x) = rank.get_mut(i) {
            *x = r;
        }
    }
    rank
}

/// The R1 order of one coin-part's stored fills for the draw `seed` (a function of the draw, the coin and the part only, spec § 6): `rank[i] < k` = fill `i` is among the `k` refused.
pub(super) fn r1_ranks(seed: u64, coin_key: u64, part_h: u64, n: usize) -> Vec<usize> {
    ranks_of(n, sm(sm(seed ^ SALT_R1) ^ coin_key) ^ part_h)
}

/// One coin of an R1 draw: the stored fills with `rank >= k` stay; the money and the MTM drawdown of the kept ones.
pub(super) fn r1_coin(
    fills: &[FillM],
    rank: &[usize],
    k: usize,
    su: &mut [f64],
    ss: &mut [f64],
) -> CoinOut {
    coin_dd_ix(fills, |ix, _| rank.get(ix).is_none_or(|&r| r >= k), su, ss)
}

/// The refused count per coin of a variant: the `refused` column of `gate-<name>.csv`, by symbol.
pub(super) fn gate_counts(
    path: &Path,
    ix: &HashMap<&str, usize>,
    n: usize,
) -> Result<Vec<(usize, usize)>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut out = vec![(0usize, 0usize); n];
    for l in text.lines().skip(1) {
        let f: Vec<&str> = l.split(',').collect();
        if let (Some(sym), Some(fl), Some(rf)) = (f.get(1), f.get(2), f.get(3)) {
            if let (Some(&i), Ok(fl), Ok(rf)) =
                (ix.get(sym), fl.parse::<usize>(), rf.parse::<usize>())
            {
                if let Some(x) = out.get_mut(i) {
                    *x = (fl, rf);
                }
            }
        }
    }
    Ok(out)
}

/// The money ($) and the MTM drawdown ($) per coin of the base cell in a walk dir.
pub(super) fn walk_obs(
    dir: &Path,
    base: &str,
    ix: &HashMap<u32, usize>,
    n: usize,
) -> Result<(Vec<f64>, Vec<f64>)> {
    let names = fs::read_to_string(dir.join("cells.txt"))
        .with_context(|| format!("read {}/cells.txt", dir.display()))?;
    let ti = names
        .lines()
        .position(|l| l == base)
        .ok_or_else(|| anyhow!("cell {base} is not in {}/cells.txt", dir.display()))?;
    let (mut net, mut dd) = (vec![0.0f64; n], vec![0.0f64; n]);
    for r in read_f64(&dir.join("m.f64"), 7)? {
        if let [c, coin, d, ..] = r.as_slice() {
            if usize_from_f64(*c) == ti {
                if let Some(x) = ix.get(&u32_from_f64(*coin)).and_then(|&i| dd.get_mut(i)) {
                    *x = *d;
                }
            }
        }
    }
    for r in read_f64(&dir.join("rows.f64"), 13)? {
        if let [c, coin, ..] = r.as_slice() {
            if *c >= 0.0 && usize_from_f64(*c) == ti {
                if let (Some(&i), Some(nb)) = (ix.get(&u32_from_f64(*coin)), r.get(9)) {
                    if let Some(x) = net.get_mut(i) {
                        *x += super::kernel::POS * nb / 1e4;
                    }
                }
            }
        }
    }
    Ok((net, dd))
}

/// The kind-4 blocks of a regime cell per coin (index of the part's coin list).
fn blocks_of(path: &Path, ix: &HashMap<u32, usize>, n: usize) -> Result<Vec<Vec<Blk>>> {
    let mut out: Vec<Vec<Blk>> = vec![Vec::new(); n];
    if !path.exists() {
        return Ok(out);
    }
    for r in read_f64(path, 5)? {
        if let [_, coin, _, start, len] = r.as_slice() {
            if let Some(&i) = ix.get(&u32_from_f64(*coin)) {
                if let Some(v) = out.get_mut(i) {
                    v.push(Blk {
                        kind: 4,
                        start: super::num::i64_from_f64(*start),
                        len: super::num::i64_from_f64(*len),
                    });
                }
            }
        }
    }
    for v in &mut out {
        v.sort_by_key(|b| b.start);
    }
    Ok(out)
}

/// The variants of a part: the stems of `fills-*.tsv` of the regime dir, sorted.
fn variants(dir: &Path) -> Result<Vec<String>> {
    let mut v: Vec<String> = fs::read_dir(dir)
        .with_context(|| format!("read dir {}", dir.display()))?
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.strip_prefix("fills-")
                .and_then(|r| r.strip_suffix(".tsv"))
                .map(str::to_string)
        })
        .collect();
    v.sort();
    Ok(v)
}

fn is_plain(name: &str) -> bool {
    !name.ends_with("-r3") && !name.ends_with("-r3b")
}

/// One part: the observed side of every variant and the draws of every plain cell.
fn one_part(
    label: &str,
    fills: &str,
    cache_path: &str,
    cells_path: &Path,
    regime: &Path,
    walk: &Path,
    out: &Path,
    p: &Params,
) -> Result<(usize, f64, f64)> {
    let cells = read_cells(cells_path)?;
    let ff = read_fills(Path::new(fills))?;
    let cw = cache::read_all(
        &mut fs::File::open(cache_path).with_context(|| format!("open {cache_path}"))?,
    )?;
    part_in(label, &ff, &cw, &cells, regime, walk, out, p)
}

/// One part from its fills and cache in memory.
pub fn part_in(
    label: &str,
    ff: &FillsFile,
    cw: &[WinCache],
    cells: &[Cell],
    regime: &Path,
    walk: &Path,
    out: &Path,
    p: &Params,
) -> Result<(usize, f64, f64)> {
    let t0 = Instant::now();
    let base_cell = cells
        .iter()
        .find(|c| c.name == p.base)
        .ok_or_else(|| anyhow!("cell {} is not in the cells file", p.base))?;
    let PartBase {
        works,
        built,
        off: _,
        ns_series,
        ms0,
        ms1,
    } = part_base(ff, cw, base_cell, p.threads)?;
    let n = works.len();
    let sym_ix: HashMap<&str, usize> = works
        .iter()
        .enumerate()
        .map(|(i, w)| (w.sym.as_str(), i))
        .collect();
    let coin_ix: HashMap<u32, usize> = works.iter().enumerate().map(|(i, w)| (w.coin, i)).collect();
    let pdir = out.join(label);
    fs::create_dir_all(&pdir)?;
    fs::write(
        pdir.join("syms.txt"),
        works
            .iter()
            .map(|w| format!("{}\n", w.sym))
            .collect::<String>(),
    )?;
    let rdir = regime.join(label);
    let mut obs = String::from("variant,sym,cap,fills,n_ref,net,dd\n");
    for ((cm, o), _) in built.iter().zip(&works) {
        let _ = writeln!(
            obs,
            "base,{},{},{},0,{},{}",
            cm.sym,
            cm.cap_pct,
            cm.fills.len(),
            o.money,
            o.dd
        );
    }
    let mut cell_names: Vec<String> = Vec::new();
    let mut nref: Vec<Vec<usize>> = Vec::new();
    let mut blocks: Vec<Vec<Vec<Blk>>> = Vec::new();
    let mut skipped = 0usize;
    for name in variants(&rdir)? {
        let wdir = walk.join(label).join(format!("fills-{name}"));
        let gate = rdir.join(format!("gate-{name}.csv"));
        if !wdir.join("m.f64").exists() || !gate.exists() {
            skipped += 1;
            continue;
        }
        let cnt = gate_counts(&gate, &sym_ix, n)?;
        let (net, dd) = walk_obs(&wdir, &p.base, &coin_ix, n)?;
        for (i, cm) in built.iter().map(|b| &b.0).enumerate() {
            let (fl, rf) = cnt.get(i).copied().unwrap_or((0, 0));
            let _ = writeln!(
                obs,
                "{name},{},{},{fl},{rf},{},{}",
                cm.sym,
                cm.cap_pct,
                net.get(i).copied().unwrap_or(0.0),
                dd.get(i).copied().unwrap_or(0.0)
            );
        }
        if is_plain(&name) && (p.only.is_empty() || p.only.contains(&name)) {
            nref.push(
                cnt.iter()
                    .zip(&built)
                    .map(|(c, b)| c.1.min(b.0.fills.len()))
                    .collect(),
            );
            blocks.push(blocks_of(
                &rdir.join(format!("blocks-{name}.f64")),
                &coin_ix,
                n,
            )?);
            cell_names.push(name);
        }
    }
    fs::write(pdir.join("obs.csv"), obs)?;
    if skipped > 0 {
        eprintln!(
            "regimenull {label}: {skipped} variants without a walk dir or a gate file skipped"
        );
    }
    let setup_s = t0.elapsed().as_secs_f64();
    let t1 = Instant::now();
    let part_h = fnv(label);
    let ncell = cell_names.len();
    let width = 2 + n;
    let uai_cap: Vec<(bool, f64)> = built.iter().map(|b| (b.0.uai, b.0.cap_pct)).collect();
    // one draw: for every cell and control a row `refused, dd_p, delta $ of every coin`
    let rows: Vec<Vec<f64>> = par_map(p.seeds, p.threads, ns_series, |d, su, ss| {
        let seed = u64::from(p.seed0.wrapping_add(u32::try_from(d).unwrap_or(0)));
        let ranks: Vec<Vec<usize>> = if p.pattern.r1() {
            built
                .iter()
                .map(|(cm, _)| r1_ranks(seed, cm.key, part_h, cm.fills.len()))
                .collect()
        } else {
            Vec::new()
        };
        let mut v: Vec<f64> = Vec::with_capacity(ncell * 2 * width);
        for ci in 0..ncell {
            for r2 in [false, true] {
                if (r2 && !p.pattern.r2()) || (!r2 && !p.pattern.r1()) {
                    continue;
                }
                let (mut refused, mut worst) = (0usize, 0.0f64);
                let mut delta: Vec<f64> = Vec::with_capacity(n);
                for (i, (cm, base)) in built.iter().enumerate() {
                    let o = if r2 {
                        let bl = blocks
                            .get(ci)
                            .and_then(|b| b.get(i))
                            .map_or(&[][..], Vec::as_slice);
                        if bl.is_empty() {
                            None
                        } else {
                            let iv =
                                merge_iv(placed(bl, seed ^ SALT_R2, cm.key, ms0, ms1, &cm.active));
                            let k = cm.fills.iter().filter(|f| in_iv(&iv, f.t_in)).count();
                            (k > 0).then(|| {
                                (k, coin_dd_ix(&cm.fills, |_, f| !in_iv(&iv, f.t_in), su, ss))
                            })
                        }
                    } else {
                        let k = nref.get(ci).and_then(|r| r.get(i)).copied().unwrap_or(0);
                        let rk = ranks.get(i).map_or(&[][..], Vec::as_slice);
                        (k > 0).then(|| (k, r1_coin(&cm.fills, rk, k, su, ss)))
                    };
                    let (dd, money) = match o {
                        Some((k, c)) => {
                            refused += k;
                            (c.dd, c.money)
                        }
                        None => (base.dd, base.money),
                    };
                    delta.push(money - base.money);
                    if let Some(&(uai, cap)) = uai_cap.get(i) {
                        if !uai && cap > 0.0 {
                            worst = worst.max(dd / cap * 100.0);
                        }
                    }
                }
                v.push(f64_from_usize(refused));
                v.push(worst);
                v.extend(delta);
            }
        }
        v
    });
    // the files: per cell and control, the draws one after the other
    for (ci, name) in cell_names.iter().enumerate() {
        let mut slot = 0usize;
        for (r2, tag) in [(false, "r1"), (true, "r2")] {
            if (r2 && !p.pattern.r2()) || (!r2 && !p.pattern.r1()) {
                continue;
            }
            let mut b: Vec<u8> = Vec::with_capacity(rows.len() * width * 8);
            for row in &rows {
                let a = (ci * (usize::from(p.pattern.r1()) + usize::from(p.pattern.r2())) + slot)
                    * width;
                for x in row.iter().skip(a).take(width) {
                    b.extend_from_slice(&x.to_le_bytes());
                }
            }
            fs::write(pdir.join(format!("draws-{name}-{tag}.f64")), b)?;
            slot += 1;
        }
    }
    println!(
        "{{\"stage\":\"regimenull-part\",\"label\":\"{label}\",\"coins\":{n},\"cells\":{ncell},\"draws\":{},\"setup_s\":{setup_s:.2},\"null_s\":{:.2}}}",
        p.seeds,
        t1.elapsed().as_secs_f64()
    );
    Ok((
        ncell * (usize::from(p.pattern.r1()) + usize::from(p.pattern.r2())) * p.seeds,
        setup_s,
        t1.elapsed().as_secs_f64(),
    ))
}

/// The run: every part of PARTS.tsv.
pub fn run(
    parts: &Path,
    cells_path: &Path,
    regime: &Path,
    walk: &Path,
    out: &Path,
    p: &Params,
) -> Result<()> {
    let t0 = Instant::now();
    let text = fs::read_to_string(parts).with_context(|| format!("read {}", parts.display()))?;
    let (mut draws, mut np) = (0usize, 0usize);
    for ln in text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let f: Vec<&str> = ln.split('\t').collect();
        let [label, fills, cache_path, ..] = f.as_slice() else {
            bail!("parts line {ln:?}: expected label, fills, cache (tab separated)");
        };
        let (n, _, _) = one_part(label, fills, cache_path, cells_path, regime, walk, out, p)?;
        draws += n;
        np += 1;
    }
    if np == 0 {
        bail!("no parts in {}", parts.display());
    }
    let wall = t0.elapsed().as_secs_f64();
    println!(
        "{{\"stage\":\"regimenull-run\",\"parts\":{np},\"part_draws\":{draws},\"threads\":{},\"wall_s\":{wall:.2},\"part_draws_per_s\":{:.0}}}",
        p.threads,
        f64_from_usize(draws) / wall.max(1e-9)
    );
    Ok(())
}
