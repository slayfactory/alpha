//! TK-1125 volatility cut-off study, parts 2 and 3, moved from Python into Rust (В-339; verifier RETURN 21.12.2026, fix 2):
//!
//! * [`cmd_labels`]: the label tables of the positions the engine dumped (`retune run --dump-pos`): per (centre, class, NATR source, calendar month, phase, absolute NATR bin) positions, net $, win rate and the
//!   REALISED drawdown of the bin's own positions in exit order (the month's start = 0, exits of one second together), the control of the all-positions drawdown against the engine book, and the armed-window
//!   table by bin (replaces `volcut_labels.py`);
//! * [`cmd_profiles`]: the one-axis profiles S-A / S-B / S-K5 per centre and class from the books of `retune run`, the read rules written before the numbers («beats», single-peaked, leave one month out) and the
//!   label words «works better at …» / «not distinguishable at this step» (replaces `volcut_profiles.py`).
//!
//! Python only calls these. The output is byte-equal to what the two scripts wrote: the number formats of Python (`{:g}`, `{:.4g}`, `{:.Nf}`), the statistics `median` and the compensated `sum` of Python 3.12+ are
//! reproduced here ([`fmt_g`], [`median`], [`py_sum`]).

use super::natr::{EDGES, MONTHS};
use crate::wickwalk::num::{f64_from_i64, f64_from_usize};
use anyhow::{anyhow, Context, Result};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub(super) const PHASES: [&str; 4] = ["0", "250", "500", "750"];
pub(super) const MN: [&str; 3] = ["Oct", "Nov", "Dec 1-18"];
const LABEL_CLASSES: [&str; 9] = [
    "i", "ii", "iii", "iii-nk2", "iii-nk3", "iii-nk4", "iii-nk5", "iv", "open",
];

/// The window class as the tables print it.
fn class_name(c: &str) -> &'static str {
    match c {
        "i" => "(i) kept by the stored rules",
        "ii" => "(ii) dropped by the selector only",
        "iii" => "(iii) fewer than 6 known bursts",
        "iii-nk2" => "(iii) 2 known",
        "iii-nk3" => "(iii) 3 known",
        "iii-nk4" => "(iii) 4 known",
        "iii-nk5" => "(iii) 5 known",
        "iv" => "(iv) floor from 2-4 bursts",
        "open" => "the whole open set",
        _ => "?",
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------
// Python's number formats and statistics

fn strip_zeros(s: &str) -> String {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s.to_string()
    }
}

/// Python `format(x, f".{prec}g")` (`{:g}` is precision 6): `prec` significant digits, trailing zeros stripped, exponent form when the exponent is below -4 or at least `prec`.
pub fn fmt_g(x: f64, prec: usize) -> String {
    if x.is_nan() {
        return "nan".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf" } else { "-inf" }.to_string();
    }
    if x == 0.0 {
        return if x.is_sign_negative() { "-0" } else { "0" }.to_string();
    }
    let p = prec.max(1);
    let sci = format!("{:.*e}", p - 1, x);
    let (mant, exp) = sci.split_once('e').unwrap_or((sci.as_str(), "0"));
    let exp: i64 = exp.parse().unwrap_or(0);
    let pi = i64::try_from(p).unwrap_or(6);
    if exp < -4 || exp >= pi {
        let sign = if exp < 0 { '-' } else { '+' };
        format!("{}e{sign}{:02}", strip_zeros(mant), exp.abs())
    } else {
        let dec = usize::try_from(pi - 1 - exp).unwrap_or(0);
        strip_zeros(&format!("{x:.dec$}"))
    }
}

/// Python `f"{x:.{d}f}"`.
pub fn fmt_f(x: f64, d: usize) -> String {
    if x.is_nan() {
        "nan".to_string()
    } else {
        format!("{x:.d$}")
    }
}

/// The script's `f(x, fmt)`: empty when `x` is unknown.
pub(super) fn fo(x: f64, d: usize) -> String {
    if x.is_nan() {
        String::new()
    } else {
        fmt_f(x, d)
    }
}

/// Python 3.12+ `sum` of floats: the first item is added to 0, the rest with Neumaier's compensation.
pub fn py_sum(xs: impl IntoIterator<Item = f64>) -> f64 {
    let mut it = xs.into_iter();
    let Some(first) = it.next() else {
        return 0.0;
    };
    // Python adds the first float to the integer 0: a negative zero becomes a positive one
    let mut f = if first.to_bits() == (-0.0f64).to_bits() {
        0.0
    } else {
        first
    };
    let mut c = 0.0f64;
    for x in it {
        let t = f + x;
        if f.abs() >= x.abs() {
            c += (f - t) + x;
        } else {
            c += (x - t) + f;
        }
        f = t;
    }
    if c.abs() > 0.0 && c.is_finite() {
        f += c;
    }
    f
}

fn at(v: &[f64], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(f64::NAN)
}

/// Python `statistics.median` (the caller keeps unknowns out; empty = unknown).
pub fn median(v: &[f64]) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    let n = s.len();
    if n == 0 {
        f64::NAN
    } else if n % 2 == 1 {
        at(&s, n / 2)
    } else {
        (at(&s, n / 2 - 1) + at(&s, n / 2)) / 2.0
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------
// files

pub(super) struct Tsv {
    pub(super) head: Vec<String>,
    pub(super) rows: Vec<Vec<String>>,
}

impl Tsv {
    pub(super) fn read(path: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
        let mut lines = text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty());
        let head = lines
            .next()
            .ok_or_else(|| anyhow!("{}: empty", path.display()))?
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows = lines
            .map(|l| l.split('\t').map(str::to_string).collect())
            .collect();
        Ok(Self { head, rows })
    }

    pub(super) fn col(&self, name: &str) -> Result<usize> {
        self.head
            .iter()
            .position(|h| h == name)
            .ok_or_else(|| anyhow!("no column {name}"))
    }
}

pub(super) fn fld(r: &[String], i: usize) -> &str {
    r.get(i).map_or("", String::as_str)
}

pub(super) fn num(s: &str) -> Result<f64> {
    s.parse::<f64>().map_err(|_| anyhow!("bad number {s:?}"))
}

pub(super) fn int(s: &str) -> Result<i64> {
    s.parse::<i64>().map_err(|_| anyhow!("bad integer {s:?}"))
}

pub(super) fn write_file(path: &Path, text: &str) -> Result<()> {
    std::fs::write(path, text).with_context(|| format!("write {}", path.display()))
}

fn write_tsv(out: &Path, name: &str, head: &[&str], rows: &[String]) -> Result<()> {
    let mut s = head.join("\t");
    s.push('\n');
    for r in rows {
        s.push_str(r);
        s.push('\n');
    }
    write_file(&out.join(name), &s)
}

pub(super) fn write_lines(out: &Path, name: &str, lines: &[String]) -> Result<()> {
    write_file(&out.join(name), &format!("{}\n", lines.join("\n")))
}

// ---------------------------------------------------------------------------------------------------------------------------------
// part 2: the label tables

/// The realised drawdown of positions in exit order, the start = 0, exits of one second together (the book's rule).
pub fn realised_dd(rows: &[(i64, f64)]) -> f64 {
    let (mut eq, mut peak, mut dd) = (0.0f64, 0.0f64, 0.0f64);
    for (i, &(t, u)) in rows.iter().enumerate() {
        eq += u;
        if rows
            .get(i + 1)
            .is_some_and(|q| q.0.div_euclid(1000) == t.div_euclid(1000))
        {
            continue;
        }
        peak = peak.max(eq);
        dd = dd.max(peak - eq);
    }
    dd
}

struct St {
    n: usize,
    net: f64,
    wr: f64,
    dd: f64,
}

fn stats(rows: &[(i64, f64)]) -> St {
    let n = rows.len();
    let w = rows.iter().filter(|r| r.1 > 0.0).count();
    St {
        n,
        net: py_sum(rows.iter().map(|r| r.1)),
        wr: if n > 0 {
            100.0 * f64_from_usize(w) / f64_from_usize(n)
        } else {
            f64::NAN
        },
        dd: realised_dd(rows),
    }
}

/// The bin of a NATR value on the edges: (lo, hi]; the last is open; unknown = the extra row.
pub fn bin_index(x: f64, edges: &[f64]) -> usize {
    if x.is_nan() {
        return edges.len() + 1;
    }
    edges.iter().position(|&e| x <= e).unwrap_or(edges.len())
}

/// The names of the bins: `(0, e0]`, `(e0, e1]` ..., `> e_last`, `unknown`.
pub fn bin_names(edges: &[f64]) -> Result<Vec<String>> {
    let first = edges.first().ok_or_else(|| anyhow!("no edges left"))?;
    let last = edges.last().ok_or_else(|| anyhow!("no edges left"))?;
    let mut v = vec![format!("(0, {}]", fmt_g(*first, 6))];
    for w in edges.windows(2) {
        if let [a, b] = w {
            v.push(format!("({}, {}]", fmt_g(*a, 6), fmt_g(*b, 6)));
        }
    }
    v.push(format!("> {}", fmt_g(*last, 6)));
    v.push("unknown".to_string());
    Ok(v)
}

pub struct LabelArgs {
    pub root: PathBuf,
    pub out: PathBuf,
    /// `1000=hbest,2000=hr7,3000=ctrl1`
    pub cells: String,
    /// edges dropped by the ruler guard, e.g. `0.18,0.35` (none unless the guard says so)
    pub drop: String,
}

/// One closed position of the dump: exit time, net $, NATR 3 h and 24 h (% of the price).
type PRow = (i64, f64, f64, f64);

pub(super) fn parse_cells(s: &str) -> Result<Vec<(String, String)>> {
    s.split(',')
        .filter(|x| !x.is_empty())
        .map(|a| {
            a.split_once('=')
                .map(|(i, n)| (i.to_string(), n.to_string()))
                .ok_or_else(|| anyhow!("cells: {a:?} is not <cell>=<name>"))
        })
        .collect()
}

fn slot(ci: usize, ph: usize, m: usize) -> usize {
    (ci * PHASES.len() + ph) * MONTHS.len() + m
}

fn med_of(v: impl Iterator<Item = f64>) -> f64 {
    median(&v.collect::<Vec<f64>>())
}

pub fn cmd_labels(a: &LabelArgs) -> Result<()> {
    let cells = parse_cells(&a.cells)?;
    let dropped: Vec<f64> = a
        .drop
        .split(',')
        .filter(|x| !x.is_empty())
        .map(num)
        .collect::<Result<_>>()?;
    let edges: Vec<f64> = EDGES
        .iter()
        .copied()
        .filter(|e| !dropped.iter().any(|d| (d - e).abs() < 1e-9))
        .collect();
    let bins = bin_names(&edges)?;
    let nb = bins.len();
    std::fs::create_dir_all(&a.out)?;
    let mut long_rows: Vec<String> = Vec::new();
    let mut armed_rows: Vec<String> = Vec::new();
    let mut md: HashMap<(String, String), Vec<String>> = HashMap::new();
    let mut amd: HashMap<(String, String), Vec<String>> = HashMap::new();
    let (mut ctl_n, mut ctl_bad) = (0usize, 0usize);
    let mut ctl_lines: Vec<String> = Vec::new();
    for c in LABEL_CLASSES {
        let d = a.root.join(format!("l-{c}"));
        if !d.join("positions.tsv").exists() {
            continue;
        }
        let pos = Tsv::read(&d.join("positions.tsv"))?;
        let bk = Tsv::read(&d.join("book.tsv"))?;
        let wn = Tsv::read(&d.join("windows-nat.tsv"))?;
        let (ic, ip, ib, it, iu, i3, i24) = (
            pos.col("cell")?,
            pos.col("phase")?,
            pos.col("block")?,
            pos.col("t_close")?,
            pos.col("usd")?,
            pos.col("natr3_pct")?,
            pos.col("natr24_pct")?,
        );
        let mut by: Vec<Vec<PRow>> = vec![Vec::new(); cells.len() * PHASES.len() * MONTHS.len()];
        for r in &pos.rows {
            let (Some(ci), Some(ph), Some(m)) = (
                cells.iter().position(|(id, _)| id == fld(r, ic)),
                PHASES.iter().position(|p| *p == fld(r, ip)),
                MONTHS.iter().position(|k| *k == fld(r, ib)),
            ) else {
                continue;
            };
            let row = (
                int(fld(r, it))?,
                num(fld(r, iu))?,
                num(fld(r, i3))?,
                num(fld(r, i24))?,
            );
            if let Some(v) = by.get_mut(slot(ci, ph, m)) {
                v.push(row);
            }
        }
        let (bc, bp, bb, bn, bnet, bdd) = (
            bk.col("cell")?,
            bk.col("part")?,
            bk.col("block")?,
            bk.col("n_pos")?,
            bk.col("net")?,
            bk.col("dd")?,
        );
        let mut book: HashMap<(&str, &str, &str), (&str, &str, &str)> = HashMap::new();
        for r in &bk.rows {
            book.insert(
                (fld(r, bc), fld(r, bp), fld(r, bb)),
                (fld(r, bn), fld(r, bnet), fld(r, bdd)),
            );
        }
        let (wc, wp, wb, wa, ws, w3, w24) = (
            wn.col("cell")?,
            wn.col("phase")?,
            wn.col("block")?,
            wn.col("armed_s")?,
            wn.col("status")?,
            wn.col("natr3_pct")?,
            wn.col("natr24_pct")?,
        );
        // the windows of a (cell, phase, month): (armed = an armed second and status 0, NATR 3 h, NATR 24 h)
        let mut wins: Vec<Vec<(bool, f64, f64)>> =
            vec![Vec::new(); cells.len() * PHASES.len() * MONTHS.len()];
        for r in &wn.rows {
            let (Some(ci), Some(ph), Some(m)) = (
                cells.iter().position(|(id, _)| id == fld(r, wc)),
                PHASES.iter().position(|p| *p == fld(r, wp)),
                MONTHS.iter().position(|k| *k == fld(r, wb)),
            ) else {
                continue;
            };
            let armed = int(fld(r, wa))? > 0 && fld(r, ws) == "0";
            if let Some(v) = wins.get_mut(slot(ci, ph, m)) {
                v.push((armed, num(fld(r, w3))?, num(fld(r, w24))?));
            }
        }
        for (ci, (cid, name)) in cells.iter().enumerate() {
            // control against the engine book: all positions of (cell, phase, month)
            for (pi, ph) in PHASES.iter().enumerate() {
                for (mi, m) in MONTHS.iter().enumerate() {
                    let rows: Vec<(i64, f64)> = by
                        .get(slot(ci, pi, mi))
                        .map(|v| v.iter().map(|r| (r.0, r.1)).collect())
                        .unwrap_or_default();
                    let Some(&(b_n, b_net, b_dd)) = book.get(&(cid.as_str(), *ph, *m)) else {
                        continue;
                    };
                    ctl_n += 1;
                    let s = stats(&rows);
                    if i64::try_from(s.n).ok() != Some(int(b_n)?)
                        || (s.net - num(b_net)?).abs() > 0.01
                        || (s.dd - num(b_dd)?).abs() > 0.01
                    {
                        ctl_bad += 1;
                        ctl_lines.push(format!(
                            "MISMATCH class {c} cell {cid} phase {ph} {m}: positions {} vs book {b_n}, net {:.3} vs {b_net}, dd {:.3} vs {b_dd}",
                            s.n, s.net, s.dd
                        ));
                    }
                }
            }
            for (src, use24) in [("3h", false), ("24h", true)] {
                // res[(phase * 3 + month) * nb + bin]
                let mut res: Vec<St> = Vec::new();
                for (pi, ph) in PHASES.iter().enumerate() {
                    for (mi, m) in MONTHS.iter().enumerate() {
                        let mut byb: Vec<Vec<(i64, f64)>> = vec![Vec::new(); nb];
                        for r in by.get(slot(ci, pi, mi)).map_or(&[][..], Vec::as_slice) {
                            let x = if use24 { r.3 } else { r.2 };
                            if let Some(v) = byb.get_mut(bin_index(x, &edges)) {
                                v.push((r.0, r.1));
                            }
                        }
                        for (b, rows) in byb.iter().enumerate() {
                            let s = stats(rows);
                            long_rows.push(format!(
                                "{name}\t{c}\t{src}\t{m}\t{ph}\t{}\t{}\t{}\t{}\t{}",
                                bins.get(b).map_or("", String::as_str),
                                s.n,
                                fmt_f(s.net, 2),
                                fo(s.wr, 1),
                                fmt_f(s.dd, 2)
                            ));
                            res.push(s);
                        }
                    }
                }
                let lines = md.entry((c.to_string(), src.to_string())).or_default();
                lines.push(format!(
                    "\n#### {name}, class {}, NATR {src}: per bin and month, median over the 4 phases (positions | net $ | win rate % | realised drawdown $, reset at each month start)\n",
                    class_name(c)
                ));
                lines.push(format!(
                    "| NATR at the entry = the decision second of the first fill (% of the price) | {} |",
                    MN.join(" | ")
                ));
                lines.push(format!("|---|{}", "---|".repeat(MONTHS.len())));
                for (b, bname) in bins.iter().enumerate() {
                    let mut cs: Vec<String> = Vec::new();
                    for mi in 0..MONTHS.len() {
                        let v: Vec<&St> = (0..PHASES.len())
                            .filter_map(|pi| res.get((pi * MONTHS.len() + mi) * nb + b))
                            .collect();
                        let n = med_of(v.iter().map(|x| f64_from_usize(x.n)));
                        let net = med_of(v.iter().map(|x| x.net));
                        let wrs: Vec<f64> =
                            v.iter().map(|x| x.wr).filter(|x| !x.is_nan()).collect();
                        let ddm = med_of(v.iter().map(|x| x.dd));
                        cs.push(format!(
                            "{} \\| {} \\| {} \\| {}",
                            fmt_g(n, 6),
                            fmt_f(net, 0),
                            if wrs.is_empty() {
                                String::new()
                            } else {
                                fo(median(&wrs), 1)
                            },
                            fmt_f(ddm, 0)
                        ));
                    }
                    lines.push(format!("| {bname} | {} |", cs.join(" | ")));
                }
            }
            // armed windows by bin (windows with an armed second), per month
            for (src, use24) in [("3h", false), ("24h", true)] {
                let lines = amd.entry((c.to_string(), src.to_string())).or_default();
                lines.push(format!(
                    "\n#### {name}, class {}, NATR {src} at the window's first armed second: armed windows per bin and month (count | share of the month's armed windows %, median over the 4 phases; `ran` = windows that reached the cell, `armed` = with an armed second)\n",
                    class_name(c)
                ));
                lines.push(format!("| NATR (% of the price) | {} |", MN.join(" | ")));
                lines.push(format!("|---|{}", "---|".repeat(MONTHS.len())));
                // cnt[(phase * 3 + month) * (nb + 2)]: bins 0..nb, then ran, armed
                let w = nb + 2;
                let mut cnt: Vec<usize> = vec![0; PHASES.len() * MONTHS.len() * w];
                for (pi, ph) in PHASES.iter().enumerate() {
                    for (mi, m) in MONTHS.iter().enumerate() {
                        let rows = wins.get(slot(ci, pi, mi)).map_or(&[][..], Vec::as_slice);
                        let arm: Vec<&(bool, f64, f64)> = rows.iter().filter(|r| r.0).collect();
                        let base = (pi * MONTHS.len() + mi) * w;
                        if let Some(x) = cnt.get_mut(base + nb) {
                            *x = rows.len();
                        }
                        if let Some(x) = cnt.get_mut(base + nb + 1) {
                            *x = arm.len();
                        }
                        for (b, bname) in bins.iter().enumerate() {
                            let k = arm
                                .iter()
                                .filter(|r| bin_index(if use24 { r.2 } else { r.1 }, &edges) == b)
                                .count();
                            if let Some(x) = cnt.get_mut(base + b) {
                                *x = k;
                            }
                            armed_rows.push(format!(
                                "{name}\t{c}\t{src}\t{m}\t{ph}\t{bname}\t{k}\t{}",
                                if arm.is_empty() {
                                    String::new()
                                } else {
                                    fmt_f(100.0 * f64_from_usize(k) / f64_from_usize(arm.len()), 2)
                                }
                            ));
                        }
                    }
                }
                let g = |pi: usize, mi: usize, j: usize| -> usize {
                    cnt.get((pi * MONTHS.len() + mi) * w + j)
                        .copied()
                        .unwrap_or(0)
                };
                for (b, bname) in bins.iter().enumerate() {
                    let mut cs: Vec<String> = Vec::new();
                    for mi in 0..MONTHS.len() {
                        let ks = med_of((0..PHASES.len()).map(|pi| f64_from_usize(g(pi, mi, b))));
                        let shs: Vec<f64> = (0..PHASES.len())
                            .filter(|&pi| g(pi, mi, nb + 1) > 0)
                            .map(|pi| {
                                100.0 * f64_from_usize(g(pi, mi, b))
                                    / f64_from_usize(g(pi, mi, nb + 1))
                            })
                            .collect();
                        cs.push(format!(
                            "{} \\| {}",
                            fmt_g(ks, 6),
                            if shs.is_empty() {
                                String::new()
                            } else {
                                fo(median(&shs), 1)
                            }
                        ));
                    }
                    lines.push(format!("| {bname} | {} |", cs.join(" | ")));
                }
                let ra: Vec<String> = (0..MONTHS.len())
                    .map(|mi| {
                        format!(
                            "{} / {}",
                            fmt_g(
                                med_of((0..PHASES.len()).map(|pi| f64_from_usize(g(pi, mi, nb)))),
                                6
                            ),
                            fmt_g(
                                med_of((0..PHASES.len()).map(|pi| f64_from_usize(g(
                                    pi,
                                    mi,
                                    nb + 1
                                )))),
                                6
                            )
                        )
                    })
                    .collect();
                lines.push(format!("| ran / armed windows | {} |", ra.join(" | ")));
            }
        }
    }
    write_tsv(
        &a.out,
        "label-bins.tsv",
        &[
            "centre",
            "class",
            "src",
            "month",
            "phase",
            "bin",
            "positions",
            "net_usd",
            "win_rate_pct",
            "dd_usd",
        ],
        &long_rows,
    )?;
    write_tsv(
        &a.out,
        "armed-windows-bins.tsv",
        &[
            "centre",
            "class",
            "src",
            "month",
            "phase",
            "bin",
            "armed_windows",
            "share_pct",
        ],
        &armed_rows,
    )?;
    for ((c, src), lines) in &md {
        write_lines(&a.out, &format!("label-{c}-{src}.md"), lines)?;
    }
    for ((c, src), lines) in &amd {
        write_lines(&a.out, &format!("armed-{c}-{src}.md"), lines)?;
    }
    let shown: Vec<String> = ctl_lines.into_iter().take(50).collect();
    write_file(
        &a.out.join("label-control.txt"),
        &format!(
            "control (cell, phase, month) rows {ctl_n}, mismatching the engine book (positions, net, realised drawdown) {ctl_bad}\n{}\n",
            shown.join("\n")
        ),
    )?;
    println!(
        "control rows {ctl_n}, mismatches {ctl_bad}; files in {}",
        a.out.display()
    );
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------------------
// part 3: the one-axis profiles and the read rules

const AXES: [&str; 3] = ["S-A", "S-B", "S-K5"];

fn axis_name(ax: &str) -> &'static str {
    match ax {
        "S-A" => "hour rank N (top-N by the 3-h NATR; 1000 = all)",
        "S-B" => "1-s range gate, sigma (0 = off)",
        _ => "sigma floor, share of the price (0.0001 = 0.01 %)",
    }
}

fn widest(ax: &str) -> &'static str {
    match ax {
        "S-A" => "1000",
        "S-B" => "0",
        _ => "0.0001",
    }
}

fn level_order(ax: &str) -> &'static [&'static str] {
    match ax {
        "S-A" => &["5", "10", "15", "20", "25", "30", "40", "60", "1000"],
        "S-B" => &["0", "1", "1.25", "1.5", "1.75", "2", "2.5", "3", "4"],
        _ => &["0.0001", "0.0002", "0.0004", "0.0008"],
    }
}

/// One calendar month of a level over the 4 phases.
#[derive(Clone, Copy, Debug)]
pub struct MonthSt {
    pub n: f64,
    pub net: f64,
    pub win: f64,
    pub wr: f64,
    pub dd: f64,
    pub m_lo: f64,
    pub m_hi: f64,
    pub m_med: f64,
}

/// A level over the 3 tune months.
#[derive(Clone, Copy, Debug)]
pub struct LevelSt {
    pub m: [MonthSt; 3],
    pub n: f64,
    pub net: f64,
    pub win: f64,
    pub tot_med: f64,
}

impl LevelSt {
    pub fn of(m: [MonthSt; 3]) -> Self {
        Self {
            n: py_sum(m.iter().map(|x| x.n)),
            net: py_sum(m.iter().map(|x| x.net)),
            win: py_sum(m.iter().map(|x| x.win)),
            tot_med: py_sum(m.iter().map(|x| x.m_med)),
            m,
        }
    }
}

/// «beats»: in 3 of 3 months the LOWEST phase of m(a) is above the HIGHEST phase of m(b).
pub fn beats(a: &LevelSt, b: &LevelSt) -> bool {
    a.m.iter().zip(&b.m).all(|(x, y)| x.m_lo > y.m_hi)
}

/// The curve rises up to its first maximum and falls after it.
pub fn single_peaked(curve: &[f64]) -> bool {
    let mut k = 0usize;
    for (i, &x) in curve.iter().enumerate() {
        if x > at(curve, k) {
            k = i;
        }
    }
    let up = curve
        .iter()
        .zip(curve.iter().skip(1))
        .take(k)
        .all(|(a, b)| a <= b);
    let dn = curve
        .iter()
        .zip(curve.iter().skip(1))
        .skip(k)
        .all(|(a, b)| a >= b);
    up && dn
}

/// Leave one month out: the level picked on two months (the highest sum of the lowest-phase m, the first among equals) must be in the best third of the levels on the third month, in each of the 3 folds.
pub fn lomo_ok(lv: &[&LevelSt], pick: usize) -> bool {
    let third = lv.len().div_ceil(3);
    for out_m in 0..MONTHS.len() {
        let sc: Vec<f64> = lv
            .iter()
            .map(|l| {
                py_sum(
                    l.m.iter()
                        .enumerate()
                        .filter(|(mi, _)| *mi != out_m)
                        .map(|(_, x)| x.m_lo),
                )
            })
            .collect();
        let mut best = 0usize;
        for (i, &x) in sc.iter().enumerate() {
            if x > at(&sc, best) {
                best = i;
            }
        }
        if best != pick {
            return false;
        }
        let mut rk: Vec<usize> = (0..lv.len()).collect();
        rk.sort_by(|&x, &y| {
            let kx = -lv
                .get(x)
                .and_then(|l| l.m.get(out_m))
                .map_or(f64::NAN, |s| s.m_lo);
            let ky = -lv
                .get(y)
                .and_then(|l| l.m.get(out_m))
                .map_or(f64::NAN, |s| s.m_lo);
            kx.partial_cmp(&ky).unwrap_or(std::cmp::Ordering::Equal)
        });
        if !rk.iter().take(third).any(|&i| i == pick) {
            return false;
        }
    }
    true
}

pub struct ProfArgs {
    pub root: PathBuf,
    pub levels: PathBuf,
    pub out: PathBuf,
    pub classes: Vec<String>,
}

type BookRow = Vec<String>;

struct BookCols {
    n_pos: usize,
    net: usize,
    n_win: usize,
    wr: usize,
    dd: usize,
    m30: usize,
}

fn month_stats(
    book: &HashMap<(String, String, String), BookRow>,
    bc: &BookCols,
    cell: &str,
    m: &str,
) -> Result<Option<MonthSt>> {
    let v: Vec<&BookRow> = PHASES
        .iter()
        .filter_map(|ph| book.get(&(cell.to_string(), (*ph).to_string(), m.to_string())))
        .collect();
    if v.len() != PHASES.len() {
        return Ok(None);
    }
    let col = |i: usize| -> Result<Vec<f64>> { v.iter().map(|r| num(fld(r, i))).collect() };
    let icol = |i: usize| -> Result<Vec<f64>> {
        v.iter().map(|r| int(fld(r, i)).map(f64_from_i64)).collect()
    };
    let mm = col(bc.m30)?;
    let wrs: Vec<f64> = v
        .iter()
        .filter(|r| fld(r, bc.wr) != "nan")
        .map(|r| num(fld(r, bc.wr)))
        .collect::<Result<_>>()?;
    Ok(Some(MonthSt {
        n: median(&icol(bc.n_pos)?),
        net: median(&col(bc.net)?),
        win: median(&icol(bc.n_win)?),
        wr: median(&wrs),
        dd: median(&col(bc.dd)?),
        m_lo: mm.iter().copied().fold(f64::INFINITY, f64::min),
        m_hi: mm.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        m_med: median(&mm),
    }))
}

fn level_stats(
    book: &HashMap<(String, String, String), BookRow>,
    bc: &BookCols,
    cell: &str,
) -> Result<Option<LevelSt>> {
    let mut ms: Vec<MonthSt> = Vec::new();
    for m in MONTHS {
        match month_stats(book, bc, cell, m)? {
            Some(s) => ms.push(s),
            None => return Ok(None),
        }
    }
    Ok(<[MonthSt; 3]>::try_from(ms).ok().map(LevelSt::of))
}

fn dict_repr(agg: &[(String, usize)]) -> String {
    let parts: Vec<String> = agg.iter().map(|(x, k)| format!("'{x}': {k}")).collect();
    format!("{{{}}}", parts.join(", "))
}

pub fn cmd_profiles(a: &ProfArgs) -> Result<()> {
    let classes: Vec<String> = if a.classes.is_empty() {
        ["i", "ii", "iii", "iv", "open"]
            .iter()
            .map(|s| (*s).to_string())
            .collect()
    } else {
        a.classes.clone()
    };
    std::fs::create_dir_all(&a.out)?;
    let lv_tsv = Tsv::read(&a.levels)?;
    let (lc, la, ll, lcell) = (
        lv_tsv.col("centre")?,
        lv_tsv.col("axis")?,
        lv_tsv.col("level")?,
        lv_tsv.col("cell")?,
    );
    let mut centres: Vec<&str> = Vec::new();
    let mut level_cell: HashMap<(&str, &str, &str), &str> = HashMap::new();
    let mut centre_cell: HashMap<&str, &str> = HashMap::new();
    for r in &lv_tsv.rows {
        if !centres.contains(&fld(r, lc)) {
            centres.push(fld(r, lc));
        }
        if fld(r, la) == "centre" {
            centre_cell.insert(fld(r, lc), fld(r, lcell));
        } else {
            level_cell.insert((fld(r, lc), fld(r, la), fld(r, ll)), fld(r, lcell));
        }
    }
    let mut md_all: Vec<((String, String), Vec<String>)> = Vec::new();
    let mut sumrows: Vec<String> = Vec::new();
    let mut label_rows: Vec<String> = Vec::new();
    for c in &classes {
        let bp = a.root.join(format!("p-{c}")).join("book.tsv");
        if !bp.exists() {
            continue;
        }
        let bt = Tsv::read(&bp)?;
        let bc = BookCols {
            n_pos: bt.col("n_pos")?,
            net: bt.col("net")?,
            n_win: bt.col("n_win")?,
            wr: bt.col("wr")?,
            dd: bt.col("dd")?,
            m30: bt.col("net_pct30")?,
        };
        let (kc, kp, kb) = (bt.col("cell")?, bt.col("part")?, bt.col("block")?);
        let mut book: HashMap<(String, String, String), BookRow> = HashMap::new();
        for r in &bt.rows {
            book.insert(
                (
                    fld(r, kc).to_string(),
                    fld(r, kp).to_string(),
                    fld(r, kb).to_string(),
                ),
                r.clone(),
            );
        }
        for ax in AXES {
            let order = level_order(ax);
            let mut lines: Vec<String> = vec![format!(
                "\n### Class {}: axis {ax}, {}\n",
                class_name(c),
                axis_name(ax)
            )];
            // per centre: (levels that beat every neighbour, their leave-one-month-out flags, single-peaked)
            let mut picks: Vec<(Vec<String>, Vec<bool>, bool)> = Vec::new();
            for cen in &centres {
                let mut lv: Vec<LevelSt> = Vec::new();
                let mut complete = true;
                for x in order {
                    let cell = level_cell.get(&(*cen, ax, *x)).ok_or_else(|| {
                        anyhow!("levels: no cell for centre {cen} axis {ax} level {x}")
                    })?;
                    match level_stats(&book, &bc, cell)? {
                        Some(s) => lv.push(s),
                        None => {
                            complete = false;
                            break;
                        }
                    }
                }
                if !complete {
                    lines.push(format!(
                        "\n{cen}: a cell of this axis has no complete rows in the book (not run)\n"
                    ));
                    continue;
                }
                let wide = order
                    .iter()
                    .position(|x| *x == widest(ax))
                    .and_then(|i| lv.get(i))
                    .copied()
                    .ok_or_else(|| anyhow!("no widest level on {ax}"))?;
                let cc = centre_cell
                    .get(cen)
                    .ok_or_else(|| anyhow!("levels: no centre row for {cen}"))?;
                lines.push(format!(
                    "\n**{cen}** (cell {cc} = the centre, m = % of D0 = 10 000 $ per 30 days, lowest ... highest of the 4 phases; positions | net $ | win rate % | drawdown $ per month, median phase; the last columns: against the widest level `{}`)\n",
                    widest(ax)
                ));
                let mut head: Vec<String> = vec!["level".to_string()];
                head.extend(MN.iter().map(|m| format!("{m} m")));
                head.extend(
                    MN.iter()
                        .map(|m| format!("{m}: n \\| net $ \\| wr % \\| dd $")),
                );
                head.extend(
                    [
                        "worst month m (lowest phase)",
                        "Σ positions",
                        "Σ net $",
                        "Δ positions vs widest",
                        "Δ net $ vs widest",
                        "win rate of the difference %",
                    ]
                    .iter()
                    .map(|s| (*s).to_string()),
                );
                lines.push(format!("| {} |", head.join(" | ")));
                lines.push(format!("|{}", "---|".repeat(head.len())));
                for (x, s) in order.iter().zip(&lv) {
                    let dn = wide.n - s.n;
                    let dnet = wide.net - s.net;
                    let dw = wide.win - s.win;
                    let wrd = if dn > 0.0 { 100.0 * dw / dn } else { f64::NAN };
                    let worst = s.m.iter().map(|m| m.m_lo).fold(f64::INFINITY, f64::min);
                    let mut row: Vec<String> = vec![(*x).to_string()];
                    row.extend(
                        s.m.iter()
                            .map(|m| format!("{} … {}", fmt_f(m.m_lo, 2), fmt_f(m.m_hi, 2))),
                    );
                    row.extend(s.m.iter().map(|m| {
                        format!(
                            "{} \\| {} \\| {} \\| {}",
                            fmt_g(m.n, 6),
                            fmt_f(m.net, 0),
                            fo(m.wr, 1),
                            fmt_f(m.dd, 0)
                        )
                    }));
                    row.extend([
                        fmt_f(worst, 2),
                        fmt_g(s.n, 6),
                        fmt_f(s.net, 0),
                        fmt_g(dn, 6),
                        fmt_f(dnet, 0),
                        fo(wrd, 1),
                    ]);
                    lines.push(format!("| {} |", row.join(" | ")));
                    let mut sr: Vec<String> = vec![
                        c.clone(),
                        (*cen).to_string(),
                        ax.to_string(),
                        (*x).to_string(),
                    ];
                    for m in &s.m {
                        for v in [m.n, m.net, m.wr, m.dd, m.m_lo, m.m_hi] {
                            sr.push(fmt_g(v, 4));
                        }
                    }
                    sr.extend([
                        fmt_g(s.n, 6),
                        fmt_f(s.net, 2),
                        fmt_f(worst, 4),
                        fmt_g(dn, 6),
                        fmt_f(dnet, 2),
                        fo(wrd, 2),
                    ]);
                    sumrows.push(sr.join("\t"));
                }
                let refs: Vec<&LevelSt> = lv.iter().collect();
                let mut wins: Vec<usize> = Vec::new();
                for i in 0..lv.len() {
                    let nb: Vec<usize> = [i.checked_sub(1), i.checked_add(1)]
                        .into_iter()
                        .flatten()
                        .filter(|j| *j < lv.len())
                        .collect();
                    let me = refs.get(i);
                    if nb
                        .iter()
                        .all(|j| matches!((me, refs.get(*j)), (Some(p), Some(q)) if beats(p, q)))
                    {
                        wins.push(i);
                    }
                }
                let curve: Vec<f64> = lv.iter().map(|l| l.tot_med).collect();
                let sp = single_peaked(&curve);
                let win_names: Vec<String> = wins
                    .iter()
                    .filter_map(|i| order.get(*i))
                    .map(|x| (*x).to_string())
                    .collect();
                let lo: Vec<bool> = wins.iter().map(|&i| lomo_ok(&refs, i)).collect();
                let lo_txt: Vec<String> = win_names
                    .iter()
                    .zip(&lo)
                    .map(|(x, v)| format!("{x} {}", if *v { "True" } else { "False" }))
                    .collect();
                lines.push(format!(
                    "\nread rules, {cen}: beats every neighbour in 3 of 3 months: {}; curve single-peaked: {}; leave-one-month-out 3 of 3 folds: {}\n",
                    if win_names.is_empty() { "none".to_string() } else { win_names.join(", ") },
                    if sp { "yes" } else { "no" },
                    if win_names.is_empty() { "-".to_string() } else { lo_txt.join(", ") }
                ));
                picks.push((win_names, lo, sp));
            }
            if !picks.is_empty() {
                let mut agg: Vec<(String, usize)> = Vec::new();
                for (wins, lo, sp) in &picks {
                    for (x, ok) in wins.iter().zip(lo) {
                        if *sp && *ok {
                            match agg.iter_mut().find(|(k, _)| k == x) {
                                Some(e) => e.1 += 1,
                                None => agg.push((x.clone(), 1)),
                            }
                        }
                    }
                }
                let good: Vec<&str> = agg
                    .iter()
                    .filter(|(_, k)| *k >= 2)
                    .map(|(x, _)| x.as_str())
                    .collect();
                let lab = if good.is_empty() {
                    "not distinguishable at this step; the widest level stays".to_string()
                } else {
                    format!(
                        "works better at {} (axis {ax}; D1 pending run I)",
                        good.join(", ")
                    )
                };
                lines.push(format!(
                    "\n**Label, class {c}, {ax}: {lab}** (centres that pass all three tests per level: {}).\n",
                    if agg.is_empty() { "none".to_string() } else { dict_repr(&agg) }
                ));
                label_rows.push(format!("{c}\t{ax}\t{lab}\t{}", dict_repr(&agg)));
            }
            md_all.push(((c.clone(), ax.to_string()), lines));
        }
    }
    for ((c, ax), lines) in &md_all {
        write_lines(&a.out, &format!("profile-{c}-{ax}.md"), lines)?;
    }
    let mut head: Vec<String> = ["class", "centre", "axis", "level"]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    for m in MN {
        for k in ["n", "net", "wr", "dd", "m_lo", "m_hi"] {
            head.push(format!("{m}_{k}"));
        }
    }
    head.extend(
        [
            "sum_n",
            "sum_net",
            "worst_month_m",
            "dn_vs_widest",
            "dnet_vs_widest",
            "wr_diff",
        ]
        .iter()
        .map(|s| (*s).to_string()),
    );
    let head_refs: Vec<&str> = head.iter().map(String::as_str).collect();
    write_tsv(&a.out, "profiles.tsv", &head_refs, &sumrows)?;
    write_tsv(
        &a.out,
        "profile-labels.tsv",
        &["class", "axis", "label", "centres_passing"],
        &label_rows,
    )?;
    println!(
        "{} level rows, {} labels; files in {}",
        sumrows.len(),
        label_rows.len(),
        a.out.display()
    );
    Ok(())
}
