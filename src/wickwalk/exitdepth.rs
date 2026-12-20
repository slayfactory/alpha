//! TK-1125 exit depth stop (decision В-345; spec `kb/task/TK-1125/exit-depth-stop/SPEC.md`): the DESCRIPTIVE count, no money. How many T1-held positions per month reach each depth of the grid:
//! the adverse move from the average entry, in % of the average entry price (= the loss in % of the position's notional, fees excluded), seen on the raw prints.
//!
//! Universes (all read from stored files, no tape and no walk):
//! * `carried-unique` / `carried-rows`: the carried legs of `t1/tape/exittape-rows.tsv` (the T1 positions the walker closes at the window's end and the raw tape walks on). The adverse move of a row is its worst mark
//!   on the raw tape from `t_close` to the T1 exit (`real_mae_usd`, a price-only mark: `lots * 500 * side * (p - avg_in) / avg_in`), so a row is touched at depth `d` exactly when that mark reaches `-d %`
//!   before the floor fill (the fill print itself is favourable). `unique` = one leg per (month, coin, side, `t_close`, average entry, lots) at each margin; `rows` = the 16 parts, with the min / max over the parts.
//! * `base-r0ph0`: the stored base positions (`positions-A.tsv` / `positions-B.tsv`, part `r0-ph0`): the worst price since the first fill against the final average entry (an approximation: an add after the worst price
//!   moves the average entry), only to say how many positions a stop on ALL positions would touch.
//!
//! «back» = the carried leg later fills at the floor (`kind` = exit) / the base position closes with `$` >= 0; «not back» = the leg is open at the month end / the base position closes below 0.

use super::kernel::POS;
use super::num::f64_from_usize;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

/// The depths of the grid of the spec, % adverse from the average entry.
pub const GRID: [f64; 6] = [2.0, 4.0, 8.0, 16.0, 32.0, 64.0];

/// The fewest touched legs a part-month (a choice in a month) may rest on: below it a one-sided sign count cannot reach `0.05 / 6` (`2^-7 = 0.0078` <= 0.0083 < `2^-6`), so the cell is unreadable (spec § 6).
pub const GATE_LEGS: usize = 7;

/// One position of a universe.
#[derive(Clone, Debug, PartialEq)]
pub struct Leg {
    /// `A` / `B`
    pub month: String,
    /// the part label (`A-r0-ph0`), `base` for the base positions
    pub part: String,
    pub m: i64,
    /// month, coin, side, `t_close`, average entry, lots: the position of the README's «161 unique» rule
    pub key: String,
    pub short: bool,
    /// the worst adverse move from the average entry, % of the average entry price (0 when it never went against the side)
    pub adverse: f64,
    pub back: bool,
}

/// One row of the count.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cell {
    pub universe: String,
    pub month: String,
    pub m: i64,
    pub depth: f64,
    pub n: usize,
    pub touched: usize,
    pub back: usize,
    pub not_back: usize,
    pub shorts: usize,
    pub longs: usize,
    /// `rows` only (zero for `unique`): min / max over the parts of the month of the universe size and of the touched count, the number of parts and how many of them touch at least `GATE_LEGS` legs
    pub part_n: (usize, usize),
    pub part_touched: (usize, usize),
    pub n_parts: usize,
    pub parts_readable: usize,
}

struct Table<'a> {
    ix: BTreeMap<&'a str, usize>,
    width: usize,
    rows: Vec<Vec<&'a str>>,
}

impl<'a> Table<'a> {
    fn parse(text: &'a str) -> Result<Self> {
        let mut lines = text.lines().filter(|l| !l.is_empty());
        let head = lines.next().ok_or_else(|| anyhow!("empty table"))?;
        let ix: BTreeMap<&str, usize> = head.split('\t').enumerate().map(|(i, c)| (c, i)).collect();
        let width = head.split('\t').count();
        let mut rows = Vec::new();
        for (n, l) in lines.enumerate() {
            let r: Vec<&str> = l.split('\t').collect();
            if r.len() != width {
                bail!("row {} has {} fields, expected {width}", n + 2, r.len());
            }
            rows.push(r);
        }
        Ok(Table { ix, width, rows })
    }
    fn col(&self, name: &str) -> Result<usize> {
        let i = self
            .ix
            .get(name)
            .copied()
            .ok_or_else(|| anyhow!("no column {name}"))?;
        if i >= self.width {
            bail!("column {name} out of range");
        }
        Ok(i)
    }
}

fn parse_f(s: &str, what: &str, row: usize) -> Result<f64> {
    s.parse::<f64>()
        .with_context(|| format!("row {row}: field {what} = {s:?}"))
}

/// The field `c` of a parsed row (`Table::parse` has checked the width and `Table::col` the index, so the error is only the explicit form of that guarantee).
fn field<'a>(r: &[&'a str], c: usize, row: usize) -> Result<&'a str> {
    r.get(c)
        .copied()
        .ok_or_else(|| anyhow!("row {row}: no field {c}"))
}

/// The carried legs of `exittape-rows.tsv`: the adverse move is `-real_mae_usd / (lots * 500) * 100`.
pub fn read_legs(text: &str) -> Result<Vec<Leg>> {
    let t = Table::parse(text)?;
    let (c_part, c_m, c_sym, c_side) = (t.col("part")?, t.col("m")?, t.col("sym")?, t.col("side")?);
    let (c_tc, c_n, c_avg) = (t.col("t_close")?, t.col("n_open")?, t.col("avg_in")?);
    let (c_kind, c_mae) = (t.col("kind")?, t.col("real_mae_usd")?);
    let mut out = Vec::with_capacity(t.rows.len());
    for (i, r) in t.rows.iter().enumerate() {
        let row = i + 2;
        let f = |c: usize| field(r, c, row);
        let lots_f = parse_f(f(c_n)?, "n_open", row)?;
        if lots_f < 1.0 {
            bail!("row {row}: n_open {lots_f} < 1");
        }
        let mae = parse_f(f(c_mae)?, "real_mae_usd", row)?;
        let side = parse_f(f(c_side)?, "side", row)?;
        let m = parse_f(f(c_m)?, "m", row)?;
        let part = f(c_part)?;
        let month = part
            .split('-')
            .next()
            .ok_or_else(|| anyhow!("row {row}: part {part}"))?;
        let back = match f(c_kind)? {
            "exit" => true,
            "open" => false,
            k => bail!("row {row}: kind {k:?} is neither exit nor open"),
        };
        out.push(Leg {
            month: month.to_string(),
            part: part.to_string(),
            m: super::num::i64_from_f64(m),
            key: format!(
                "{month}|{}|{}|{}|{}|{}",
                f(c_sym)?,
                f(c_side)?,
                f(c_tc)?,
                f(c_avg)?,
                f(c_n)?
            ),
            short: side < 0.0,
            adverse: (-mae / (lots_f * POS) * 100.0).max(0.0),
            back,
        });
    }
    Ok(out)
}

/// The stored base positions of one month (`positions-A.tsv`): the worst price since the first fill against the final average entry.
pub fn read_base(text: &str, month: &str) -> Result<Vec<Leg>> {
    let t = Table::parse(text)?;
    let (c_ep, c_sd, c_avg) = (t.col("ep")?, t.col("sd")?, t.col("avg_in")?);
    let (c_low, c_usd) = (t.col("p_low")?, t.col("usd")?);
    let mut out = Vec::with_capacity(t.rows.len());
    for (i, r) in t.rows.iter().enumerate() {
        let row = i + 2;
        let f = |c: usize| field(r, c, row);
        let sd = parse_f(f(c_sd)?, "sd", row)?;
        let avg = parse_f(f(c_avg)?, "avg_in", row)?;
        let low = parse_f(f(c_low)?, "p_low", row)?;
        let usd = parse_f(f(c_usd)?, "usd", row)?;
        if avg <= 0.0 {
            bail!("row {row}: avg_in {avg} <= 0");
        }
        out.push(Leg {
            month: month.to_string(),
            part: "base".to_string(),
            m: 0,
            key: format!("{month}|{}", f(c_ep)?),
            short: sd < 0.0,
            adverse: (sd * (avg - low) / avg * 100.0).max(0.0),
            back: usd >= 0.0,
        });
    }
    Ok(out)
}

fn cell_of(
    universe: &str,
    month: &str,
    m: i64,
    depth: f64,
    legs: &[&Leg],
    parts: &[(usize, usize)],
) -> Cell {
    let hit: Vec<&&Leg> = legs.iter().filter(|l| l.adverse >= depth).collect();
    let back = hit.iter().filter(|l| l.back).count();
    let shorts = hit.iter().filter(|l| l.short).count();
    let lo = |f: fn(&(usize, usize)) -> usize| parts.iter().map(f).min().unwrap_or(0);
    let hi = |f: fn(&(usize, usize)) -> usize| parts.iter().map(f).max().unwrap_or(0);
    Cell {
        universe: universe.to_string(),
        month: month.to_string(),
        m,
        depth,
        n: legs.len(),
        touched: hit.len(),
        back,
        not_back: hit.len() - back,
        shorts,
        longs: hit.len() - shorts,
        part_n: (lo(|p| p.0), hi(|p| p.0)),
        part_touched: (lo(|p| p.1), hi(|p| p.1)),
        n_parts: parts.len(),
        parts_readable: parts.iter().filter(|p| p.1 >= GATE_LEGS).count(),
    }
}

/// The count of one universe: per month, per margin, per depth. `rows` keeps every row and the per-part min / max; `unique` keeps the first row of each position key.
pub fn count(universe: &str, legs: &[Leg], depths: &[f64], unique: bool) -> Vec<Cell> {
    let mut out = Vec::new();
    let months: BTreeSet<&str> = legs.iter().map(|l| l.month.as_str()).collect();
    let ms: BTreeSet<i64> = legs.iter().map(|l| l.m).collect();
    for &mo in &months {
        for &m in &ms {
            let mut seen: BTreeSet<&str> = BTreeSet::new();
            let sel: Vec<&Leg> = legs
                .iter()
                .filter(|l| l.month == mo && l.m == m)
                .filter(|l| !unique || seen.insert(l.key.as_str()))
                .collect();
            if sel.is_empty() {
                continue;
            }
            let part_names: BTreeSet<&str> = if unique {
                BTreeSet::new()
            } else {
                sel.iter().map(|l| l.part.as_str()).collect()
            };
            for &d in depths {
                let parts: Vec<(usize, usize)> = part_names
                    .iter()
                    .map(|p| {
                        let ls: Vec<&&Leg> = sel.iter().filter(|l| l.part == *p).collect();
                        (ls.len(), ls.iter().filter(|l| l.adverse >= d).count())
                    })
                    .collect();
                out.push(cell_of(universe, mo, m, d, &sel, &parts));
            }
        }
    }
    out
}

/// How many choices (the part label without its month) touch at least `GATE_LEGS` legs in EVERY month: the choices a label that needs a positive change in both months can read.
#[derive(Clone, Debug, PartialEq)]
pub struct Readable {
    pub m: i64,
    pub depth: f64,
    pub choices: usize,
    pub both_months: usize,
}

pub fn readable(legs: &[Leg], depths: &[f64]) -> Vec<Readable> {
    let choice = |l: &Leg| l.part.split_once('-').map(|x| x.1.to_string());
    let months: BTreeSet<&str> = legs.iter().map(|l| l.month.as_str()).collect();
    let ms: BTreeSet<i64> = legs.iter().map(|l| l.m).collect();
    let choices: BTreeSet<String> = legs.iter().filter_map(choice).collect();
    let mut out = Vec::new();
    for &m in &ms {
        for &d in depths {
            let both = choices
                .iter()
                .filter(|c| {
                    months.iter().all(|mo| {
                        legs.iter()
                            .filter(|l| {
                                l.m == m
                                    && l.month == *mo
                                    && l.adverse >= d
                                    && choice(l).as_ref() == Some(*c)
                            })
                            .count()
                            >= GATE_LEGS
                    })
                })
                .count();
            out.push(Readable {
                m,
                depth: d,
                choices: choices.len(),
                both_months: both,
            });
        }
    }
    out
}

const TSV_HEAD: &str = "universe\tmonth\tm\tdepth_pct\tn\ttouched\tshare_pct\tback\tnot_back\tshorts\tlongs\tn_parts\tpart_n_min\tpart_n_max\tpart_touched_min\tpart_touched_max\tparts_ge_gate\n";

fn share(c: &Cell) -> f64 {
    if c.n == 0 {
        0.0
    } else {
        100.0 * f64_from_usize(c.touched) / f64_from_usize(c.n)
    }
}

/// The tab-separated file of every cell.
pub fn tsv(cells: &[Cell]) -> String {
    let mut s = String::from(TSV_HEAD);
    for c in cells {
        let _ = writeln!(
            s,
            "{}\t{}\t{}\t{}\t{}\t{}\t{:.1}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            c.universe,
            c.month,
            c.m,
            c.depth,
            c.n,
            c.touched,
            share(c),
            c.back,
            c.not_back,
            c.shorts,
            c.longs,
            c.n_parts,
            c.part_n.0,
            c.part_n.1,
            c.part_touched.0,
            c.part_touched.1,
            c.parts_readable
        );
    }
    s
}

/// The tables of the note: margin 0 of the carried legs (unique and rows), the base positions, and the carried legs at margins 5 and 10 (unique) for the sensitivity.
pub fn md(cells: &[Cell], read: &[Readable]) -> String {
    let mut s = String::from(
        "# TK-1125 exit depth stop: the descriptive count (`alpha-wick exitdepth`, no money)\n\n\
Depth = the worst adverse move from the average entry, % of the average entry price (= % of the position's notional lost on the mark, fees excluded). «back» = the carried leg later fills at the floor / the base position closes at `$` >= 0; «not back» = open at the month end / closed below 0.\n\n",
    );
    let sections: [(&str, i64, &str); 5] = [
        ("carried-unique", 0, "Carried legs, unique positions, margin 0"),
        (
            "carried-rows",
            0,
            "Carried legs, rows of the 8 parts (choices) of each month, margin 0 (a position repeats across the parts that share it; the part columns are over the 8 parts; «readable» = at least 7 touched legs in the part-month)",
        ),
        ("carried-unique", 5, "Carried legs, unique positions, margin 5"),
        ("carried-unique", 10, "Carried legs, unique positions, margin 10"),
        (
            "base-r0ph0",
            0,
            "Base positions of the stored part `r0-ph0` (a stop on ALL positions; worst price against the final average entry, approximate)",
        ),
    ];
    for (u, m, title) in sections {
        let rows: Vec<&Cell> = cells
            .iter()
            .filter(|c| c.universe == u && c.m == m)
            .collect();
        if rows.is_empty() {
            continue;
        }
        let _ = writeln!(s, "## {title}\n");
        s.push_str("| month | depth % | positions | touched | share % | back / not back | shorts / longs | per part: size | per part: touched | parts readable |\n|---|---|---|---|---|---|---|---|---|---|\n");
        for c in rows {
            let (size, hit, ok) = if c.n_parts > 1 {
                (
                    format!("{} – {}", c.part_n.0, c.part_n.1),
                    format!("{} – {}", c.part_touched.0, c.part_touched.1),
                    format!("{} of {}", c.parts_readable, c.n_parts),
                )
            } else {
                ("n/a".to_string(), "n/a".to_string(), "n/a".to_string())
            };
            let _ = writeln!(
                s,
                "| {} | {} | {} | {} | {:.1} | {} / {} | {} / {} | {size} | {hit} | {ok} |",
                c.month,
                c.depth,
                c.n,
                c.touched,
                share(c),
                c.back,
                c.not_back,
                c.shorts,
                c.longs
            );
        }
        s.push('\n');
    }
    if !read.is_empty() {
        let _ = writeln!(
            s,
            "## Choices readable in BOTH months (carried legs, rows of the parts; readable = at least {GATE_LEGS} touched legs in the part-month)\n"
        );
        s.push_str("| margin | depth % | choices | readable in both months |\n|---|---|---|---|\n");
        for r in read {
            let _ = writeln!(
                s,
                "| {} | {} | {} | {} |",
                r.m, r.depth, r.choices, r.both_months
            );
        }
        s.push('\n');
    }
    s
}

/// `alpha-wick exitdepth`: the carried rows file, the stored base positions per month (`A=positions-A.tsv`), the depths, the output dir.
pub fn run_exitdepth(
    rows: &Path,
    base: &[(String, String)],
    depths: &[f64],
    out: &Path,
) -> Result<()> {
    fs::create_dir_all(out)?;
    let legs =
        read_legs(&fs::read_to_string(rows).with_context(|| format!("read {}", rows.display()))?)?;
    let mut cells = count("carried-unique", &legs, depths, true);
    cells.extend(count("carried-rows", &legs, depths, false));
    let read = readable(&legs, depths);
    let mut base_legs = Vec::new();
    for (month, path) in base {
        base_legs.extend(read_base(
            &fs::read_to_string(path).with_context(|| format!("read {path}"))?,
            month,
        )?);
    }
    cells.extend(count("base-r0ph0", &base_legs, depths, false));
    fs::write(out.join("exitdepth-count.tsv"), tsv(&cells))?;
    fs::write(out.join("exitdepth-count.md"), md(&cells, &read))?;
    let mut rt = String::from("margin\tdepth_pct\tchoices\tboth_months\n");
    for r in &read {
        let _ = writeln!(rt, "{}\t{}\t{}\t{}", r.m, r.depth, r.choices, r.both_months);
    }
    fs::write(out.join("exitdepth-readable.tsv"), rt)?;
    Ok(())
}
