//! TK-1125 per-coin protocol (`kb/task/TK-1125/per-coin-prereg.md`), COUNTS ONLY: no walk, no drawdown, no money is read or printed (Rust, rule В-339; the first version of step 0a was the standalone `tools/p42/tk1125/per_coin_step0a.rs`, now in `docs/archive/`).
//!
//! * `alpha-wick percoin step0 --parts PARTS.tsv --out step0.md` — step 0a: per month and part the S fills per coin (the rows of the S cell the walker kept: `how` is not -1), the end-of-tape taker closes (`how` 3), the same-side same-price overlapping pairs (В-335), the per-coin median over the parts,
//!   the rule-(i) bounds of the two directions (two months only). A part's S rows are joined to its fills by OCCURRENCE of (coin, D, src, ie): rungs of one stack fill at one print and share the key; a key whose row count differs from its fill count is NOT exactly joinable
//!   (the ladder-off dropped a rung), it is counted, and a second pair count over the exactly joined keys only (critic H9) is printed beside the first.
//! * `alpha-wick percoin blind --parts PARTS.tsv --test L1[,L2] --out DIR` — step 0b: the blind check by entry fills. The fills file of a part holds the `ctrl-live` entry rows, so its row count per coin bounds the S count (the ladder-off drops a few); per test month and per number of fit months
//!   k (the k months right before it, pooled: per part the sum over the fit months, the median over the parts) the coins fitted by rule (i) and the readable coins R (fitted and test median >= the test bar). Two bases are printed: entries everywhere, and the S counts where a part names a run dir.
//!
//! The manifest `PARTS.tsv`: one line per part, tab separated `month  s_cell  tag  fills_path  run_dir` (`-` for no S cell / no run dir; a `#` line is a comment); the months are in the order of their first line = chronological order.

use super::agg::{read_f64, ROW_COLS};
use super::io::{read_fills, FillRow, FillsFile};
use super::num::{f64_from_usize, i64_from_f64, u32_from_f64, usize_from_f64};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Clone, Debug)]
pub struct PartIn {
    pub tag: String,
    pub fills: PathBuf,
    pub dir: Option<PathBuf>,
}

#[derive(Clone, Debug)]
pub struct MonthIn {
    pub label: String,
    pub s: String,
    pub parts: Vec<PartIn>,
}

/// The manifest of the parts (see the module text).
pub fn read_manifest(path: &Path) -> Result<Vec<MonthIn>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut months: Vec<MonthIn> = Vec::new();
    for (n, ln) in text.lines().enumerate() {
        if ln.is_empty() || ln.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = ln.split('\t').collect();
        let [month, s, tag, fills, dir] = f.as_slice() else {
            bail!(
                "{}: line {}: expected 5 tab separated fields (month s_cell tag fills run_dir)",
                path.display(),
                n + 1
            );
        };
        let part = PartIn {
            tag: (*tag).to_string(),
            fills: PathBuf::from(fills),
            dir: if *dir == "-" {
                None
            } else {
                Some(PathBuf::from(dir))
            },
        };
        match months.iter_mut().find(|m| m.label == *month) {
            Some(m) => {
                if m.s != *s {
                    bail!(
                        "{}: line {}: month {month} names two S cells ({} and {s})",
                        path.display(),
                        n + 1,
                        m.s
                    );
                }
                m.parts.push(part);
            }
            None => months.push(MonthIn {
                label: (*month).to_string(),
                s: (*s).to_string(),
                parts: vec![part],
            }),
        }
    }
    Ok(months)
}

/// The median of the per-part counts (the mean of the two middle ones for an even number of parts).
pub fn median_of(v: &[usize]) -> f64 {
    let mut s = v.to_vec();
    s.sort_unstable();
    let n = s.len();
    if n == 0 {
        return 0.0;
    }
    let hi = s.get(n / 2).copied().unwrap_or(0);
    if n % 2 == 1 {
        return f64_from_usize(hi);
    }
    let lo = s.get(n / 2 - 1).copied().unwrap_or(0);
    f64_from_usize(lo + hi) / 2.0
}

fn at(v: &[usize], i: usize) -> usize {
    v.get(i).copied().unwrap_or(0)
}

/// (coin, D, src, ie): the key a fill and its rows share; the rungs of one stack fill at one print and have the same key.
type Key = (u32, u64, u64, usize);

fn fill_key(r: &FillRow) -> Key {
    (r.coin, r.d.to_bits(), r.src.to_bits(), r.ie)
}

/// One S fill for the pair check: the entry time, the exit time of the walk (`X1`), the entry engine's own exit time (`t_out0`), and its key.
#[derive(Clone, Copy)]
struct Iv {
    t_in: i64,
    x1: i64,
    t0: Option<i64>,
    key: Key,
    sd: u64,
    p_in: f64,
}

#[derive(Default)]
pub struct PartOut {
    /// S fills per coin symbol
    pub fills: BTreeMap<String, usize>,
    /// of them, closed at the end of the tape (`how` 3)
    pub how3: BTreeMap<String, usize>,
    pub same_px_pairs: usize,
    pub same_px_pairs_t0: Option<usize>,
    /// the same count over EVERY fill of the fills file (the entry engine's `ctrl-live` ledger), exit = `t_out0`
    pub file_pairs_t0: Option<usize>,
    /// the pair counts over the exactly joined keys only (H9): by X1, by `t_out0`
    pub exact_pairs: usize,
    pub exact_pairs_t0: Option<usize>,
    pub examples: Vec<String>,
    pub rows_s: usize,
    pub missing_join: usize,
    pub sample: String,
}

/// The pairs `i < j` (in entry order) of one side and one price where the later entry is before the earlier exit: `(entry, exit)` of each fill.
fn overlapping(v: &mut [(i64, i64)]) -> usize {
    v.sort_by_key(|x| x.0);
    let mut n = 0;
    for (j, b) in v.iter().enumerate() {
        n += v.iter().take(j).filter(|a| b.0 < a.1).count();
    }
    n
}

fn sym_of(ff: &FillsFile, coin: u32) -> Result<&String> {
    ff.syms
        .get(&coin)
        .ok_or_else(|| anyhow!("coin id {coin} has no symbol"))
}

/// Step 0a of one part: the S counts of `s_name` joined to the fills file by occurrence.
pub fn part(p: &PartIn, s_name: &str) -> Result<PartOut> {
    let ff = read_fills(&p.fills)?;
    let dir = p
        .dir
        .as_ref()
        .ok_or_else(|| anyhow!("{}: no run dir for an S count", p.tag))?;
    let cells = fs::read_to_string(dir.join("cells.txt"))
        .with_context(|| format!("read {}/cells.txt", dir.display()))?;
    let s_idx = cells
        .lines()
        .position(|c| c.trim() == s_name)
        .ok_or_else(|| anyhow!("{}: cell {s_name} not in cells.txt", dir.display()))?;
    let rows = read_f64(&dir.join("rows.f64"), ROW_COLS)?;
    // several rungs of one stack fill at the same print: the key is NOT unique, the rows are joined by occurrence (file order = row order inside a cell)
    let mut fm: HashMap<Key, Vec<usize>> = HashMap::new();
    for (i, r) in ff.rows.iter().enumerate() {
        fm.entry(fill_key(r)).or_default().push(i);
    }
    let mut o = PartOut::default();
    let mut seen: HashMap<Key, usize> = HashMap::new();
    let mut iv: Vec<Iv> = Vec::new();
    for r in &rows {
        let [c, coin, d, src, ie, _kx, t_out, _p_out, how, ..] = r.as_slice() else {
            continue;
        };
        if usize_from_f64(*c) != s_idx {
            continue;
        }
        o.rows_s += 1;
        let k: Key = (
            u32_from_f64(*coin),
            d.to_bits(),
            src.to_bits(),
            usize_from_f64(*ie),
        );
        let nth = *seen.entry(k).and_modify(|n| *n += 1).or_insert(1) - 1;
        let how = how.trunc();
        match fm
            .get(&k)
            .and_then(|v| v.get(nth))
            .and_then(|i| ff.rows.get(*i))
        {
            None => o.missing_join += 1,
            Some(_) if how == -1.0 => {} // a fill the ladder-off time drops: not an S fill (its place in the occurrence order is kept)
            Some(f) => {
                let sym = sym_of(&ff, f.coin)?.clone();
                *o.fills.entry(sym.clone()).or_default() += 1;
                if how == 3.0 {
                    *o.how3.entry(sym).or_default() += 1;
                }
                if o.sample.is_empty() {
                    o.sample = format!("t_in {}, exit time X1 {}", f.t_in, t_out);
                }
                iv.push(Iv {
                    t_in: f.t_in,
                    x1: i64_from_f64(*t_out),
                    t0: f.t_out0,
                    key: k,
                    sd: f.sd.to_bits(),
                    p_in: f.p_in,
                });
            }
        }
    }
    // a key whose rows and fills differ in number: the occurrence join is not exact there
    let mut nonjoin: HashSet<Key> = HashSet::new();
    for (k, v) in &fm {
        if seen.get(k).copied().unwrap_or(0) != v.len() {
            o.missing_join += 1;
            nonjoin.insert(*k);
        }
    }
    let has_t0 = ff.rows.iter().all(|r| r.t_out0.is_some());
    o.same_px_pairs = side_pairs(&iv, |x| Some(x.x1), None, &mut o.examples);
    o.same_px_pairs_t0 = has_t0.then(|| side_pairs(&iv, |x| x.t0, None, &mut Vec::new()));
    o.exact_pairs = side_pairs(&iv, |x| Some(x.x1), Some(&nonjoin), &mut Vec::new());
    o.exact_pairs_t0 = has_t0.then(|| side_pairs(&iv, |x| x.t0, Some(&nonjoin), &mut Vec::new()));
    if has_t0 {
        let mut all: HashMap<(u32, u64, u64), Vec<(i64, i64)>> = HashMap::new();
        for f in &ff.rows {
            if let Some(t0) = f.t_out0 {
                all.entry((f.coin, f.sd.to_bits(), f.p_in.to_bits()))
                    .or_default()
                    .push((f.t_in, t0));
            }
        }
        o.file_pairs_t0 = Some(all.values_mut().map(|v| overlapping(v)).sum());
    }
    Ok(o)
}

/// The same-side same-price pairs of the S fills `iv`: grouped by (coin, side, price), later entry before the earlier exit.
/// `skip` = keys left out (the not exactly joinable ones); `exit` = the exit time of a fill (None = the fill has none and is left out).
fn side_pairs(
    iv: &[Iv],
    exit: impl Fn(&Iv) -> Option<i64>,
    skip: Option<&HashSet<Key>>,
    examples: &mut Vec<String>,
) -> usize {
    let mut groups: HashMap<(u32, u64, u64), Vec<(i64, i64)>> = HashMap::new();
    for x in iv {
        if skip.is_some_and(|s| s.contains(&x.key)) {
            continue;
        }
        let Some(e) = exit(x) else { continue };
        groups
            .entry((x.key.0, x.sd, x.p_in.to_bits()))
            .or_default()
            .push((x.t_in, e));
    }
    let mut n = 0;
    let mut keys: Vec<(u32, u64, u64)> = groups.keys().copied().collect();
    keys.sort_unstable();
    for k in keys {
        let Some(v) = groups.get_mut(&k) else {
            continue;
        };
        v.sort_by_key(|x| x.0);
        for (j, b) in v.iter().enumerate() {
            for a in v.iter().take(j).filter(|a| b.0 < a.1) {
                n += 1;
                if examples.len() < 3 {
                    examples.push(format!(
                        "coin {} p {} earlier t_in {} exit {} | later t_in {}",
                        k.0,
                        f64::from_bits(k.2),
                        a.0,
                        a.1,
                        b.0
                    ));
                }
            }
        }
    }
    n
}

/// Per coin symbol: the S fills and the how-3 closes of each part.
pub type CoinTable = BTreeMap<String, (Vec<usize>, Vec<usize>)>;

pub fn coin_table(outs: &[PartOut]) -> CoinTable {
    let n = outs.len();
    let mut coins: CoinTable = BTreeMap::new();
    for (pi, o) in outs.iter().enumerate() {
        for (sym, c) in &o.fills {
            if let Some(slot) = coins
                .entry(sym.clone())
                .or_insert_with(|| (vec![0; n], vec![0; n]))
                .0
                .get_mut(pi)
            {
                *slot = *c;
            }
        }
        for (sym, c) in &o.how3 {
            if let Some(slot) = coins
                .entry(sym.clone())
                .or_insert_with(|| (vec![0; n], vec![0; n]))
                .1
                .get_mut(pi)
            {
                *slot = *c;
            }
        }
    }
    coins
}

fn month_section(s: &mut String, m: &MonthIn, outs: &[PartOut], coins: &CoinTable) {
    let _ = writeln!(
        s,
        "## Month {} (S cell `{}`, {} parts)\n",
        m.label,
        m.s,
        outs.len()
    );
    let _ = writeln!(s, "| part | S fills | S cell rows | how-3 closes | same-price pairs, S rows (stack end X1) | same-price pairs, S rows (engine `t_out0`) | same-price pairs, all fills of the file (`t_out0`) | keys not joinable (rows removed by the ladder-off) | sample (units check) |\n|---|---|---|---|---|---|---|---|---|");
    let (mut tf, mut t3, mut tp) = (0, 0, 0);
    for (p, o) in m.parts.iter().zip(outs) {
        let sf: usize = o.fills.values().sum();
        let s3: usize = o.how3.values().sum();
        tf += sf;
        t3 += s3;
        tp += o.same_px_pairs;
        let na = |v: Option<usize>| v.map_or("n/a".to_string(), |x| x.to_string());
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            p.tag,
            sf,
            o.rows_s,
            s3,
            o.same_px_pairs,
            na(o.same_px_pairs_t0),
            na(o.file_pairs_t0),
            o.missing_join,
            o.sample
        );
        for e in &o.examples {
            let _ = writeln!(s, "<!-- example {}: {e} -->", p.tag);
        }
    }
    let _ = writeln!(
        s,
        "| **total** | **{tf}** | | **{t3}** | **{tp}** | | | | |\n"
    );
    let meds: Vec<f64> = coins.values().map(|(f, _)| median_of(f)).collect();
    let ge = |t: f64| meds.iter().filter(|m| **m >= t).count();
    let mut mv = meds.clone();
    mv.sort_by(f64::total_cmp);
    let mean = mv.iter().sum::<f64>() / f64_from_usize(mv.len().max(1));
    let medn = if mv.is_empty() {
        0.0
    } else if mv.len() % 2 == 1 {
        mv.get(mv.len() / 2).copied().unwrap_or(0.0)
    } else {
        (mv.get(mv.len() / 2 - 1).copied().unwrap_or(0.0)
            + mv.get(mv.len() / 2).copied().unwrap_or(0.0))
            / 2.0
    };
    let _ = writeln!(s, "Coins with ≥ 1 S fill in some part: **{}**. Per-coin median over the 8 parts of S fills: mean {mean:.1}, median {medn:.1}, max {:.1}. Coins with median ≥ 15: **{}**, ≥ 12: {}, ≥ 10: {}, ≥ 8: {}, ≥ 5: **{}**, ≥ 1: {}.", coins.len(), mv.last().copied().unwrap_or(0.0), ge(15.0), ge(12.0), ge(10.0), ge(8.0), ge(5.0), ge(1.0));
    let bins = [
        (0.0, 5.0),
        (5.0, 15.0),
        (15.0, 25.0),
        (25.0, 50.0),
        (50.0, f64::INFINITY),
    ];
    let names = ["< 5", "5 – 14.5", "15 – 24.5", "25 – 49.5", "≥ 50"];
    let _ = write!(s, "Distribution of the median (coins): ");
    for (b, nm) in bins.iter().zip(names) {
        let _ = write!(
            s,
            "{nm}: {}; ",
            meds.iter().filter(|m| **m >= b.0 && **m < b.1).count()
        );
    }
    let _ = writeln!(s, "\n");
    let any3: Vec<(&String, usize, usize)> = coins
        .iter()
        .filter(|(_, (_, h))| h.iter().sum::<usize>() > 0)
        .map(|(sym, (f, h))| (sym, h.iter().sum(), f.iter().sum()))
        .collect();
    let share10 = any3
        .iter()
        .filter(|(_, h, f)| f64_from_usize(*h) >= 0.10 * f64_from_usize(*f))
        .count();
    let _ = writeln!(s, "How-3 (end-of-tape taker) closes of S: **{t3}** of {tf} S fills over the parts; coins with ≥ 1: **{}**; coins with how-3 ≥ 10 % of their own S fills: **{share10}**.\n", any3.len());
    if !any3.is_empty() {
        let mut top = any3.clone();
        top.sort_by_key(|x| std::cmp::Reverse(x.1));
        let _ = write!(
            s,
            "Top coins by how-3 closes over the parts (how-3 / S fills): "
        );
        for (sym, h, f) in top.iter().take(12) {
            let _ = write!(s, "{sym} {h}/{f}; ");
        }
        let _ = writeln!(s, "\n");
    }
}

fn directions(s: &mut String, months: &[MonthIn], med: &[CoinTable]) {
    let _ = writeln!(
        s,
        "## Directions: upper bounds from rule (i) alone (no dd, no money, no n_aff)\n"
    );
    let _ = writeln!(s, "| direction | rule (i) minimum M | fit month | test month | fitted by rule (i): median ≥ M in the fit month | of them with ≥ 1 S fill in the test month | of them with test median ≥ 5 (the readable bound of R) |\n|---|---|---|---|---|---|---|");
    let m8 = |c: &CoinTable, sym: &str| c.get(sym).map_or(0.0, |(f, _)| median_of(f));
    for m_min in [15.0f64, 10.0] {
        for (fi, ti) in [(1usize, 0usize), (0, 1)] {
            let (Some(fm), Some(tm), Some(fl), Some(tl)) =
                (med.get(fi), med.get(ti), months.get(fi), months.get(ti))
            else {
                continue;
            };
            let fitted: Vec<&String> = fm.keys().filter(|k| m8(fm, k) >= m_min).collect();
            let in_test = fitted.iter().filter(|k| tm.contains_key(**k)).count();
            let r5 = fitted.iter().filter(|k| m8(tm, k) >= 5.0).count();
            let _ = writeln!(
                s,
                "| {} → {} | {}{} | {} | {} | {} | {} | {} |",
                fl.label,
                tl.label,
                m_min,
                if m_min == 15.0 {
                    " (as frozen)"
                } else {
                    " (sensitivity only)"
                },
                fl.label,
                tl.label,
                fitted.len(),
                in_test,
                r5
            );
        }
    }
    let both = match (med.first(), med.get(1)) {
        (Some(a), Some(b)) => a.keys().filter(|k| b.contains_key(*k)).count(),
        _ => 0,
    };
    let _ = writeln!(s, "\nCoins with ≥ 1 S fill in both months: **{both}**.");
}

/// The report of step 0a: everything before the heading `## Same-price pairs over exactly joined keys` is the report of the standalone tool of v3, line for line.
pub fn step0_report(months: &[MonthIn], outs: &[Vec<PartOut>]) -> String {
    let mut s = String::from(
        "# TK-1125 per-coin step 0a: counts of the stored S rows (no dd, no money)\n\n",
    );
    let mut med: Vec<CoinTable> = Vec::new();
    for (m, o) in months.iter().zip(outs) {
        let coins = coin_table(o);
        month_section(&mut s, m, o, &coins);
        med.push(coins);
    }
    if months.len() == 2 {
        directions(&mut s, months, &med);
    }
    let _ = writeln!(s, "\n## Same-price pairs over exactly joined keys\n\nThe pair check of the tables above joins an S row to its fill by occurrence inside a key; a key whose row count differs from its fill count is joined by occurrence anyway (not exactly). Here the keys that are not exactly joinable are left out (critic H9).\n");
    let _ = writeln!(
        s,
        "| month | part | pairs, stack end X1 | pairs, engine `t_out0` |\n|---|---|---|---|"
    );
    for (m, o) in months.iter().zip(outs) {
        for (p, x) in m.parts.iter().zip(o) {
            let _ = writeln!(
                s,
                "| {} | {} | {} | {} |",
                m.label,
                p.tag,
                x.exact_pairs,
                x.exact_pairs_t0
                    .map_or("n/a".to_string(), |v| v.to_string())
            );
        }
    }
    s
}

pub fn step0(parts: &Path, out: &Path) -> Result<()> {
    let t0 = Instant::now();
    let months = read_manifest(parts)?;
    let mut outs: Vec<Vec<PartOut>> = Vec::new();
    for m in &months {
        outs.push(
            m.parts
                .iter()
                .map(|p| part(p, &m.s))
                .collect::<Result<_>>()?,
        );
    }
    let text = step0_report(&months, &outs);
    fs::write(out, &text).with_context(|| format!("write {}", out.display()))?;
    println!(
        "{{\"cmd\":\"percoin step0\",\"months\":{},\"out\":\"{}\",\"wall_ms\":{}}}",
        months.len(),
        out.display(),
        t0.elapsed().as_millis()
    );
    Ok(())
}

// ----------------------------------------------------------------------------------------------------------------------------------------------------------
// step 0b: the blind check by entry fills
// ----------------------------------------------------------------------------------------------------------------------------------------------------------

/// Fills per coin symbol and part of one month.
#[derive(Clone, Debug, Default)]
pub struct Counts {
    pub coins: BTreeMap<String, Vec<usize>>,
    pub n_parts: usize,
}

impl Counts {
    pub fn total(&self) -> usize {
        self.coins.values().map(|v| v.iter().sum::<usize>()).sum()
    }
    pub fn median(&self, sym: &str) -> f64 {
        self.coins.get(sym).map_or(0.0, |v| median_of(v))
    }
}

/// The entry fills per coin and part: the rows of each part's fills file.
pub fn entry_counts(m: &MonthIn) -> Result<Counts> {
    let n = m.parts.len();
    let mut c = Counts {
        coins: BTreeMap::new(),
        n_parts: n,
    };
    for (pi, p) in m.parts.iter().enumerate() {
        let ff = read_fills(&p.fills)?;
        for r in &ff.rows {
            let sym = sym_of(&ff, r.coin)?;
            if let Some(slot) = c
                .coins
                .entry(sym.clone())
                .or_insert_with(|| vec![0; n])
                .get_mut(pi)
            {
                *slot += 1;
            }
        }
    }
    Ok(c)
}

/// The S counts of a month from its step-0a part outputs.
pub fn s_counts(outs: &[PartOut]) -> Counts {
    let t = coin_table(outs);
    Counts {
        n_parts: outs.len(),
        coins: t.into_iter().map(|(k, (f, _))| (k, f)).collect(),
    }
}

/// The bars of the blind check (the v3 bars, unchanged): rule (i) minimum on the pooled fit, the test bar of a readable coin, the counts the direction needs.
#[derive(Clone, Copy, Debug)]
pub struct BlindParams {
    pub min_fit: f64,
    pub min_test: f64,
    pub need_fit: usize,
    pub need_r: usize,
    /// a fit median at or above this value is also counted (the entries bound the S count from above: the S fills of the stored months are 98.9 % of the entries in B)
    pub shaved: f64,
}

impl Default for BlindParams {
    fn default() -> Self {
        Self {
            min_fit: 15.0,
            min_test: 5.0,
            need_fit: 20,
            need_r: 10,
            shaved: 15.5,
        }
    }
}

/// Per part the sum of the counts of the fit months of one coin, then the median over the parts.
pub fn pooled_median(fit: &[&Counts], sym: &str) -> f64 {
    let n = fit.first().map_or(0, |c| c.n_parts);
    let sums: Vec<usize> = (0..n)
        .map(|p| {
            fit.iter()
                .map(|c| c.coins.get(sym).map_or(0, |v| at(v, p)))
                .sum()
        })
        .collect();
    median_of(&sums)
}

/// The number of fit months in which the coin has at least one fill.
fn months_with_fills(fit: &[&Counts], sym: &str) -> usize {
    fit.iter()
        .filter(|c| c.coins.get(sym).is_some_and(|v| v.iter().any(|x| *x > 0)))
        .count()
}

/// The parts (a month, a base, a phase) of the fit months in which the coin has at least one fill: the only parts where a lever can show a gain.
fn informative_parts(fit: &[&Counts], sym: &str) -> usize {
    fit.iter()
        .map(|c| {
            c.coins
                .get(sym)
                .map_or(0, |v| v.iter().filter(|x| **x > 0).count())
        })
        .sum()
}

/// Can the coin's pick bar be met at all (critic J1)? The bar is the v3 share 5 of 8 over the parts of the fit months in which the coin has a fill: n_m(x) months, 5 n_m(x) of 8 n_m(x) parts.
/// A part with no fill of the coin has no gain, so the coin needs at least that many informative parts.
pub fn pick_parts_needed(n_parts: usize, n_m: usize) -> usize {
    (5 * n_parts * n_m).div_ceil(8)
}

pub fn is_pickable(fit: &[&Counts], sym: &str) -> bool {
    let n_m = months_with_fills(fit, sym);
    let n_parts = fit.first().map_or(0, |c| c.n_parts);
    n_m > 0 && informative_parts(fit, sym) >= pick_parts_needed(n_parts, n_m)
}

#[derive(Clone, Debug)]
pub struct BlindRow {
    pub k: usize,
    pub fit_first: String,
    pub fit_last: String,
    pub n_fit: usize,
    pub r: usize,
    pub n_fit_shaved: usize,
    pub r_shaved: usize,
    /// the readable coins whose pick bar can be met (J1): informative parts >= 5 n_m(x)
    pub r_pick: usize,
    pub r_pick_shaved: usize,
    /// every coin of the test month with the test median at the bar (fitted or not)
    pub test_ge: usize,
    pub reached: bool,
    pub reached_shaved: bool,
    /// the readable coins by the number of fit months with a fill, index = months
    pub coverage: Vec<usize>,
}

/// The universe of coins of a set of months.
fn universe(sets: &[&Counts]) -> Vec<String> {
    let mut u: Vec<String> = sets.iter().flat_map(|c| c.coins.keys().cloned()).collect();
    u.sort();
    u.dedup();
    u
}

/// The rows k = 1 ..= (months before the test month) of one test month; `basis[i]` = the counts of month i, in time order, `labels[i]` its name.
pub fn blind_rows(
    basis: &[&Counts],
    labels: &[String],
    t: usize,
    p: &BlindParams,
) -> Vec<BlindRow> {
    let Some(test) = basis.get(t) else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    for k in 1..=t {
        let Some(fit) = basis.get(t - k..t) else {
            continue;
        };
        let u = universe(basis.get(t - k..=t).unwrap_or(&[]));
        let (mut nf, mut r, mut nfs, mut rs, mut cov) = (0, 0, 0, 0, vec![0usize; k + 1]);
        let (mut rp, mut rsp) = (0, 0);
        for sym in &u {
            let fm = pooled_median(fit, sym);
            let readable = test.median(sym) >= p.min_test;
            let pickable = is_pickable(fit, sym);
            if fm >= p.min_fit {
                nf += 1;
                if readable {
                    r += 1;
                    if pickable {
                        rp += 1;
                    }
                    if let Some(c) = cov.get_mut(months_with_fills(fit, sym)) {
                        *c += 1;
                    }
                }
            }
            if fm >= p.shaved {
                nfs += 1;
                if readable {
                    rs += 1;
                    if pickable {
                        rsp += 1;
                    }
                }
            }
        }
        rows.push(BlindRow {
            k,
            fit_first: labels.get(t - k).cloned().unwrap_or_default(),
            fit_last: labels.get(t - 1).cloned().unwrap_or_default(),
            n_fit: nf,
            r,
            n_fit_shaved: nfs,
            r_shaved: rs,
            r_pick: rp,
            r_pick_shaved: rsp,
            test_ge: test
                .coins
                .keys()
                .filter(|s| test.median(s) >= p.min_test)
                .count(),
            reached: nf >= p.need_fit && rp >= p.need_r,
            reached_shaved: nfs >= p.need_fit && rsp >= p.need_r,
            coverage: cov,
        });
    }
    rows
}

fn month_stats_line(label: &str, basis: &str, c: &Counts) -> String {
    let meds: Vec<f64> = c.coins.keys().map(|s| c.median(s)).collect();
    let ge = |t: f64| meds.iter().filter(|m| **m >= t).count();
    let mut mv = meds.clone();
    mv.sort_by(f64::total_cmp);
    let mean = mv.iter().sum::<f64>() / f64_from_usize(mv.len().max(1));
    let medn = if mv.is_empty() {
        0.0
    } else if mv.len() % 2 == 1 {
        mv.get(mv.len() / 2).copied().unwrap_or(0.0)
    } else {
        (mv.get(mv.len() / 2 - 1).copied().unwrap_or(0.0)
            + mv.get(mv.len() / 2).copied().unwrap_or(0.0))
            / 2.0
    };
    format!(
        "| {label} | {basis} | {} | {} | {mean:.1} / {medn:.1} | {} | {} | {} |",
        c.coins.len(),
        c.total(),
        ge(15.0),
        ge(10.0),
        ge(5.0)
    )
}

fn blind_table(
    s: &mut String,
    title: &str,
    basis: &[&Counts],
    labels: &[String],
    t: usize,
    p: &BlindParams,
) {
    let rows = blind_rows(basis, labels, t, p);
    let test = labels.get(t).map_or("", String::as_str);
    let _ = writeln!(s, "### Test month {test} — {title}\n");
    let _ = writeln!(s, "| k | fit months (UTC days) | fitted by rule (i) (pooled median ≥ {}) | readable (fitted, test median ≥ {}) | readable and pickable (informative parts ≥ 5 n_m(x)) = the bound of \\|R\\| | the same at a pooled median ≥ {} | coins of the test month with test median ≥ {} (fitted or not) | bar {} fitted and {} pickable readable | bound of \\|R\\| added by this month |\n|---|---|---|---|---|---|---|---|---|", p.min_fit, p.min_test, p.shaved, p.min_test, p.need_fit, p.need_r);
    let mut prev = 0usize;
    let mut first: Option<usize> = None;
    for r in &rows {
        if r.reached && first.is_none() {
            first = Some(r.k);
        }
        let _ = writeln!(
            s,
            "| {} | {} … {} | {} | {} | {} | {} fitted, {} pickable readable | {} | {}{} | {:+} |",
            r.k,
            r.fit_first,
            r.fit_last,
            r.n_fit,
            r.r,
            r.r_pick,
            r.n_fit_shaved,
            r.r_pick_shaved,
            r.test_ge,
            if r.reached {
                "**reached**"
            } else {
                "not reached"
            },
            if r.reached && !r.reached_shaved {
                " (not at the shaved median)"
            } else {
                ""
            },
            isize::try_from(r.r_pick).unwrap_or(0) - isize::try_from(prev).unwrap_or(0)
        );
        prev = r.r_pick;
    }
    match first {
        Some(k) => {
            let _ = writeln!(s, "\nFirst k that reaches the bar: **{k}**.\n");
        }
        None => {
            let _ = writeln!(
                s,
                "\nNo k reaches the bar ({} months before the test month).\n",
                rows.len()
            );
        }
    }
    if let Some(r) = first.and_then(|k| rows.get(k - 1)).or(rows.last()) {
        let cov: Vec<String> = r
            .coverage
            .iter()
            .enumerate()
            .map(|(m, n)| format!("{m} of {}: {n}", r.k))
            .collect();
        let _ = writeln!(
            s,
            "Coverage of the readable coins at k = {} (fit months with ≥ 1 fill): {}.\n",
            r.k,
            cov.join("; ")
        );
    }
}

/// The per-coin csv of one test month: the test medians and the pooled fit medians for every k, on the entry basis and on the mixed basis.
fn coins_csv(e: &[&Counts], m: &[&Counts], t: usize) -> String {
    let u = universe(e);
    let mut s = String::from("coin,test_median_entries,test_median_mixed");
    for k in 1..=t {
        let _ = write!(
            s,
            ",fit_median_entries_k{k},fit_median_mixed_k{k},fit_months_with_fills_k{k},fit_parts_with_fills_k{k},pickable_k{k}"
        );
    }
    s.push('\n');
    for sym in &u {
        let test_e = e.get(t).map_or(0.0, |c| c.median(sym));
        let test_m = m.get(t).map_or(0.0, |c| c.median(sym));
        if test_e == 0.0
            && test_m == 0.0
            && (1..=t).all(|k| pooled_median(e.get(t - k..t).unwrap_or(&[]), sym) == 0.0)
        {
            continue;
        }
        let _ = write!(s, "{sym},{test_e},{test_m}");
        for k in 1..=t {
            let fe = e.get(t - k..t).unwrap_or(&[]);
            let fm = m.get(t - k..t).unwrap_or(&[]);
            let _ = write!(
                s,
                ",{},{},{},{},{}",
                pooled_median(fe, sym),
                pooled_median(fm, sym),
                months_with_fills(fe, sym),
                informative_parts(fe, sym),
                u8::from(is_pickable(fe, sym))
            );
        }
        s.push('\n');
    }
    s
}

/// Step 0b over the manifest's months (time order): the report text and one csv per test month.
pub fn blind_report(
    labels: &[String],
    entries: &[Counts],
    s_based: &[Option<Counts>],
    tests: &[String],
    p: &BlindParams,
) -> Result<(String, Vec<(String, String)>)> {
    let mut md = String::from("# TK-1125 per-coin step 0b: the blind check by entry fills (counts only: no walk, no dd, no money)\n\n");
    md.push_str("Per part the entry fills of a coin are the rows of the part's fills file (the `ctrl-live` entry rows of the entry engine); they bound the S fills from above (the ladder-off drops a few). Fit months of a test month = the k months right before it, pooled: per part the sum over the fit months, the median over the 8 parts. «mixed» = the S counts of the stored walks where a month has them, the entry counts elsewhere.\n\n");
    let _ = writeln!(md, "## Months\n\n| month (UTC days) | basis | coins with ≥ 1 fill | fills over the parts | per-coin median: mean / median | coins median ≥ 15 | ≥ 10 | ≥ 5 |\n|---|---|---|---|---|---|---|---|");
    for (i, l) in labels.iter().enumerate() {
        if let Some(e) = entries.get(i) {
            let _ = writeln!(md, "{}", month_stats_line(l, "entries", e));
        }
        if let Some(Some(sc)) = s_based.get(i) {
            let _ = writeln!(md, "{}", month_stats_line(l, "S (stored walk)", sc));
            if let Some(e) = entries.get(i) {
                let ratio = f64_from_usize(sc.total()) / f64_from_usize(e.total().max(1));
                let lost = e
                    .coins
                    .keys()
                    .filter(|k| e.median(k) >= p.min_fit && sc.median(k) < p.min_fit)
                    .count();
                let _ = writeln!(md, "| {l} | S / entries | | {:.4} | | coins with entry median ≥ {} and S median below it: {lost} | | |", ratio, p.min_fit);
            }
        }
    }
    md.push('\n');
    let e_refs: Vec<&Counts> = entries.iter().collect();
    let mixed: Vec<Counts> = entries
        .iter()
        .enumerate()
        .map(|(i, e)| {
            s_based
                .get(i)
                .and_then(Clone::clone)
                .unwrap_or_else(|| e.clone())
        })
        .collect();
    let m_refs: Vec<&Counts> = mixed.iter().collect();
    let mut csvs = Vec::new();
    for tl in tests {
        let t = labels
            .iter()
            .position(|l| l == tl)
            .ok_or_else(|| anyhow!("test month {tl} is not in the manifest"))?;
        if t == 0 {
            bail!("test month {tl} is the first month: no fit month before it");
        }
        blind_table(
            &mut md,
            "entries everywhere (an upper bound of the S counts)",
            &e_refs,
            labels,
            t,
            p,
        );
        blind_table(
            &mut md,
            "mixed (S where stored, entries elsewhere)",
            &m_refs,
            labels,
            t,
            p,
        );
        csvs.push((
            format!("blind-coins-{tl}.csv"),
            coins_csv(&e_refs, &m_refs, t),
        ));
    }
    Ok((md, csvs))
}

pub fn blind(parts: &Path, tests: &[String], out: &Path, p: &BlindParams) -> Result<()> {
    let t0 = Instant::now();
    let months = read_manifest(parts)?;
    fs::create_dir_all(out).with_context(|| format!("create {}", out.display()))?;
    let mut entries = Vec::new();
    let mut s_based = Vec::new();
    for m in &months {
        entries.push(entry_counts(m)?);
        let has_s = m.s != "-" && !m.s.is_empty() && m.parts.iter().all(|x| x.dir.is_some());
        s_based.push(if has_s {
            let outs: Vec<PartOut> = m
                .parts
                .iter()
                .map(|x| part(x, &m.s))
                .collect::<Result<_>>()?;
            Some(s_counts(&outs))
        } else {
            None
        });
    }
    let n0 = entries.first().map_or(0, |c| c.n_parts);
    if entries.iter().any(|c| c.n_parts != n0) {
        bail!("the months have different numbers of parts");
    }
    let labels: Vec<String> = months.iter().map(|m| m.label.clone()).collect();
    let (md, csvs) = blind_report(&labels, &entries, &s_based, tests, p)?;
    fs::write(out.join("step0b-counts.md"), &md).context("write step0b-counts.md")?;
    for (name, text) in &csvs {
        fs::write(out.join(name), text).with_context(|| format!("write {name}"))?;
    }
    println!(
        "{{\"cmd\":\"percoin blind\",\"months\":{},\"tests\":{},\"out\":\"{}\",\"wall_ms\":{}}}",
        months.len(),
        tests.len(),
        out.display(),
        t0.elapsed().as_millis()
    );
    Ok(())
}
