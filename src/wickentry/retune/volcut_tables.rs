//! TK-1125 volatility cut-off study, the last Python that computed, moved into Rust (В-339; verifier RETURN 21.12.2026, third return):
//!
//! * [`cmd_natr_tables`]: tables 1 and 3 of the form scan (the medians over the 4 phases of every count and dollar column, the lowest and highest phase of S, S and Z as % of D0) (replaces `volcut_natr_tables.py`);
//! * [`cmd_cells`]: the cell files of the label run and the one-axis profiles, `levels.tsv` and the counts of `trials.txt`: the cell ids, the dedupe of base strings (replaces `volcut_cells.py`);
//! * [`month_ms`]: the two UTC millisecond bounds of a calendar month (the inline `python3 -c` of `run_volcut.sh`).
//!
//! The output is byte-equal to what the scripts wrote: the number formats and the `median` of Python come from `volcut.rs`; Python's `min` / `max` keep their rule for an unknown value ([`py_min`], [`py_max`]).

use super::natr::{days_from_civil, MONTHS};
use super::volcut::{fld, fo, int, median, num, write_file, write_lines, Tsv, MN};
use super::volcut_reduce::T1;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

const D0: f64 = 10_000.0;
const DAY_MS: i64 = 86_400_000;

/// The script's `num`: unknown when the text is no number.
fn numo(s: &str) -> f64 {
    num(s).unwrap_or(f64::NAN)
}

/// The script's `med`: the median of the known values; unknown when none is known.
pub fn med_known(v: &[f64]) -> f64 {
    let k: Vec<f64> = v.iter().copied().filter(|x| !x.is_nan()).collect();
    median(&k)
}

/// Python's `min` of a list: the first item stays unless a later one is smaller (an unknown first item stays, an unknown later one never wins); unknown for an empty list.
pub fn py_min(v: &[f64]) -> f64 {
    let mut it = v.iter().copied();
    let Some(mut m) = it.next() else {
        return f64::NAN;
    };
    for x in it {
        if x < m {
            m = x;
        }
    }
    m
}

/// Python's `max` of a list, the same rule as [`py_min`].
pub fn py_max(v: &[f64]) -> f64 {
    let mut it = v.iter().copied();
    let Some(mut m) = it.next() else {
        return f64::NAN;
    };
    for x in it {
        if x > m {
            m = x;
        }
    }
    m
}

/// A value in % of D0 (the script's `x / D0 * 100`, in that order).
pub fn pct_of_d0(x: f64) -> f64 {
    x / D0 * 100.0
}

/// A column of the file by name.
fn cols(t: &Tsv, names: &[&str]) -> Result<Vec<usize>> {
    names.iter().map(|n| t.col(n)).collect()
}

fn at(v: &[usize], i: usize) -> usize {
    v.get(i).copied().unwrap_or(0)
}

// ---------------------------------------------------------------------------------------------------------------------------------
// tables 1 and 3

pub struct TablesArgs {
    /// the scan directory (`forms-detail-<class>.tsv`, `forms-<class>.tsv`)
    pub scan: PathBuf,
    pub out: PathBuf,
    /// window sets (default `i,open,ii,iii,iv`)
    pub classes: Vec<String>,
}

/// The detail columns of table 1, in the order the line prints them.
const DETAIL: [&str; 9] = [
    "kept_n",
    "thrown_n",
    "kept_net",
    "thrown_net",
    "kept_wr",
    "thrown_wr",
    "dd_whole",
    "dd_kept",
    "S_per30d",
];

/// Table 1 of one class: per centre, form and calendar month, the medians over the phases.
pub(super) fn table1(cls: &str, det: &Tsv) -> Result<Vec<String>> {
    let (cc, cf, cm) = (det.col("centre")?, det.col("form")?, det.col("month")?);
    let dk = cols(det, &DETAIL)?;
    let k = |i: usize| at(&dk, i);
    let centres: BTreeSet<&str> = det.rows.iter().map(|r| fld(r, cc)).collect();
    let mut md = vec![
        format!("## Table 1, class {cls}: his edges 0.5 / 1 / 1.5 / 2 % of the price (NATR3 at the first fill)\n"),
        "Units: % of the price; positions = counts; net in $ (D0 = 10 000 $); win rate in % of positions; month drawdown in $ from 0 at each month start; S = $ the cut saves per 30 days, in % of D0, median phase (lowest .. highest phase). Medians over the 4 phases for counts and $.\n".to_string(),
    ];
    for c in centres {
        md.push(format!("\n### centre {c}, class {cls}\n"));
        md.push("| form | month | positions kept / thrown | net $ kept / thrown | win rate % kept / thrown | month dd $ whole / kept | S % of D0 per 30 d (low .. high phase) |".to_string());
        md.push("|---|---|---|---|---|---|---|".to_string());
        for form in T1 {
            for (m, name) in MONTHS.iter().zip(MN) {
                let sel: Vec<&Vec<String>> = det
                    .rows
                    .iter()
                    .filter(|r| fld(r, cc) == c && fld(r, cf) == form && fld(r, cm) == *m)
                    .collect();
                if sel.is_empty() {
                    continue;
                }
                let g = |i: usize| {
                    let v: Vec<f64> = sel.iter().map(|r| numo(fld(r, k(i)))).collect();
                    med_known(&v)
                };
                let s: Vec<f64> = sel.iter().map(|r| pct_of_d0(numo(fld(r, k(8))))).collect();
                md.push(format!(
                    "| {form} | {name} | {} / {} | {} / {} | {} / {} | {} / {} | {} ({} .. {}) |",
                    fo(g(0), 0),
                    fo(g(1), 0),
                    fo(g(2), 0),
                    fo(g(3), 0),
                    fo(g(4), 1),
                    fo(g(5), 1),
                    fo(g(6), 0),
                    fo(g(7), 0),
                    fo(med_known(&s), 2),
                    fo(py_min(&s), 2),
                    fo(py_max(&s), 2),
                ));
            }
        }
    }
    Ok(md)
}

/// Table 3 of one class: the 44 forms a centre, Z per phase, the re-deal count, the rules a - f and the label words.
pub(super) fn table3(cls: &str, fm: &Tsv) -> Result<Vec<String>> {
    let cc = fm.col("centre")?;
    let zph: Vec<usize> = (0..4)
        .map(|i| fm.col(&format!("z_ph{i}")))
        .collect::<Result<_>>()?;
    let c = cols(
        fm,
        &[
            "form",
            "z_med",
            "zp_med",
            "beat_z_of",
            "beat_zp_of",
            "nbr_min_z",
            "a",
            "b",
            "c",
            "d",
            "e",
            "f",
            "label_loss",
            "label_dd",
        ],
    )?;
    let ruler = fm.col("below_ruler_resolution").ok();
    let g = |i: usize| at(&c, i);
    let centres: BTreeSet<&str> = fm.rows.iter().map(|r| fld(r, cc)).collect();
    let mut md = vec![
        format!("## Table 3, class {cls}: the 44 forms (Z = the lowest month of S, % of D0 per 30 days; re-deal count = re-deals of 1 000 whose largest median-phase Z is below the form's)\n"),
        "Label words are given on class i and the open set only (PS-1434 W); letters a - f are the read rule of PS-1433 Part 1 (a: Z > 0 in 4 of 4 phases; b: re-deal count >= 975; c: one-step neighbours Z > 0; d: >= 2 of 3 centres; e: leave one month out; f: engine cell). `-` = no label on this window set.\n".to_string(),
    ];
    for cen in centres {
        md.push(format!("\n### centre {cen}, class {cls}\n"));
        md.push("| form | Z per phase (% of D0 / 30 d) | Z median | Z' median | re-deal Z / Z' (of 1 000) | nbr min Z | a b c d e f | label (loss) | label (drawdown) | ruler |".to_string());
        md.push("|---|---|---|---|---|---|---|---|---|---|".to_string());
        for r in fm.rows.iter().filter(|r| fld(r, cc) == cen) {
            let zs: Vec<String> = zph
                .iter()
                .map(|&i| fo(pct_of_d0(numo(fld(r, i))), 2))
                .collect();
            md.push(format!(
                "| {} | {} | {} | {} | {} / {} | {} | {} {} {} {} {} {} | {} | {} | {} |",
                fld(r, g(0)),
                zs.join(" / "),
                fo(pct_of_d0(numo(fld(r, g(1)))), 2),
                fo(numo(fld(r, g(2))), 2),
                fld(r, g(3)),
                fld(r, g(4)),
                fo(pct_of_d0(numo(fld(r, g(5)))), 2),
                fld(r, g(6)),
                fld(r, g(7)),
                fld(r, g(8)),
                fld(r, g(9)),
                fld(r, g(10)),
                fld(r, g(11)),
                fld(r, g(12)),
                fld(r, g(13)),
                ruler.map_or("", |i| fld(r, i)),
            ));
        }
    }
    Ok(md)
}

pub fn cmd_natr_tables(a: &TablesArgs) -> Result<()> {
    std::fs::create_dir_all(&a.out)?;
    let classes: Vec<String> = if a.classes.is_empty() {
        ["i", "open", "ii", "iii", "iv"]
            .iter()
            .map(|s| (*s).to_string())
            .collect()
    } else {
        a.classes.clone()
    };
    for cls in &classes {
        let detail = a.scan.join(format!("forms-detail-{cls}.tsv"));
        if !detail.exists() {
            continue;
        }
        let det = Tsv::read(&detail)?;
        write_lines(&a.out, &format!("table1-{cls}.md"), &table1(cls, &det)?)?;
        let fm = Tsv::read(&a.scan.join(format!("forms-{cls}.tsv")))?;
        write_lines(&a.out, &format!("table3-{cls}.md"), &table3(cls, &fm)?)?;
        println!("tables for class {cls}");
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the cell files

/// The one-axis profiles of the study: (name, token, levels). One axis at a time, never crossed.
pub const AXES: [(&str, &str, &[&str]); 3] = [
    (
        "S-A",
        "topn",
        &["5", "10", "15", "20", "25", "30", "40", "60", "1000"],
    ),
    (
        "S-B",
        "rg",
        &["0", "1", "1.25", "1.5", "1.75", "2", "2.5", "3", "4"],
    ),
    ("S-K5", "sf", &["0.0001", "0.0002", "0.0004", "0.0008"]),
];

pub struct CellsArgs {
    pub out: PathBuf,
    /// `name=<cells.tsv>:<cell id>`, one per centre
    pub centres: Vec<String>,
}

/// One centre's `levels.tsv` line.
pub struct Level {
    pub centre: String,
    pub axis: String,
    pub level: String,
    pub cell: u32,
    pub note: String,
}

/// The cell files in memory: label rows, profile rows, levels.
pub struct Cells {
    pub label: Vec<(u32, String, String)>,
    pub prof: Vec<(u32, String, String)>,
    pub levels: Vec<Level>,
    pub trials: String,
}

/// The base string of a cell in a cell file (`cell` and `base` columns; blank and `#` lines skipped).
pub fn read_base(path: &Path, cid: i64) -> Result<String> {
    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut lines = text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'));
    let head: Vec<&str> = lines
        .next()
        .ok_or_else(|| anyhow!("{}: empty", path.display()))?
        .split('\t')
        .collect();
    let pos = |n: &str| {
        head.iter()
            .position(|h| *h == n)
            .ok_or_else(|| anyhow!("{}: no column {n}", path.display()))
    };
    let (ic, ib) = (pos("cell")?, pos("base")?);
    for l in lines {
        let r: Vec<String> = l.split('\t').map(str::to_string).collect();
        if int(fld(&r, ic))? == cid {
            return Ok(fld(&r, ib).to_string());
        }
    }
    bail!("{}: no cell {cid}", path.display())
}

/// `key=val` set in a `;`-separated base string; the token must stand exactly once.
pub fn set_token(base: &str, key: &str, val: &str) -> Result<String> {
    let mut toks: Vec<String> = base.split(';').map(str::to_string).collect();
    let pre = format!("{key}=");
    let hit: Vec<usize> = toks
        .iter()
        .enumerate()
        .filter(|(_, t)| t.starts_with(&pre))
        .map(|(i, _)| i)
        .collect();
    let i = match hit.as_slice() {
        [i] => *i,
        _ => bail!("base {base:?}: token {key}= found {} times", hit.len()),
    };
    if let Some(t) = toks.get_mut(i) {
        *t = format!("{key}={val}");
    }
    Ok(toks.join(";"))
}

/// The cell files of the centres `(name, base, source)`: the centre as it is is cell `1000 (k + 1)`; a profile level is `+ 10 (axis slot + 1) + level index + 1`; a level whose base string equals an earlier cell's points to that cell and is not run twice.
pub fn build_cells(centres: &[(String, String, String)]) -> Result<Cells> {
    let mut label = Vec::new();
    let mut prof = Vec::new();
    let mut levels = Vec::new();
    let mut seen: HashMap<String, u32> = HashMap::new();
    let mut centre_bases: HashSet<&str> = HashSet::new();
    for (k, (name, base, src)) in centres.iter().enumerate() {
        let cid0 = 1000 * (u32::try_from(k).unwrap_or(0) + 1);
        label.push((cid0, format!("label:{name}"), base.clone()));
        prof.push((cid0, format!("prof:{name}"), base.clone()));
        seen.insert(base.clone(), cid0);
        centre_bases.insert(base.as_str());
        levels.push(Level {
            centre: name.clone(),
            axis: "centre".to_string(),
            level: "-".to_string(),
            cell: cid0,
            note: src.clone(),
        });
        for (slot, (ax, key, vals)) in AXES.iter().enumerate() {
            for (j, v) in vals.iter().enumerate() {
                let b = set_token(base, key, v)?;
                if let Some(&c) = seen.get(&b) {
                    levels.push(Level {
                        centre: name.clone(),
                        axis: (*ax).to_string(),
                        level: (*v).to_string(),
                        cell: c,
                        note: format!("same base as cell {c}"),
                    });
                    continue;
                }
                let cid = cid0
                    + 10 * (u32::try_from(slot).unwrap_or(0) + 1)
                    + u32::try_from(j).unwrap_or(0)
                    + 1;
                seen.insert(b.clone(), cid);
                prof.push((cid, format!("prof:{name}:{ax}"), b));
                levels.push(Level {
                    centre: name.clone(),
                    axis: (*ax).to_string(),
                    level: (*v).to_string(),
                    cell: cid,
                    note: String::new(),
                });
            }
        }
    }
    let new = prof
        .iter()
        .filter(|(_, _, b)| !centre_bases.contains(b.as_str()))
        .count();
    let distinct: HashSet<&str> = prof.iter().map(|(_, _, b)| b.as_str()).collect();
    let trials = format!(
        "profile rows {}; distinct base strings {}; new against the three centres {new}; label rows {}\n",
        prof.len(),
        distinct.len(),
        label.len()
    );
    Ok(Cells {
        label,
        prof,
        levels,
        trials,
    })
}

fn cells_text(rows: &[(u32, String, String)]) -> String {
    let mut s = "cell\tgroup\tbase\n".to_string();
    for (cid, g, b) in rows {
        s.push_str(&format!("{cid}\t{g}\t{b}\n"));
    }
    s
}

fn levels_text(levels: &[Level]) -> String {
    let mut s = "centre\taxis\tlevel\tcell\tnote\n".to_string();
    for l in levels {
        s.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\n",
            l.centre, l.axis, l.level, l.cell, l.note
        ));
    }
    s
}

pub fn cmd_cells(a: &CellsArgs) -> Result<()> {
    std::fs::create_dir_all(&a.out)?;
    let mut centres = Vec::new();
    for spec in &a.centres {
        let (name, rest) = spec
            .split_once('=')
            .ok_or_else(|| anyhow!("centre {spec:?}: want name=<cells.tsv>:<cell id>"))?;
        let (path, cid) = rest
            .rsplit_once(':')
            .ok_or_else(|| anyhow!("centre {spec:?}: want name=<cells.tsv>:<cell id>"))?;
        let base = read_base(Path::new(path), int(cid)?)?;
        centres.push((name.to_string(), base, format!("{path}:{cid}")));
    }
    let cells = build_cells(&centres)?;
    write_file(&a.out.join("cells-label.tsv"), &cells_text(&cells.label))?;
    write_file(&a.out.join("cells-prof.tsv"), &cells_text(&cells.prof))?;
    write_file(&a.out.join("levels.tsv"), &levels_text(&cells.levels))?;
    write_file(&a.out.join("trials.txt"), &cells.trials)?;
    print!("{}", cells.trials);
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the bounds of a calendar month

/// The UTC millisecond bounds `[first day of the month, first day of the next month)` of `YYYY-MM`.
pub fn month_ms(ym: &str) -> Result<(i64, i64)> {
    let (y, m) = ym
        .split_once('-')
        .ok_or_else(|| anyhow!("month {ym:?}: want YYYY-MM"))?;
    let (y, m): (i64, i64) = (y.parse()?, m.parse()?);
    if !(1..=12).contains(&m) {
        bail!("month {ym:?}: want YYYY-MM");
    }
    let (y1, m1) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    let ms = |y: i64, m: i64| -> Result<i64> {
        Ok(days_from_civil(&format!("{y:04}-{m:02}-01"))? * DAY_MS)
    };
    Ok((ms(y, m)?, ms(y1, m1)?))
}

pub fn cmd_month_ms(month: &str) -> Result<()> {
    let (a, b) = month_ms(month)?;
    println!("{a} {b}");
    Ok(())
}
