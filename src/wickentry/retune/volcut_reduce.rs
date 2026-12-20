//! TK-1125 volatility cut-off study, the four reducers that were still Python, moved into Rust (В-339; verifier RETURN 21.12.2026, second return):
//!
//! * [`cmd_finebins`]: the money per FINE NATR bin (step 0.25 % of the price, owner: «по 025 считай»): bin counts, medians over the 4 phases, the coin-day top, the cumulative kept / thrown lines (replaces `volcut_finebins.py`);
//! * [`cmd_onemoment`]: positions and armed windows binned at ONE moment, the first fill and the arming, the join of a position to its window, the headline shares above 1 % (replaces `volcut_onemoment.py`);
//! * [`cmd_step0`]: the counts-only step 0 (positions, coin-days and the share of armed windows per bin; it never reads the `usd` column) (replaces `volcut_step0.py`);
//! * [`cmd_summary`]: the compact README tables of the form scan, the distribution of the forms by months with S > 0, the best forms, the re-deal null and the label words (replaces `volcut_natr_summary.py`).
//!
//! Python only calls these. The output is byte-equal to what the four scripts wrote (the number formats, the compensated `sum` and the `median` of Python are in `volcut.rs`; the bins are the same `(lower, upper]` rule).

use super::natr::{EDGES, MDAYS, MONTHS};
use super::volcut::{
    bin_index, bin_names, fld, fmt_f, fo, int, median, num, parse_cells, py_sum, write_file,
    write_lines, Tsv, MN, PHASES,
};
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, usize_from_f64};
use anyhow::{bail, Result};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

const D0: f64 = 10_000.0;
const DAY_MS: i64 = 86_400_000;

fn cnt(n: usize) -> f64 {
    f64_from_usize(n)
}

fn mdays(mi: usize) -> f64 {
    MDAYS.get(mi).copied().unwrap_or(f64::NAN)
}

fn mname(mi: usize) -> &'static str {
    MN.get(mi).copied().unwrap_or("?")
}

fn name_of(v: &[String], b: usize) -> &str {
    v.get(b).map_or("", String::as_str)
}

/// The index of (centre, month, phase) in a flat table.
fn slot3(ci: usize, m: usize, ph: usize) -> usize {
    (ci * MONTHS.len() + m) * PHASES.len() + ph
}

/// The index of (centre, phase) in a flat table.
fn slot2(ci: usize, ph: usize) -> usize {
    ci * PHASES.len() + ph
}

/// Python `f"{x:+.{d}f}"`.
fn fmt_plus(x: f64, d: usize) -> String {
    format!("{x:+.d$}")
}

/// The script's `med(v)`: unknowns out, then the median and the first minimum and maximum (Python's `min` / `max` keep the first of equal items); none left = `None`.
pub fn med3(v: impl IntoIterator<Item = f64>) -> Option<(f64, f64, f64)> {
    let k: Vec<f64> = v.into_iter().filter(|x| !x.is_nan()).collect();
    let first = *k.first()?;
    let (mut lo, mut hi) = (first, first);
    for &x in &k {
        if x < lo {
            lo = x;
        }
        if x > hi {
            hi = x;
        }
    }
    Some((median(&k), lo, hi))
}

/// `100 * a / b`, unknown when `b` is zero (the scripts' `pct`).
pub fn share(a: f64, b: f64) -> f64 {
    if b == 0.0 {
        f64::NAN
    } else {
        100.0 * a / b
    }
}

fn dump(root: &Path, class: &str, file: &str) -> PathBuf {
    root.join(format!("l-{class}")).join(file)
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the fine bins

/// The fixed fine edges, % of the price: 0.25, 0.5 ... 3.0 (owner: «по 025 считай»).
pub const FINE_EDGES: [f64; 12] = [
    0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 2.5, 2.75, 3.0,
];

/// The names of the 14 bins: `<= 0.25`, `(0.25, 0.5]` ... `(2.75, 3]`, `> 3`, `unknown`.
pub fn fine_bin_names() -> Vec<String> {
    let g = |x: f64| super::volcut::fmt_g(x, 6);
    let mut v = vec![format!(
        "<= {}",
        g(FINE_EDGES.first().copied().unwrap_or(0.0))
    )];
    for w in FINE_EDGES.windows(2) {
        if let [a, b] = w {
            v.push(format!("({}, {}]", g(*a), g(*b)));
        }
    }
    v.push(format!(
        "> {}",
        g(FINE_EDGES.last().copied().unwrap_or(0.0))
    ));
    v.push("unknown".to_string());
    v
}

/// Statistics of the positions of one (phase, month, bin).
pub struct FineSt {
    pub n: f64,
    pub net: f64,
    pub pct: f64,
    pub per: f64,
    pub win: f64,
    pub worst: f64,
    pub cd: f64,
    pub top: f64,
    pub topsh: f64,
}

/// `rows` = (coin, UTC day of the entry, net $) in the order of the dump; `days` = the block's days.
pub fn fine_stats(rows: &[(&str, i64, f64)], days: f64) -> FineSt {
    if rows.is_empty() {
        return FineSt {
            n: 0.0,
            net: 0.0,
            pct: 0.0,
            per: f64::NAN,
            win: f64::NAN,
            worst: f64::NAN,
            cd: 0.0,
            top: f64::NAN,
            topsh: f64::NAN,
        };
    }
    let n = cnt(rows.len());
    let net = py_sum(rows.iter().map(|r| r.2));
    // the coin-days in the order of their first position: `max` keeps the first of equal |net|
    let mut idx: HashMap<(&str, i64), usize> = HashMap::new();
    let mut cds: Vec<f64> = Vec::new();
    for &(c, d, u) in rows {
        let i = *idx.entry((c, d)).or_insert_with(|| {
            cds.push(0.0);
            cds.len() - 1
        });
        if let Some(x) = cds.get_mut(i) {
            *x += u;
        }
    }
    let mut top = cds.first().copied().unwrap_or(f64::NAN);
    for &x in &cds {
        if x.abs() > top.abs() {
            top = x;
        }
    }
    let wins = rows.iter().filter(|r| r.2 > 0.0).count();
    let mut worst = f64::INFINITY;
    for r in rows {
        if r.2 < worst {
            worst = r.2;
        }
    }
    FineSt {
        n,
        net,
        pct: 100.0 * net / D0 * 30.0 / days,
        per: net / n,
        win: 100.0 * cnt(wins) / n,
        worst,
        cd: cnt(cds.len()),
        top,
        topsh: if net.abs() >= 1.0 {
            100.0 * top / net
        } else {
            f64::NAN
        },
    }
}

/// The columns of the per-bin table: header, the value, decimals, and whether the median runs over all phases (the counts) or over the phases that hold a position.
type Col = (&'static str, fn(&FineSt) -> f64, usize, bool);
const COLS: [Col; 9] = [
    ("positions", |s| s.n, 0, true),
    ("net $", |s| s.net, 0, true),
    ("net % of D0 per 30 d", |s| s.pct, 1, true),
    ("net $ per position", |s| s.per, 1, false),
    ("win rate %", |s| s.win, 0, false),
    ("worst position $", |s| s.worst, 0, false),
    ("coin-days", |s| s.cd, 0, true),
    ("top coin-day net $", |s| s.top, 0, false),
    ("top coin-day, % of the bin's net", |s| s.topsh, 0, false),
];

/// `median [min - max]` with `d` decimals; empty when unknown.
fn band(m: Option<(f64, f64, f64)>, d: usize) -> String {
    m.map_or(String::new(), |(a, lo, hi)| {
        format!("{} [{} - {}]", fmt_f(a, d), fmt_f(lo, d), fmt_f(hi, d))
    })
}

pub struct FineArgs {
    pub root: PathBuf,
    pub out: PathBuf,
    /// `1000=hbest,2000=hr7,3000=ctrl1`
    pub cells: String,
    /// the Chronicle amendment named in the header
    pub amend: String,
}

/// One position of the dump: (cell, month, phase) indexes, coin, UTC day of the entry, NATR 3 h, net $.
struct FineRow<'a> {
    coin: &'a str,
    day: i64,
    natr: f64,
    usd: f64,
}

/// The kept / thrown line of one threshold in one phase: positions kept, net kept, positions thrown, net thrown.
type Cum = (f64, f64, f64, f64);

pub fn cmd_finebins(a: &FineArgs) -> Result<()> {
    let cells = parse_cells(&a.cells)?;
    std::fs::create_dir_all(&a.out)?;
    let bins = fine_bin_names();
    let nb = bins.len();
    let ne = FINE_EDGES.len();
    let mut md: Vec<String> = Vec::new();
    let mut cum_md: Vec<String> = Vec::new();
    let mut cum_rows: Vec<String> = Vec::new();
    let (mut chk_all, mut chk_bad) = (0usize, 0usize);
    let mut chk_lines: Vec<String> = Vec::new();
    md.push(format!("# TK-1125 vol-cut: NATR money per FINE bin (label table; Chronicle amendment {}; no engine, no rule, nothing dropped)\n", a.amend));
    md.push("NATR3 at the decision second of the first fill, % of the price; bin = (lower, upper]; month = the block of the position; median over the 4 phases [min - max]; D0 = 10 000 $; net % of D0 per 30 days uses the block days 31 / 30 / 18; coin-day = coin x UTC day of the entry; top coin-day = the coin-day with the largest |net| in the bin, its net as % of the bin's net (can exceed 100 % or be negative; n/a when |bin net| < 1 $).\n".to_string());
    cum_md.push("# TK-1125 vol-cut: cumulative net from the top bin down. «> X» = his form: KEEPS positions with NATR3 > X, THROWS NATR3 <= X. Per threshold: the KEPT book (positions and net $ with NATR3 > X) and the THROWN part (the rest); median over the 4 phases [min - max]. A thrown net > 0 = the form loses that money. The kept part is as registered in PS-1435; its label in PS-1435 («what a cut would throw») is corrected by PS-1436; the thrown part is the complement, added after the correction.\n".to_string());
    for cls in ["i", "open"] {
        let pos = Tsv::read(&dump(&a.root, cls, "positions.tsv"))?;
        let bkp = dump(&a.root, cls, "book.tsv");
        let bk = if bkp.exists() {
            Some(Tsv::read(&bkp)?)
        } else {
            None
        };
        let mut book: HashMap<(&str, &str, &str), i64> = HashMap::new();
        if let Some(b) = &bk {
            let (bc, bp, bb, bn) = (
                b.col("cell")?,
                b.col("part")?,
                b.col("block")?,
                b.col("n_pos")?,
            );
            for r in &b.rows {
                book.insert((fld(r, bc), fld(r, bp), fld(r, bb)), int(fld(r, bn))?);
            }
        }
        let (ic, ip, ib, io, it, i3, iu) = (
            pos.col("cell")?,
            pos.col("phase")?,
            pos.col("block")?,
            pos.col("coin")?,
            pos.col("t_in")?,
            pos.col("natr3_pct")?,
            pos.col("usd")?,
        );
        // the rows of a (centre, phase, month), in the order of the dump
        let mut by: Vec<Vec<FineRow>> = (0..cells.len() * PHASES.len() * MONTHS.len())
            .map(|_| Vec::new())
            .collect();
        for r in &pos.rows {
            let (Some(ci), Some(ph), Some(m)) = (
                cells.iter().position(|(id, _)| id == fld(r, ic)),
                PHASES.iter().position(|p| *p == fld(r, ip)),
                MONTHS.iter().position(|k| *k == fld(r, ib)),
            ) else {
                continue;
            };
            let row = FineRow {
                coin: fld(r, io),
                day: int(fld(r, it))?.div_euclid(DAY_MS),
                natr: num(fld(r, i3))?,
                usd: num(fld(r, iu))?,
            };
            if let Some(v) = by.get_mut(slot3(ci, m, ph)) {
                v.push(row);
            }
        }
        for (ci, (cid, name)) in cells.iter().enumerate() {
            for (mi, m) in MONTHS.iter().enumerate() {
                // res[phase][bin], cum[phase][k] with k running from the top threshold down
                let mut res: Vec<Vec<FineSt>> = Vec::new();
                let mut cum: Vec<Vec<Cum>> = Vec::new();
                for (pi, ph) in PHASES.iter().enumerate() {
                    let rows = by.get(slot3(ci, mi, pi)).map_or(&[][..], Vec::as_slice);
                    let mut bins_rows: Vec<Vec<(&str, i64, f64)>> =
                        (0..nb).map(|_| Vec::new()).collect();
                    for r in rows {
                        if let Some(v) = bins_rows.get_mut(bin_index(r.natr, &FINE_EDGES)) {
                            v.push((r.coin, r.day, r.usd));
                        }
                    }
                    let st: Vec<FineSt> =
                        bins_rows.iter().map(|x| fine_stats(x, mdays(mi))).collect();
                    chk_all += 1;
                    let tot: usize = bins_rows.iter().map(Vec::len).sum();
                    let in_book = book.get(&(cid.as_str(), *ph, *m)).copied();
                    if tot != rows.len()
                        || in_book.is_some_and(|b| i64::try_from(tot).ok() != Some(b))
                    {
                        chk_bad += 1;
                        chk_lines.push(format!(
                            "MISMATCH class {cls} cell {cid} phase {ph} {m}: bins {tot}, dump {}, book {}",
                            rows.len(),
                            in_book.map_or("None".to_string(), |b| b.to_string())
                        ));
                    }
                    let tn: f64 = st.iter().map(|s| s.n).sum::<f64>();
                    let tnet = py_sum(st.iter().map(|s| s.net));
                    let (mut n, mut net) = (0.0f64, 0.0f64);
                    let mut line: Vec<Cum> = Vec::new();
                    // bin index k = the bin above edge k-1: the form «> EDGES[k-1]» KEEPS bins k .. 12 and throws the rest
                    for k in (1..=ne).rev() {
                        let s = st.get(k);
                        n += s.map_or(0.0, |s| s.n);
                        net += s.map_or(0.0, |s| s.net);
                        line.push((n, net, tn - n, tnet - net));
                    }
                    cum.push(line);
                    res.push(st);
                }
                let p0 = res.first();
                md.push(format!(
                    "\n## {name}, class {cls}, {} ({} days): positions {} in phase 0\n",
                    mname(mi),
                    mdays(mi),
                    fmt_f(p0.map_or(0.0, |s| s.iter().map(|x| x.n).sum::<f64>()), 0)
                ));
                md.push(format!(
                    "| NATR3 bin (% of the price) | {} |",
                    COLS.iter().map(|c| c.0).collect::<Vec<_>>().join(" | ")
                ));
                md.push(format!("|---|{}", "---|".repeat(COLS.len())));
                for b in 0..nb {
                    let col_b: Vec<&FineSt> = res.iter().filter_map(|ph| ph.get(b)).collect();
                    let cells_txt: Vec<String> = COLS
                        .iter()
                        .map(|&(_, f, d, all)| {
                            band(
                                med3(col_b.iter().filter(|s| all || s.n > 0.0).map(|s| f(s))),
                                d,
                            )
                        })
                        .collect();
                    let ns: Vec<f64> = col_b.iter().map(|s| s.n).collect();
                    let thin = if median(&ns) < 10.0 {
                        " (thin: median phase < 10 positions)"
                    } else {
                        ""
                    };
                    md.push(format!(
                        "| {}{thin} | {} |",
                        name_of(&bins, b),
                        cells_txt.join(" | ")
                    ));
                }
                let mut parts: Vec<String> = Vec::new();
                for (j, k) in (1..=ne).rev().enumerate() {
                    let pick =
                        |f: fn(&Cum) -> f64| med3(cum.iter().filter_map(|l| l.get(j)).map(f));
                    let nn = pick(|c| c.0);
                    let nt = pick(|c| c.1);
                    let tn_ = pick(|c| c.2);
                    let tt_ = pick(|c| c.3);
                    let (Some(nn), Some(nt), Some(tn_), Some(tt_)) = (nn, nt, tn_, tt_) else {
                        bail!("cumulative line without a phase");
                    };
                    let edge =
                        super::volcut::fmt_g(FINE_EDGES.get(k - 1).copied().unwrap_or(f64::NAN), 6);
                    parts.push(format!(
                        "> {edge}: kept {} pos {} $ [{} .. {}], thrown {} pos {} $ [{} .. {}]",
                        fmt_f(nn.0, 0),
                        fmt_plus(nt.0, 0),
                        fmt_plus(nt.1, 0),
                        fmt_plus(nt.2, 0),
                        fmt_f(tn_.0, 0),
                        fmt_plus(tt_.0, 0),
                        fmt_plus(tt_.1, 0),
                        fmt_plus(tt_.2, 0)
                    ));
                    cum_rows.push(format!(
                        "{name}\t{cls}\t{m}\t{edge}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                        fmt_f(nn.0, 1),
                        fmt_f(nt.0, 2),
                        fmt_f(nt.1, 2),
                        fmt_f(nt.2, 2),
                        fmt_f(tn_.0, 1),
                        fmt_f(tt_.0, 2),
                        fmt_f(tt_.1, 2),
                        fmt_f(tt_.2, 2)
                    ));
                }
                cum_md.push(format!(
                    "\n**{name}, class {cls}, {}:** {}",
                    mname(mi),
                    parts.join(" · ")
                ));
            }
        }
    }
    let mut check = format!(
        "\nCHECK: the bins add to the dump's positions (and to the engine book's n_pos) in {} of {chk_all} (class, centre, month, phase) cells; mismatches {chk_bad}.",
        chk_all - chk_bad
    );
    for l in chk_lines.iter().take(20) {
        check.push('\n');
        check.push_str(l);
    }
    md.insert(1, check);
    write_lines(&a.out, "fine-bins.md", &md)?;
    write_lines(&a.out, "fine-cum.md", &cum_md)?;
    let mut tsv = String::from("centre\tclass\tmonth\tabove_x\tkept_positions_median\tkept_net_median\tkept_net_min\tkept_net_max\tthrown_positions_median\tthrown_net_median\tthrown_net_min\tthrown_net_max\n");
    for r in &cum_rows {
        tsv.push_str(r);
        tsv.push('\n');
    }
    write_file(&a.out.join("fine-cum.tsv"), &tsv)?;
    println!(
        "files in {}: fine-bins.md fine-cum.md fine-cum.tsv; check cells {chk_all}, mismatches {chk_bad}",
        a.out.display()
    );
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------------------
// step 0: counts only

pub struct Step0Args {
    pub root: PathBuf,
    pub cells: String,
}

/// Step 0 (PS-1433 part 1): the counts of positions and coin-days per NATR3 bin x month x centre and the share of the armed windows, printed to stdout. The `usd` column is never named.
pub fn cmd_step0(a: &Step0Args) -> Result<()> {
    let cells = parse_cells(&a.cells)?;
    let bins = bin_names(&EDGES)?;
    for cls in ["i", "open"] {
        let pos = Tsv::read(&dump(&a.root, cls, "positions.tsv"))?;
        let win = Tsv::read(&dump(&a.root, cls, "windows-nat.tsv"))?;
        let (pc, pp, pb, po, pt, p3) = (
            pos.col("cell")?,
            pos.col("phase")?,
            pos.col("block")?,
            pos.col("coin")?,
            pos.col("t_close")?,
            pos.col("natr3_pct")?,
        );
        let (wc, wp, wb, wa, ws, w3) = (
            win.col("cell")?,
            win.col("phase")?,
            win.col("block")?,
            win.col("armed_s")?,
            win.col("status")?,
            win.col("natr3_pct")?,
        );
        for (cid, name) in &cells {
            let p: Vec<&Vec<String>> = pos
                .rows
                .iter()
                .filter(|r| fld(r, pc) == cid && fld(r, pp) == "0")
                .collect();
            let w: Vec<&Vec<String>> = win
                .rows
                .iter()
                .filter(|r| fld(r, wc) == cid && fld(r, wp) == "0")
                .collect();
            println!("\n## class {cls}, centre {name} (cell {cid}), phase 0: positions | coin-days per NATR3 bin, and share of armed windows %");
            println!(
                "| bin | {} |",
                MONTHS
                    .iter()
                    .map(|m| format!("{m} positions / coin-days / armed-window share %"))
                    .collect::<Vec<_>>()
                    .join(" | ")
            );
            println!("|---|{}", "---|".repeat(MONTHS.len()));
            // per month: (positions, armed windows, lowest NATR3 of an armed window, positions with unknown NATR3), then per bin (positions, coin-days, share)
            let mut tot: Vec<(usize, usize, f64, usize)> = Vec::new();
            let mut cellv: Vec<Vec<String>> = (0..bins.len()).map(|_| Vec::new()).collect();
            for m in MONTHS {
                let pm: Vec<&&Vec<String>> = p.iter().filter(|r| fld(r, pb) == m).collect();
                let mut wm: Vec<f64> = Vec::new();
                for r in w.iter().filter(|r| fld(r, wb) == m) {
                    if int(fld(r, wa))? > 0 && fld(r, ws) == "0" {
                        wm.push(num(fld(r, w3))?);
                    }
                }
                let mut pn: Vec<(usize, i64, &str)> = Vec::new();
                let mut unknown = 0usize;
                for r in &pm {
                    let x = num(fld(r, p3))?;
                    if x.is_nan() {
                        unknown += 1;
                    }
                    pn.push((
                        bin_index(x, &EDGES),
                        int(fld(r, pt))?.div_euclid(DAY_MS),
                        fld(r, po),
                    ));
                }
                for (b, slot) in cellv.iter_mut().enumerate() {
                    let n = pn.iter().filter(|x| x.0 == b).count();
                    let cd: HashSet<(&str, i64)> =
                        pn.iter().filter(|x| x.0 == b).map(|x| (x.2, x.1)).collect();
                    let kb = wm.iter().filter(|&&x| bin_index(x, &EDGES) == b).count();
                    let sh = if wm.is_empty() {
                        f64::NAN
                    } else {
                        100.0 * cnt(kb) / cnt(wm.len())
                    };
                    slot.push(format!("{n} / {} / {}", cd.len(), fmt_f(sh, 1)));
                }
                let mut low: Option<f64> = None;
                for &x in wm.iter().filter(|x| !x.is_nan()) {
                    if low.is_none_or(|l| x < l) {
                        low = Some(x);
                    }
                }
                tot.push((pm.len(), wm.len(), low.unwrap_or(f64::NAN), unknown));
            }
            for (b, row) in cellv.iter().enumerate() {
                println!("| {} | {} |", name_of(&bins, b), row.join(" | "));
            }
            println!(
                "| all positions / armed windows / lowest NATR3 of an armed window % / positions with unknown NATR3 | {} |",
                tot.iter()
                    .map(|t| format!("{} / {} / {} / {}", t.0, t.1, fmt_f(t.2, 3), t.3))
                    .collect::<Vec<_>>()
                    .join(" | ")
            );
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------------------
// positions and windows at one moment

/// The 8 fixed edges of PS-1433 give 10 bins; the bins above 1 % are (1, 1.5], (1.5, 2], > 2 (indexes 6, 7, 8).
/// Python iterated the `set` of those three in the order of its hash slots: 8, 6, 7; the dollar sums keep that order.
const ABOVE1: [usize; 3] = [8, 6, 7];

fn above1(b: usize) -> bool {
    ABOVE1.contains(&b)
}

pub struct MomentArgs {
    pub root: PathBuf,
    pub out: PathBuf,
    pub cells: String,
}

struct PRow<'a> {
    coin: &'a str,
    t_in: i64,
    t_close: i64,
    natr: f64,
    usd: f64,
    month: Option<usize>,
}

struct WRow<'a> {
    coin: &'a str,
    d: i64,
    wend: i64,
    armed_s: i64,
    status0: bool,
    natr: f64,
    month: Option<usize>,
}

/// The positions of a (cell, phase) joined to their windows: a position belongs to the window of its coin with D <= t_in < wend.
pub struct Joined {
    /// the window of each position
    pub pw: Vec<Option<usize>>,
    /// the positions of each window, in the order of the dump
    pub inwin: Vec<Vec<usize>>,
    pub unjoined: usize,
}

/// `windows` = (coin, D, wend) in the order of the dump; `positions` = (coin, t_in).
pub fn join_windows(windows: &[(&str, i64, i64)], positions: &[(&str, i64)]) -> Joined {
    let mut bycoin: HashMap<&str, Vec<(i64, i64, usize)>> = HashMap::new();
    for (wi, w) in windows.iter().enumerate() {
        bycoin.entry(w.0).or_default().push((w.1, w.2, wi));
    }
    for v in bycoin.values_mut() {
        v.sort_by_key(|e| (e.0, e.1));
    }
    let pw: Vec<Option<usize>> = positions
        .iter()
        .map(|&(coin, t)| {
            let l = bycoin.get(coin)?;
            let i = l.partition_point(|e| e.0 <= t).checked_sub(1)?;
            let e = l.get(i)?;
            (e.0 <= t && t < e.1).then_some(e.2)
        })
        .collect();
    let mut inwin: Vec<Vec<usize>> = (0..windows.len()).map(|_| Vec::new()).collect();
    for (pi, w) in pw.iter().enumerate() {
        if let Some(v) = w.and_then(|wi| inwin.get_mut(wi)) {
            v.push(pi);
        }
    }
    let unjoined = pw.iter().filter(|w| w.is_none()).count();
    Joined {
        pw,
        inwin,
        unjoined,
    }
}

/// The three largest of a counter: by count (largest first), then by key.
pub fn top3<K: Ord + Copy>(c: &HashMap<K, usize>) -> Vec<(K, usize)> {
    let mut v: Vec<(K, usize)> = c.iter().map(|(k, n)| (*k, *n)).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v.truncate(3);
    v
}

struct MonthT<'a> {
    n: usize,
    nw: usize,
    pos_fill: Vec<usize>,
    usd_fill: Vec<f64>,
    cd: Vec<HashMap<(&'a str, i64), usize>>,
    win_fill: Vec<usize>,
    nofill: usize,
    win_arm: Vec<usize>,
    sec_arm: Vec<i64>,
    win_gave: Vec<usize>,
    pos_arm: Vec<usize>,
    cd_close: usize,
    cd_entry: usize,
}

fn month_tables<'a>(
    p: &[PRow<'a>],
    w: &[WRow<'a>],
    j: &Joined,
    mi: usize,
    nb: usize,
) -> MonthT<'a> {
    let pm: Vec<_> = p
        .iter()
        .enumerate()
        .filter(|(_, x)| x.month == Some(mi))
        .collect();
    let mut t = MonthT {
        n: pm.len(),
        nw: 0,
        pos_fill: vec![0; nb],
        usd_fill: vec![0.0; nb],
        cd: (0..nb).map(|_| HashMap::new()).collect(),
        win_fill: vec![0; nb],
        nofill: 0,
        win_arm: vec![0; nb],
        sec_arm: vec![0; nb],
        win_gave: vec![0; nb],
        pos_arm: vec![0; nb],
        cd_close: 0,
        cd_entry: 0,
    };
    for &(_, x) in &pm {
        let b = bin_index(x.natr, &EDGES);
        if let Some(v) = t.pos_fill.get_mut(b) {
            *v += 1;
        }
        if let Some(v) = t.usd_fill.get_mut(b) {
            *v += x.usd;
        }
        if let Some(c) = t.cd.get_mut(b) {
            *c.entry((x.coin, x.t_in.div_euclid(DAY_MS))).or_insert(0) += 1;
        }
    }
    for (wi, x) in w.iter().enumerate() {
        if x.month != Some(mi) || !x.status0 || x.armed_s <= 0 {
            continue;
        }
        t.nw += 1;
        let ab = bin_index(x.natr, &EDGES);
        if let Some(v) = t.win_arm.get_mut(ab) {
            *v += 1;
        }
        if let Some(v) = t.sec_arm.get_mut(ab) {
            *v += x.armed_s;
        }
        let ps = j.inwin.get(wi).map_or(&[][..], Vec::as_slice);
        // the first position of the window by its entry (the first of equal times)
        let mut first: Option<&PRow> = None;
        for &pi in ps {
            if let Some(q) = p.get(pi) {
                if first.is_none_or(|f| q.t_in < f.t_in) {
                    first = Some(q);
                }
            }
        }
        if let Some(f) = first {
            if let Some(v) = t.win_fill.get_mut(bin_index(f.natr, &EDGES)) {
                *v += 1;
            }
            if let Some(v) = t.win_gave.get_mut(ab) {
                *v += 1;
            }
        } else {
            t.nofill += 1;
        }
    }
    for &(pi, _) in &pm {
        if let Some(x) = j.pw.get(pi).copied().flatten().and_then(|wi| w.get(wi)) {
            if let Some(v) = t.pos_arm.get_mut(bin_index(x.natr, &EDGES)) {
                *v += 1;
            }
        }
    }
    t.cd_close = pm
        .iter()
        .map(|(_, x)| (x.coin, x.t_close.div_euclid(DAY_MS)))
        .collect::<HashSet<_>>()
        .len();
    t.cd_entry = pm
        .iter()
        .map(|(_, x)| (x.coin, x.t_in.div_euclid(DAY_MS)))
        .collect::<HashSet<_>>()
        .len();
    t
}

fn get_u(v: &[usize], b: usize) -> usize {
    v.get(b).copied().unwrap_or(0)
}

fn sum_above(v: &[usize]) -> usize {
    ABOVE1.iter().map(|&b| get_u(v, b)).sum()
}

fn render_moment(
    cls: &str,
    name: &str,
    cell: &str,
    ts: &[MonthT],
    unjoined: usize,
    bins: &[String],
    tsv_rows: &mut Vec<String>,
) -> Vec<String> {
    let mut l = vec![format!("\n## class {cls}, centre {name} (cell {cell}), phase 0: positions and windows at ONE moment (positions unjoined to a window: {unjoined})")];
    for (mi, t) in ts.iter().enumerate() {
        let (n, nw) = (t.n, t.nw);
        let wf: usize = t.win_fill.iter().sum();
        let cd_all = t.cd_entry;
        l.push(format!("\n### {name}, class {cls}, {}: {n} positions, {nw} armed windows, {wf} windows with >= 1 position, {} armed windows with no position; distinct coin-days {cd_all} by the day of the entry, {} by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)", mname(mi), t.nofill, t.cd_close));
        l.push("\n**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)\n".to_string());
        l.push("| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |".to_string());
        l.push("|---|---|---|---|---|---|---|---|".to_string());
        for (b, bn) in bins.iter().enumerate() {
            let k = get_u(&t.pos_fill, b);
            let empty = HashMap::new();
            let c = t.cd.get(b).unwrap_or(&empty);
            let tp = top3(c);
            let tt: usize = tp.iter().map(|x| x.1).sum();
            let tops = if tp.is_empty() {
                String::new()
            } else {
                format!(
                    "{} = {tt} ({} %)",
                    tp.iter()
                        .map(|x| x.1.to_string())
                        .collect::<Vec<_>>()
                        .join(" + "),
                    fo(share(cnt(tt), cnt(k)), 0)
                )
            };
            let mean_cd = fo(
                if c.is_empty() {
                    f64::NAN
                } else {
                    cnt(k) / cnt(c.len())
                },
                2,
            );
            let maxc = c.values().copied().max().unwrap_or(0);
            l.push(format!(
                "| {bn} | {k} | {} | {} | {} | {} | {mean_cd} / {maxc} | {tops} |",
                fo(share(cnt(k), cnt(n)), 1),
                get_u(&t.win_fill, b),
                fo(share(cnt(get_u(&t.win_fill, b)), cnt(wf)), 1),
                c.len()
            ));
            for (rank, ((coin, day), v)) in tp.iter().enumerate() {
                tsv_rows.push(format!(
                    "{name}\t{cls}\t{}\t{bn}\t{}\t{coin}\t{day}\t{v}\t{k}",
                    MONTHS.get(mi).copied().unwrap_or("?"),
                    rank + 1
                ));
            }
        }
        l.push(format!(
            "| all | {n} | 100.0 | {wf} | 100.0 | {cd_all} | {} | |",
            fo(
                if cd_all == 0 {
                    f64::NAN
                } else {
                    cnt(n) / cnt(cd_all)
                },
                2
            )
        ));
        l.push(format!(
            "| armed windows with no position (no fill moment) | 0 | | {} | | | | |",
            t.nofill
        ));
        l.push("\n**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)\n".to_string());
        l.push("| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |".to_string());
        l.push("|---|---|---|---|---|---|---|---|".to_string());
        let sa: i64 = t.sec_arm.iter().sum();
        for (b, bn) in bins.iter().enumerate() {
            l.push(format!(
                "| {bn} | {} | {} | {} | {} | {} | {} | {} |",
                get_u(&t.win_arm, b),
                fo(share(cnt(get_u(&t.win_arm, b)), cnt(nw)), 1),
                fo(
                    share(
                        f64_from_i64(t.sec_arm.get(b).copied().unwrap_or(0)),
                        f64_from_i64(sa)
                    ),
                    1
                ),
                get_u(&t.win_gave, b),
                fo(
                    share(cnt(get_u(&t.win_gave, b)), cnt(get_u(&t.win_arm, b))),
                    1
                ),
                get_u(&t.pos_arm, b),
                fo(share(cnt(get_u(&t.pos_arm, b)), cnt(n)), 1)
            ));
        }
    }
    l
}

/// The headline lists of one month over the phases.
#[derive(Default)]
struct Head {
    positions: Vec<f64>,
    net: Vec<f64>,
    pos_above_fill: Vec<f64>,
    net_above_fill: Vec<f64>,
    win_above_fill: Vec<f64>,
    win_above_arm: Vec<f64>,
    sec_above_arm: Vec<f64>,
    pos_above_arm: Vec<f64>,
    rate_above: Vec<f64>,
    rate_below: Vec<f64>,
}

/// `median [min - max]` over the known values, or `n/a`.
pub fn cell_txt(v: &[f64], d: usize) -> String {
    med3(v.iter().copied()).map_or("n/a".to_string(), |(m, lo, hi)| {
        format!("{} [{} - {}]", fmt_f(m, d), fmt_f(lo, d), fmt_f(hi, d))
    })
}

type Sel = fn(&Head) -> &Vec<f64>;
const MOMENT_ROWS: [(&str, Option<Sel>); 9] = [
    ("positions (count)", Some(|h| &h.positions)),
    ("net $ of all positions", Some(|h| &h.net)),
    ("positions above 1 %, % of positions (at the first fill)", Some(|h| &h.pos_above_fill)),
    ("net $ above 1 %, % of net $ (at the first fill; n/a when the net <= 0)", Some(|h| &h.net_above_fill)),
    ("windows with a position above 1 %, % of windows with a position (at the first fill)", Some(|h| &h.win_above_fill)),
    ("armed windows above 1 %, % of armed windows (at arming)", Some(|h| &h.win_above_arm)),
    ("armed seconds above 1 %, % of armed seconds (at arming)", Some(|h| &h.sec_above_arm)),
    ("positions whose window armed above 1 %, % of positions (at arming)", Some(|h| &h.pos_above_arm)),
    ("windows that give a position: armed above 1 % / armed at or below 1 % (% of the bin's windows)", None),
];

pub fn cmd_onemoment(a: &MomentArgs) -> Result<()> {
    let cells = parse_cells(&a.cells)?;
    let bins = bin_names(&EDGES)?;
    let nb = bins.len();
    std::fs::create_dir_all(&a.out)?;
    let mut tsv_rows: Vec<String> = Vec::new();
    let mut md = vec![
        "# TK-1125 vol-cut step 0 FIX: positions and windows at ONE moment (tables from the dumps, no engine; `volcut_onemoment.py`)\n".to_string(),
        "Phase 0 tables below; the headline table per class and centre gives the median [min - max] over the 4 phases. A label, no verdict.".to_string(),
    ];
    let mut hl = vec![
        "# TK-1125 vol-cut step 0 FIX: the headline per month, median [min - max] over the 4 phases\n".to_string(),
        "Above 1 % = NATR3 > 1.0 (bins (1, 1.5], (1.5, 2], > 2). Month = the `block` of the position / window.".to_string(),
    ];
    for cls in ["i", "open"] {
        let pos = Tsv::read(&dump(&a.root, cls, "positions.tsv"))?;
        let win = Tsv::read(&dump(&a.root, cls, "windows-nat.tsv"))?;
        let (pc, pp, pb, po, pi_, pc2, p3, pu) = (
            pos.col("cell")?,
            pos.col("phase")?,
            pos.col("block")?,
            pos.col("coin")?,
            pos.col("t_in")?,
            pos.col("t_close")?,
            pos.col("natr3_pct")?,
            pos.col("usd")?,
        );
        let (wc, wp, wb, wo, wd, we, wa, ws, w3) = (
            win.col("cell")?,
            win.col("phase")?,
            win.col("block")?,
            win.col("coin")?,
            win.col("D")?,
            win.col("wend")?,
            win.col("armed_s")?,
            win.col("status")?,
            win.col("natr3_pct")?,
        );
        let np = PHASES.len();
        let mut ps: Vec<Vec<PRow>> = (0..cells.len() * np).map(|_| Vec::new()).collect();
        let mut ws_: Vec<Vec<WRow>> = (0..cells.len() * np).map(|_| Vec::new()).collect();
        for r in &pos.rows {
            let (Some(ci), Some(ph)) = (
                cells.iter().position(|(id, _)| id == fld(r, pc)),
                PHASES.iter().position(|p| *p == fld(r, pp)),
            ) else {
                continue;
            };
            let row = PRow {
                coin: fld(r, po),
                t_in: int(fld(r, pi_))?,
                t_close: int(fld(r, pc2))?,
                natr: num(fld(r, p3))?,
                usd: num(fld(r, pu))?,
                month: MONTHS.iter().position(|k| *k == fld(r, pb)),
            };
            if let Some(v) = ps.get_mut(slot2(ci, ph)) {
                v.push(row);
            }
        }
        for r in &win.rows {
            let (Some(ci), Some(ph)) = (
                cells.iter().position(|(id, _)| id == fld(r, wc)),
                PHASES.iter().position(|p| *p == fld(r, wp)),
            ) else {
                continue;
            };
            let row = WRow {
                coin: fld(r, wo),
                d: int(fld(r, wd))?,
                wend: int(fld(r, we))?,
                armed_s: int(fld(r, wa))?,
                status0: fld(r, ws) == "0",
                natr: num(fld(r, w3))?,
                month: MONTHS.iter().position(|k| *k == fld(r, wb)),
            };
            if let Some(v) = ws_.get_mut(slot2(ci, ph)) {
                v.push(row);
            }
        }
        for (ci, (cell, name)) in cells.iter().enumerate() {
            let mut heads: Vec<Head> = MONTHS.iter().map(|_| Head::default()).collect();
            for phi in 0..np {
                let p = ps.get(slot2(ci, phi)).map_or(&[][..], Vec::as_slice);
                let w = ws_.get(slot2(ci, phi)).map_or(&[][..], Vec::as_slice);
                let wk: Vec<(&str, i64, i64)> = w.iter().map(|x| (x.coin, x.d, x.wend)).collect();
                let pk: Vec<(&str, i64)> = p.iter().map(|x| (x.coin, x.t_in)).collect();
                let j = join_windows(&wk, &pk);
                let ts: Vec<MonthT> = (0..MONTHS.len())
                    .map(|mi| month_tables(p, w, &j, mi, nb))
                    .collect();
                if phi == 0 {
                    md.extend(render_moment(
                        cls,
                        name,
                        cell,
                        &ts,
                        j.unjoined,
                        &bins,
                        &mut tsv_rows,
                    ));
                }
                for (h, t) in heads.iter_mut().zip(&ts) {
                    let n = cnt(t.n);
                    let net = py_sum(t.usd_fill.iter().copied());
                    let wf = cnt(t.win_fill.iter().sum::<usize>());
                    let usd_above = py_sum(
                        ABOVE1
                            .iter()
                            .map(|&b| t.usd_fill.get(b).copied().unwrap_or(0.0)),
                    );
                    let arm_above = cnt(sum_above(&t.win_arm));
                    let below = |v: &[usize]| -> usize {
                        v.iter()
                            .enumerate()
                            .filter(|(b, _)| !above1(*b))
                            .map(|(_, x)| *x)
                            .sum()
                    };
                    h.positions.push(n);
                    h.net.push(net);
                    h.pos_above_fill.push(share(cnt(sum_above(&t.pos_fill)), n));
                    h.net_above_fill.push(if net > 0.0 {
                        share(usd_above, net)
                    } else {
                        f64::NAN
                    });
                    h.win_above_fill
                        .push(share(cnt(sum_above(&t.win_fill)), wf));
                    h.win_above_arm.push(share(arm_above, cnt(t.nw)));
                    h.sec_above_arm.push(share(
                        f64_from_i64(
                            ABOVE1
                                .iter()
                                .map(|&b| t.sec_arm.get(b).copied().unwrap_or(0))
                                .sum(),
                        ),
                        f64_from_i64(t.sec_arm.iter().sum()),
                    ));
                    h.pos_above_arm.push(share(cnt(sum_above(&t.pos_arm)), n));
                    h.rate_above
                        .push(share(cnt(sum_above(&t.win_gave)), arm_above));
                    h.rate_below
                        .push(share(cnt(below(&t.win_gave)), cnt(below(&t.win_arm))));
                }
            }
            hl.push(format!("\n## class {cls}, centre {name} (cell {cell})\n"));
            hl.push(format!(
                "| row | {} |",
                (0..MONTHS.len()).map(mname).collect::<Vec<_>>().join(" | ")
            ));
            hl.push(format!("|---|{}", "---|".repeat(MONTHS.len())));
            for (label, sel) in MOMENT_ROWS {
                let cellsv: Vec<String> = heads
                    .iter()
                    .map(|h| match sel {
                        Some(f) => cell_txt(f(h), 0),
                        None => format!(
                            "{} / {}",
                            cell_txt(&h.rate_above, 0),
                            cell_txt(&h.rate_below, 0)
                        ),
                    })
                    .collect();
                hl.push(format!("| {label} | {} |", cellsv.join(" | ")));
            }
        }
    }
    write_lines(&a.out, "onemoment-tables.md", &md)?;
    write_lines(&a.out, "onemoment-headline.md", &hl)?;
    let mut tsv =
        String::from("centre\tclass\tmonth\tbin\trank\tcoin\tutc_day\tpositions\tbin_positions\n");
    for r in &tsv_rows {
        tsv.push_str(r);
        tsv.push('\n');
    }
    write_file(&a.out.join("onemoment-topcoindays.tsv"), &tsv)?;
    println!(
        "files in {}: onemoment-tables.md onemoment-headline.md onemoment-topcoindays.tsv",
        a.out.display()
    );
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the compact README tables of the form scan

pub struct SummaryArgs {
    pub scan: PathBuf,
    pub out: PathBuf,
    /// window sets (default `i,open`)
    pub classes: Vec<String>,
}

/// The forms of the compact table 1: his four edges and the six bands between them.
pub(super) const T1: [&str; 14] = [
    ">0.5", ">1", ">1.5", ">2", "<0.5", "<1", "<1.5", "<2", "0.5-1", "0.5-1.5", "0.5-2", "1-1.5",
    "1-2", "1.5-2",
];

/// The scripts' `num`: unknown when the text is no number.
fn numo(s: &str) -> f64 {
    num(s).unwrap_or(f64::NAN)
}

fn medn(v: impl IntoIterator<Item = f64>) -> f64 {
    let k: Vec<f64> = v.into_iter().filter(|x| !x.is_nan()).collect();
    median(&k)
}

/// The sorted item at `min(len - 1, int(q * len))` (Python's `pct`); unknown when empty.
pub fn pick_q(v: &[f64], q: f64) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    let i = usize_from_f64(q * cnt(s.len())).min(s.len().saturating_sub(1));
    s.get(i).copied().unwrap_or(f64::NAN)
}

pub fn cmd_summary(a: &SummaryArgs) -> Result<()> {
    std::fs::create_dir_all(&a.out)?;
    let classes: Vec<String> = if a.classes.is_empty() {
        vec!["i".to_string(), "open".to_string()]
    } else {
        a.classes.clone()
    };
    for cls in &classes {
        let det = Tsv::read(&a.scan.join(format!("forms-detail-{cls}.tsv")))?;
        let fm = Tsv::read(&a.scan.join(format!("forms-{cls}.tsv")))?;
        let nl = Tsv::read(&a.scan.join(format!("null-{cls}.tsv")))?;
        let (dc, df, dm) = (det.col("centre")?, det.col("form")?, det.col("month")?);
        let dk: Vec<usize> = [
            "kept_n",
            "thrown_n",
            "kept_net",
            "thrown_net",
            "kept_wr",
            "thrown_wr",
            "dd_whole",
            "dd_kept",
            "S_per30d",
        ]
        .iter()
        .map(|c| det.col(c))
        .collect::<Result<_>>()?;
        let col = |i: usize| dk.get(i).copied().unwrap_or(0);
        let (fc, ff, fz, fb, fa, fl, fl2) = (
            fm.col("centre")?,
            fm.col("form")?,
            fm.col("z_med")?,
            fm.col("beat_z_of")?,
            fm.col("a")?,
            fm.col("label_loss")?,
            fm.col("label_dd")?,
        );
        let (nc, nz_, nzp_) = (nl.col("centre")?, nl.col("null_z")?, nl.col("null_zp")?);
        let mut md: Vec<String> = Vec::new();
        let centres: BTreeSet<&str> = det.rows.iter().map(|r| fld(r, dc)).collect();
        for c in centres {
            md.push(format!("\n#### centre {c}, window set {cls}\n"));
            md.push("| form | positions kept / thrown (Oct . Nov . Dec) | net $ kept / thrown | win rate % kept / thrown | month drawdown $ whole / kept | S % of D0 per 30 d |".to_string());
            md.push("|---|---|---|---|---|---|".to_string());
            let mut rows: HashMap<(&str, &str), Vec<&Vec<String>>> = HashMap::new();
            for r in det.rows.iter().filter(|r| fld(r, dc) == c) {
                rows.entry((fld(r, df), fld(r, dm))).or_default().push(r);
            }
            let sel = |form: &str, m: &str| -> Vec<&Vec<String>> {
                rows.get(&(form, m)).cloned().unwrap_or_default()
            };
            let g = |rs: &[&Vec<String>], k: usize| medn(rs.iter().map(|r| numo(fld(r, col(k)))));
            for form in T1 {
                let mut cols: [Vec<String>; 5] = Default::default();
                for m in MONTHS {
                    let s = sel(form, m);
                    let two =
                        |a: usize, b: usize| format!("{} / {}", fo(g(&s, a), 0), fo(g(&s, b), 0));
                    for (slot, text) in cols.iter_mut().zip([
                        two(0, 1),
                        two(2, 3),
                        two(4, 5),
                        two(6, 7),
                        fo(g(&s, 8) / D0 * 100.0, 2),
                    ]) {
                        slot.push(text);
                    }
                }
                md.push(format!(
                    "| {form} | {} |",
                    cols.iter()
                        .map(|c| c.join(" . "))
                        .collect::<Vec<_>>()
                        .join(" | ")
                ));
            }
            let allf: BTreeSet<&str> = det
                .rows
                .iter()
                .filter(|r| fld(r, dc) == c)
                .map(|r| fld(r, df))
                .collect();
            let mut dist = [0usize; 4];
            for form in allf.iter().copied() {
                let k = MONTHS
                    .iter()
                    .filter(|&&m| g(&sel(form, m), 8) > 0.0)
                    .count();
                if let Some(d) = dist.get_mut(k) {
                    *d += 1;
                }
            }
            let fr: Vec<&Vec<String>> = fm.rows.iter().filter(|r| fld(r, fc) == c).collect();
            let mut top = fr.clone();
            top.sort_by(|x, y| {
                (-numo(fld(x, fz)))
                    .partial_cmp(&(-numo(fld(y, fz))))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            top.truncate(5);
            let nz: Vec<f64> = nl
                .rows
                .iter()
                .filter(|r| fld(r, nc) == c)
                .map(|r| numo(fld(r, nz_)) / D0 * 100.0)
                .collect();
            let nzp: Vec<f64> = nl
                .rows
                .iter()
                .filter(|r| fld(r, nc) == c)
                .map(|r| numo(fld(r, nzp_)))
                .collect();
            if nz.is_empty() {
                bail!("{cls} centre {c}: no re-deal null rows");
            }
            let mx = nz.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let best = top
                .iter()
                .map(|r| {
                    format!(
                        "{} {} (re-deals beaten {} of {})",
                        fld(r, ff),
                        fo(numo(fld(r, fz)) / D0 * 100.0, 2),
                        fld(r, fb),
                        nz.len()
                    )
                })
                .collect::<Vec<_>>()
                .join("; ");
            md.push(format!(
                "\nForms with S > 0 (median phase) in 0 / 1 / 2 / 3 of the 3 months: {} / {} / {} / {} of {}. Forms with Z > 0 in all 4 phases: {}. Best by median-phase Z (% of D0 per 30 d): {best}. Re-deal null of Z (largest over the 44 forms, % of D0 per 30 d): median {}, 95th percentile {}, maximum {}; null of Z' (net / drawdown difference): median {}, 95th {}.",
                dist.first().copied().unwrap_or(0),
                dist.get(1).copied().unwrap_or(0),
                dist.get(2).copied().unwrap_or(0),
                dist.get(3).copied().unwrap_or(0),
                allf.len(),
                fr.iter().filter(|r| fld(r, fa) == "true").count(),
                fo(median(&nz), 2),
                fo(pick_q(&nz, 0.95), 2),
                fo(mx, 2),
                fo(median(&nzp), 2),
                fo(pick_q(&nzp, 0.95), 2),
            ));
            let mut labs: Vec<((&str, &str), usize)> = Vec::new();
            for r in &fr {
                let key = (fld(r, fl), fld(r, fl2));
                match labs.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, n)) => *n += 1,
                    None => labs.push((key, 1)),
                }
            }
            md.push(format!(
                "Label words (loss / drawdown): {}.",
                labs.iter()
                    .map(|((x, y), n)| format!("{x} / {y}: {n}"))
                    .collect::<Vec<_>>()
                    .join("; ")
            ));
        }
        write_file(
            &a.out.join(format!("summary-{cls}.md")),
            &format!("### Window set {cls}\n{}\n", md.join("\n")),
        )?;
        println!("summary for {cls}");
    }
    Ok(())
}
