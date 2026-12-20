//! TK-1125 retune reducer, part 4 (SPEC § 4.4 item 4, § 5, § 6): `alpha-wick retune-report` — reads the driver's book and writes the report.
//!
//! Owner: «МЕСЯЦ а не рандомный набор дат или не 30 ДНЕЙ» · «блять статистику мне нужно развернутую» · «обязательно прогоняй не по одному гиперпараметру а по много сразу тоже».
//! One pass over the book for every cell (`retunebook::scan_stats`: sums per cell × phase × calendar-month block), the selection of § 6 on those sums (`retunesel`), the sensitivity of S to every axis
//! (`retunesens`), then ONE filtered second pass that reads the day rows of the finalists only (the controls, the carried centres, the picked seeds, the top cells) for the calendar-month tables of § 5.
//! The tables are the `calmonth` rows (`calmonth::render`) composed from the day rows, on the fixed D0, with the § 5 columns that `calmonth` has no field for beside them.
//! A label is never a closure (В-282): the first line states the best cell, the same-base control beside it, the trial count and that it is a direction.

use super::calmonth::{calendar_spans, pct_per30, render, Row, Span};
use super::retunebook::{
    compose_blocks, parse_date, perehai_carried, read_meta, scan_blocks, scan_stats, BlockRow, Ctx,
    Extra, Scan, DROP_COLS,
};
use super::retunesel::{
    control_guards, lomo, median, merge_cells, pipeline, profiles, read_cells, read_coin3,
    score_all, Cells, Cfg, Coin3, Pipeline, Ring, Scored, GUARD_SHARE,
};
use super::retunesens::Sens;
use anyhow::{anyhow, bail, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

pub struct Args {
    /// `cells.tsv` of each stage (several: ids are put under `<stage>:`, the stage name = the book's `stage=`)
    pub cells: Vec<PathBuf>,
    /// `book.tsv` of each stage, the same order as `cells`
    pub book: Vec<PathBuf>,
    /// cell ids (as in `cells.tsv`, `<stage>:<id>` with several stages) to read as the live control of their base kind
    pub live: Vec<String>,
    pub coin3: Option<PathBuf>,
    /// `YYYY-MM-DD..YYYY-MM-DD`, both ends inclusive
    pub tune: String,
    pub check: Option<String>,
    pub d0: f64,
    /// the guard (h) of the base kind given by hand; `None` = 0.9 × the median over the parts of the book's live control
    pub guard_r2: Option<f64>,
    pub guard_r3: Option<f64>,
    pub trials: usize,
    pub top: usize,
    pub lot_usd: f64,
    pub unknown_passes: bool,
    pub seed_min_admitted: usize,
    pub cand_min_l1: i32,
    pub filter_axes: Vec<String>,
    pub r3_inert: Vec<String>,
    /// bar (b): positions per 30 days in every tune block of every phase (registered 100; 0 = (b) never rejects, the number stays a column)
    pub min_pos_per30: f64,
    /// the first N stage-2 candidates in plateau order (those that qualify first) get a calendar-month table
    pub top_plateau: usize,
    /// every cell of these stages also gets a calendar-month table (run F: the `edge` cells); a stage that selects nothing here (the selection reads s1 / s2 / ring only)
    pub finalist_stages: Vec<String>,
    pub out: PathBuf,
}

fn range_of(s: &str) -> Result<(i64, i64)> {
    let (a, b) = s
        .split_once("..")
        .ok_or_else(|| anyhow!("range {s:?}: YYYY-MM-DD..YYYY-MM-DD"))?;
    let (lo, hi) = (parse_date(a)?, parse_date(b)? + 1);
    if hi <= lo {
        bail!("range {s:?} is empty");
    }
    Ok((lo, hi))
}

fn f(x: f64, d: usize) -> String {
    if x.is_nan() {
        "none".to_string()
    } else {
        format!("{x:.d$}")
    }
}

fn row_md(c: &[String]) -> String {
    format!("| {} |\n", c.join(" | "))
}

fn head_md(c: &[&str]) -> String {
    format!(
        "| {} |\n|{}|\n",
        c.join(" | "),
        c.iter().map(|_| "---").collect::<Vec<_>>().join("|")
    )
}

struct Finalist {
    cell: usize,
    why: String,
}

/// The sum of the named refusal counters of a (summed) row of `DROP_COLS`.
fn dsum(d: &[f64], names: &[&str]) -> f64 {
    names
        .iter()
        .map(|n| {
            DROP_COLS
                .iter()
                .position(|c| c == n)
                .and_then(|i| d.get(i))
                .copied()
                .unwrap_or(f64::NAN)
        })
        .sum()
}

const D_VISITS: &[&str] = &[
    "d_rs_unit",
    "d_rs_floor",
    "d_rs_depth",
    "d_rs_thru",
    "d_rs_touch",
    "d_rs_far",
    "d_rs_none",
    "d_att",
];

/// A line of the counters table: the label, the counters it sums, and the base of its share (its name, the counters added, the counters subtracted).
type DropLine = (
    &'static str,
    &'static [&'static str],
    Option<(
        &'static str,
        &'static [&'static str],
        &'static [&'static str],
    )>,
);

const DROP_LINES: &[DropLine] = &[
    ("windows run through the cell", &["d_calls"], None),
    (
        "· no armed second: the selector arms none",
        &["d_st5_sel"],
        Some(("calls", &["d_calls"], &[])),
    ),
    (
        "· no armed second: the 1-s range gate leaves none (F3)",
        &["d_st5_rg"],
        Some(("calls", &["d_calls"], &[])),
    ),
    (
        "· no armed second: the R2 share mask leaves none (F4)",
        &["d_st5_sh"],
        Some(("calls", &["d_calls"], &[])),
    ),
    (
        "· arrays disagree (status 6, R4; expected 0)",
        &["d_st6"],
        Some(("calls", &["d_calls"], &[])),
    ),
    (
        "seconds armed by the selector (every second of the grid, a print or not)",
        &["d_sel_s"],
        None,
    ),
    (
        "· refused by the 1-s range gate (F3)",
        &["d_rg_s"],
        Some(("all selector seconds", &["d_sel_s"], &[])),
    ),
    (
        "· refused by the R2 approach-share mask (F4)",
        &["d_sh_s"],
        Some((
            "all selector seconds less the range gate's",
            &["d_sel_s"],
            &["d_rg_s"],
        )),
    ),
    (
        "· left armed",
        &["d_arm_s"],
        Some(("all selector seconds", &["d_sel_s"], &[])),
    ),
    (
        "selector seconds that hold a print (the seconds where an entry could happen)",
        &["d_sel_pr"],
        Some(("all selector seconds", &["d_sel_s"], &[])),
    ),
    (
        "· refused by the 1-s range gate (F3)",
        &["d_rg_pr"],
        Some(("selector seconds that hold a print", &["d_sel_pr"], &[])),
    ),
    (
        "· refused by the R2 approach-share mask (F4)",
        &["d_sh_pr"],
        Some((
            "selector seconds that hold a print, less the range gate's",
            &["d_sel_pr"],
            &["d_rg_pr"],
        )),
    ),
    (
        "· left armed",
        &["d_arm_pr"],
        Some(("selector seconds that hold a print", &["d_sel_pr"], &[])),
    ),
    (
        "rung-seconds with a print (the lines below)",
        D_VISITS,
        None,
    ),
    (
        "· no unit / base / sigma: thin tape (G1)",
        &["d_rs_unit"],
        Some(("rung-seconds", D_VISITS, &[])),
    ),
    (
        "· rung shallower than the coin's floor (G2)",
        &["d_rs_floor"],
        Some(("rung-seconds", D_VISITS, &[])),
    ),
    (
        "· rung beyond the depth gate (G3)",
        &["d_rs_depth"],
        Some(("rung-seconds", D_VISITS, &[])),
    ),
    (
        "· last print already through the level (G4)",
        &["d_rs_thru"],
        Some(("rung-seconds", D_VISITS, &[])),
    ),
    (
        "· touch, no print through the level (G5)",
        &["d_rs_touch"],
        Some(("rung-seconds", D_VISITS, &[])),
    ),
    (
        "· no print reaches the level",
        &["d_rs_far"],
        Some(("rung-seconds", D_VISITS, &[])),
    ),
    (
        "· passed every gate, no print through the level (a restarted rung)",
        &["d_rs_none"],
        Some(("rung-seconds", D_VISITS, &[])),
    ),
    (
        "· an entry print (a fill attempt)",
        &["d_att"],
        Some(("rung-seconds", D_VISITS, &[])),
    ),
    ("fill attempts", &["d_att"], None),
    (
        "· refused: target guard (H1)",
        &["d_rej_target"],
        Some(("attempts", &["d_att"], &[])),
    ),
    (
        "· refused: approach-share gate at the fill, rung dead (H2, R3)",
        &["d_rej_gate"],
        Some(("attempts", &["d_att"], &[])),
    ),
    (
        "· refused: one order per price (H3)",
        &["d_rej_price"],
        Some(("attempts", &["d_att"], &[])),
    ),
    (
        "· refused: same-side cap (H4)",
        &["d_rej_cap"],
        Some(("attempts", &["d_att"], &[])),
    ),
    (
        "· no exit walked, rung closed (H6; expected 0)",
        &["d_noexit"],
        Some(("attempts", &["d_att"], &[])),
    ),
    ("· filled", &["d_acc"], Some(("attempts", &["d_att"], &[]))),
    (
        "rungs dead after a gate refusal (H2)",
        &["d_dead_gate"],
        None,
    ),
    (
        "rungs dead after a cap refusal, cap mode 0 (H4)",
        &["d_dead_cap"],
        None,
    ),
    (
        "grid seconds the dead rungs stay closed",
        &["d_dead_s"],
        None,
    ),
    (
        "filled rungs not re-armed (H5: re-entry off, or the exit not at the centre)",
        &["d_spent"],
        Some(("fills", &["d_acc"], &[])),
    ),
];

/// The refusal counters of one cell-part over the tune blocks (book schema v3, `book-schema.md` « Refusal counters »): the count per block and pooled, with the share of the base named on the line. Descriptive: no bar of § 6
/// reads it. The counters belong to the block whose context ran the windows, the money to the block of the exit. A book without the `d_*` columns says so.
pub fn drops_md(rows: &[BlockRow], tune_keys: &[String], phase: &str) -> String {
    let mine: Vec<&BlockRow> = rows
        .iter()
        .filter(|r| tune_keys.contains(&r.block))
        .collect();
    if mine.is_empty() {
        return String::new();
    }
    if mine.iter().any(|r| r.drops.is_none()) {
        return "Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).\n\n"
            .to_string();
    }
    let per: Vec<Vec<f64>> = mine
        .iter()
        .map(|r| r.drops.clone().unwrap_or_default())
        .collect();
    let mut total = vec![0.0f64; DROP_COLS.len()];
    for v in &per {
        for (t, x) in total.iter_mut().zip(v) {
            *t += x;
        }
    }
    let mut head: Vec<String> = vec!["counter".to_string()];
    head.extend(mine.iter().map(|r| r.block.clone()));
    head.push("tune, pooled".to_string());
    let head_ref: Vec<&str> = head.iter().map(String::as_str).collect();
    let mut t = format!(
        "Refusal counters, phase `{phase}` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):\n\n{}",
        head_md(&head_ref)
    );
    let cell = |d: &[f64], names: &[&str], base: &Option<(&str, &[&str], &[&str])>| -> String {
        let x = dsum(d, names);
        match base {
            Some((_, plus, minus)) => {
                let den = dsum(d, plus) - dsum(d, minus);
                if den > 0.0 {
                    format!("{} ({} %)", f(x, 0), f(100.0 * x / den, 1))
                } else {
                    format!("{} (n/a)", f(x, 0))
                }
            }
            None => f(x, 0),
        }
    };
    for (label, names, base) in DROP_LINES {
        let mut c: Vec<String> = vec![match base {
            Some((b, _, _)) => format!("{label} — of {b}"),
            None => (*label).to_string(),
        }];
        for v in &per {
            c.push(cell(v, names, base));
        }
        c.push(cell(&total, names, base));
        t.push_str(&row_md(&c));
    }
    t.push('\n');
    t
}

fn name_of(cells: &Cells, i: usize) -> String {
    cells.defs.get(i).map(|d| d.id.clone()).unwrap_or_default()
}

fn sc(scored: &[Option<Scored>], i: usize) -> Option<&Scored> {
    scored.get(i).and_then(|x| x.as_ref())
}

fn yn(t: Option<bool>) -> &'static str {
    match t {
        Some(true) => "pass",
        Some(false) => "FAIL",
        None => "n/a",
    }
}

#[derive(Default)]
struct Fun {
    cells: usize,
    with_rows: usize,
    admitted: usize,
    fails: [usize; 7],
    na: usize,
    flagged: usize,
}

fn funnel(cells: &Cells, scored: &[Option<Scored>]) -> String {
    let mut by: BTreeMap<String, Fun> = BTreeMap::new();
    for (i, d) in cells.defs.iter().enumerate() {
        let e = by.entry(d.stage.clone()).or_default();
        e.cells += 1;
        let Some(s) = sc(scored, i) else { continue };
        e.with_rows += 1;
        e.admitted += usize::from(s.adm.ok);
        for (k, t) in [
            s.adm.a, s.adm.b, s.adm.c, s.adm.d, s.adm.e, s.adm.h, s.adm.p,
        ]
        .iter()
        .enumerate()
        {
            if *t == Some(false) {
                if let Some(x) = e.fails.get_mut(k) {
                    *x += 1;
                }
            }
            e.na += usize::from(t.is_none());
        }
        e.flagged += usize::from(s.adm.f_flag == Some(true));
    }
    let mut md = head_md(&[
        "stage",
        "cells",
        "with book rows",
        "admitted",
        "fail (a) month ≥ 0",
        "fail (b) positions",
        "fail (c) no top-3 coins",
        "fail (d) end of tape",
        "fail (e) peak ≤ D0",
        "fail (h) exposure",
        "fail (p) a phase of the header missing",
        "conditions n/a (cell × condition)",
        "marked windows not joined (f)",
    ]);
    for (st, e) in &by {
        let mut row = vec![
            st.clone(),
            e.cells.to_string(),
            e.with_rows.to_string(),
            e.admitted.to_string(),
        ];
        row.extend(e.fails.iter().map(ToString::to_string));
        row.push(e.na.to_string());
        row.push(e.flagged.to_string());
        md.push_str(&row_md(&row));
    }
    md
}

fn sens_section(cells: &Cells, pl: &Pipeline, tune_name: &[String]) -> String {
    let ax = |i: usize| cells.axes.get(i).cloned().unwrap_or_default();
    let mut md = String::new();
    let sens_line = |n: &str, s: &Sens| {
        format!(
            "- {n}: rows {} (all analysed axes active); linear R² singles {} / with the 190 products {}; tree R² {} (depth 4, leaf ≥ 30).\n",
            s.n_joint,
            f(s.lin_r2_main, 3),
            f(s.lin_r2, 3),
            f(s.tree_r2, 3)
        )
    };
    md.push_str(&sens_line("all stage-1 points", &pl.sens_all));
    md.push_str(&sens_line("R2 points only", &pl.sens_r2));
    md.push_str(&sens_line("R3 points only", &pl.sens_r3));
    md.push_str("\nS is the score of § 6.2 (worst tune block, per 30 days of D0, ½ phase range). `eta2` = the share of the variance of S that the LEVELS of ONE axis explain (one-hot first-order effect, the primary view); `tree` = regression-tree importance; `beta` = standardised coefficient of the level index with ALL axes in the linear model at once; E1 / E2 / E4 are read on the R2 points only (inert on R3).\n\n");
    md.push_str(&head_md(&[
        "axis",
        "levels",
        "eta2 all",
        "eta2 R2",
        "eta2 R3",
        "tree (all)",
        "beta (all)",
        "level means of S (all points; R2 for inert axes)",
        "best level → worst level",
    ]));
    let find = |s: &Sens, a: usize| s.axes.iter().find(|x| x.axis == a).cloned();
    let mut order: Vec<usize> = (0..cells.axes.len()).collect();
    let e_of = |a: usize| {
        find(&pl.sens_all, a)
            .or_else(|| find(&pl.sens_r2, a))
            .map_or(f64::NEG_INFINITY, |x| x.eta2)
    };
    order.sort_by(|&a, &b| e_of(b).total_cmp(&e_of(a)));
    for a in order {
        let (sa, s2, s3) = (
            find(&pl.sens_all, a),
            find(&pl.sens_r2, a),
            find(&pl.sens_r3, a),
        );
        let src = sa.clone().or_else(|| s2.clone());
        let means = src
            .as_ref()
            .map(|x| {
                x.level_mean
                    .iter()
                    .enumerate()
                    .map(|(l, m)| format!("{l}:{}", f(*m, 2)))
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default();
        let bw = src.as_ref().and_then(|x| {
            let it = x.level_mean.iter().enumerate().filter(|(_, m)| !m.is_nan());
            let best = it.clone().max_by(|p, q| p.1.total_cmp(q.1))?;
            let worst = it.min_by(|p, q| p.1.total_cmp(q.1))?;
            Some(format!(
                "{} ({}) → {} ({})",
                best.0,
                f(*best.1, 2),
                worst.0,
                f(*worst.1, 2)
            ))
        });
        md.push_str(&row_md(&[
            ax(a),
            src.as_ref().map_or("—".into(), |x| x.n_levels.to_string()),
            sa.as_ref().map_or("R2 only".into(), |x| f(x.eta2, 4)),
            s2.as_ref().map_or("—".into(), |x| f(x.eta2, 4)),
            s3.as_ref().map_or("inert".into(), |x| f(x.eta2, 4)),
            sa.as_ref().map_or("—".into(), |x| f(x.tree, 4)),
            sa.as_ref().map_or("—".into(), |x| f(x.beta, 3)),
            means,
            bw.unwrap_or_default(),
        ]));
    }
    md.push_str(&format!(
        "\nThe six axes of stage 2 (eta2 order, at most {} filter axes — F5b): **{}**; skipped filter axes: {}. R3 region (from the R3 points): {}. Tune blocks: {}.\n",
        2,
        pl.six_all.iter().map(|&a| ax(a)).collect::<Vec<_>>().join(", "),
        if pl.skipped_filter.is_empty() { "none".to_string() } else { pl.skipped_filter.iter().map(|&a| ax(a)).collect::<Vec<_>>().join(", ") },
        pl.six_r3.iter().map(|&a| ax(a)).collect::<Vec<_>>().join(", "),
        tune_name.join(", ")
    ));
    md.push_str("\nThe 20 largest two-way products of the joint linear model (standardised; the products are read beside, not instead of, the single axes):\n\n");
    md.push_str(&head_md(&["axis A", "axis B", "beta of A × B"]));
    for p in &pl.sens_all.pairs {
        md.push_str(&row_md(&[ax(p.a), ax(p.b), f(p.beta, 4)]));
    }
    md
}

fn seeds_section(cells: &Cells, pl: &Pipeline, cfg: &Cfg) -> (String, String) {
    let ax = |i: usize| cells.axes.get(i).cloned().unwrap_or_default();
    let mut md = String::new();
    md.push_str(&format!(
        "Seed score = the median S over the filter points of ONE entry point (H2: a robustness-over-filters screen, NOT an entry-neighbourhood plateau); a seed is a candidate only if ≥ {} of its filter points are admitted; stage-2 centres = the top ≤ {} candidates ≥ 3 half-steps (L1) apart on the six axes; the centre is the entry point at its lower-median filter point.\n\n",
        cfg.seed_min_admitted, cfg.seed_max
    ));
    md.push_str(&head_md(&[
        "rank",
        "entry",
        "base",
        "filter points",
        "admitted",
        "seed score S (median)",
        "candidate",
        "stage-2 centre",
        "centre cell",
        "centre S",
    ]));
    for (k, s) in pl.seeds.iter().take(25).enumerate() {
        md.push_str(&row_md(&[
            (k + 1).to_string(),
            s.entry.clone(),
            s.base.clone(),
            s.n.to_string(),
            s.admitted.to_string(),
            f(s.score, 2),
            yn(Some(s.qualifies))
                .replace("pass", "yes")
                .replace("FAIL", "no"),
            if s.picked {
                "**picked**".into()
            } else {
                String::new()
            },
            name_of(cells, s.centre),
            f(s.centre_s, 2),
        ]));
    }
    let mut tsv =
        String::from("region\tentry\tbase\tcentre_cell\tseed_score\tsix_axes\tcentre_levels\n");
    for s in pl.seeds.iter().filter(|s| s.picked) {
        let six = if s.base == "R3" {
            &pl.six_r3
        } else {
            &pl.six_all
        };
        let lv = cells.defs.get(s.centre).map(|d| {
            six.iter()
                .map(|&a| format!("{}={}", ax(a), d.ax.get(a).copied().unwrap_or(-1)))
                .collect::<Vec<_>>()
                .join(",")
        });
        tsv.push_str(&format!(
            "R{}\t{}\t{}\t{}\t{:.4}\t{}\t{}\n",
            tsv.lines().count(),
            s.entry,
            s.base,
            name_of(cells, s.centre),
            s.score,
            six.iter().map(|&a| ax(a)).collect::<Vec<_>>().join(","),
            lv.unwrap_or_default()
        ));
    }
    (md, tsv)
}

fn profile_section(cells: &Cells, scored: &[Option<Scored>]) -> String {
    let ps = profiles(cells, scored);
    if ps.is_empty() {
        return "No stage-1b cells in the book yet (`stage` = `s1b`, `parent`, `paxis`).\n"
            .to_string();
    }
    let mut md = String::from("One axis at a time, the other axes fixed at the centre (the owner's «тоже», beside the joint sample): S per level, ✓ = admitted.\n\n");
    md.push_str(&head_md(&["centre", "centre S", "axis", "S by level"]));
    for p in &ps {
        let ci = cells.defs.iter().position(|d| d.id == p.centre);
        let cs = ci.and_then(|i| sc(scored, i)).map_or(f64::NAN, |s| s.s);
        md.push_str(&row_md(&[
            p.centre.clone(),
            f(cs, 2),
            p.axis.clone(),
            p.points
                .iter()
                .map(|(l, s, ok)| format!("{l}: {}{}", f(*s, 2), if *ok { "✓" } else { "" }))
                .collect::<Vec<_>>()
                .join(" · "),
        ]));
    }
    md
}

fn ring_text(r: &Ring) -> String {
    match r {
        Ring::NotRun => "not run".into(),
        Ring::Positive(p, n) => format!("positive (p25 {} of {n})", f(*p, 2)),
        Ring::NotPositive(p, n) => format!("NOT positive (p25 {} of {n})", f(*p, 2)),
    }
}

fn plateau_section(cells: &Cells, pl: &Pipeline, cfg: &Cfg) -> (String, String) {
    if pl.cands.is_empty() {
        return (
            format!("No stage-2 candidate with a full block ({} cells with an incomplete block; `stage` = `s2`, `region`).\n", pl.incomplete_blocks),
            String::new(),
        );
    }
    let mut md = format!(
        "Plateau score = p25 of S over the cell's 3^k block (k = the axes that vary in its region); a candidate qualifies when ≥ {:.0} % of the block is admitted, the plateau score > 0, its own S ≤ {} × the block's median S and the ring is positive (p25 of S over the ring cells > 0). Cells with an incomplete block: {}.\n\n",
        100.0 * cfg.block_full,
        cfg.spike,
        pl.incomplete_blocks
    );
    md.push_str(&head_md(&[
        "#",
        "cell",
        "region",
        "own S",
        "plateau (p25)",
        "block",
        "admitted %",
        "block median S",
        "spike test",
        "qualifies before the ring",
        "ring",
        "carried",
    ]));
    let mut next = String::from("cell\tplateau\n");
    let mut to_run = 0usize;
    for (k, c) in pl.cands.iter().take(40).enumerate() {
        md.push_str(&row_md(&[
            (k + 1).to_string(),
            name_of(cells, c.cell),
            c.region.clone(),
            f(c.s, 2),
            f(c.plateau, 2),
            c.block_n.to_string(),
            f(c.block_adm_pct, 1),
            f(c.block_med, 2),
            yn(Some(c.spike_ok)).into(),
            yn(Some(c.qualifies)).into(),
            ring_text(&c.ring),
            if c.carried {
                "**carried**".into()
            } else {
                String::new()
            },
        ]));
    }
    for c in pl
        .cands
        .iter()
        .filter(|c| c.qualifies && c.ring == Ring::NotRun)
    {
        if to_run >= 10 {
            break;
        }
        next.push_str(&format!("{}\t{:.4}\n", name_of(cells, c.cell), c.plateau));
        to_run += 1;
    }
    md.push_str(&format!("\nRings still to run (qualifying candidates in plateau order, cap 10): {to_run}; list in `rings-to-run.tsv`.\n"));
    (md, next)
}

fn lomo_section(
    cells: &Cells,
    stats_lomo: &[super::retunesel::Lomo],
    tune_name: &[String],
) -> String {
    let mut md = String::from("The whole selection (S, admission, seeds, plateau) is redone on the other two blocks; the left-out block is then read for the picks and for the controls (median over phases, % of D0 per 30 days). `drop` = the picks' S on the remaining blocks minus their left-out value.\n\n");
    md.push_str(&head_md(&[
        "left out",
        "what",
        "cell",
        "base",
        "S on the other blocks",
        "left-out m %/30 d",
        "drop",
    ]));
    for l in stats_lomo {
        md.push_str(&row_md(&[
            tune_name.get(l.left_out).cloned().unwrap_or_default(),
            l.what.clone(),
            name_of(cells, l.cell),
            cells
                .defs
                .get(l.cell)
                .map(|d| d.base.clone())
                .unwrap_or_default(),
            f(l.s_in, 2),
            f(l.out_pct, 2),
            f(l.s_in - l.out_pct, 2),
        ]));
    }
    // the bar before the check (G5 b): the first pick of each left-out pipeline against the same-base control on the same block
    let mut worse = 0usize;
    let mut judged = 0usize;
    for k in 0..tune_name.len() {
        let pick = stats_lomo
            .iter()
            .find(|l| l.left_out == k && l.what == "stage-2 candidate")
            .or_else(|| {
                stats_lomo
                    .iter()
                    .find(|l| l.left_out == k && l.what == "seed centre")
            });
        let Some(p) = pick else { continue };
        let base = cells
            .defs
            .get(p.cell)
            .map(|d| d.base.clone())
            .unwrap_or_default();
        let ctl = stats_lomo.iter().find(|l| {
            l.left_out == k
                && l.what.starts_with("control")
                && cells
                    .defs
                    .get(l.cell)
                    .is_some_and(|d| d.base == base && d.ctrl.to_lowercase().contains("live"))
        });
        if let Some(c) = ctl {
            judged += 1;
            worse += usize::from(p.out_pct <= c.out_pct);
        }
    }
    md.push_str(&format!(
        "\nBar before the check (G5 b, ours; the pipeline's first pick against the same-base live control, same block): the pick is ≤ the control on the left-out block in **{worse} of {judged}** blocks; label «no gain out of month» when ≥ 2 of 3.\n"
    ));
    md
}

/// The calendar-month tables of one (cell, phase) over `spans` (tune spans first), composed from its block rows; the `all` span is the tune blocks together.
struct Tables {
    rows: Vec<(Row, Extra)>,
}

fn compose_all(
    spans: &[Span],
    tune_keys: &[String],
    blocks: &[BlockRow],
    ctx: Ctx,
    coin3: &Coin3,
    cell: &str,
    phase: &str,
) -> Tables {
    let rows = spans
        .iter()
        .map(|sp| {
            let keys: Vec<String> = if sp.key == "all" {
                tune_keys.to_vec()
            } else {
                vec![sp.key.clone()]
            };
            // a block the book has no row for is a zero block (counted in the header of the report)
            let zeros: Vec<BlockRow> = keys
                .iter()
                .filter(|k| !blocks.iter().any(|b| b.block == **k))
                .map(|k| {
                    let days = spans
                        .iter()
                        .find(|s| s.key == *k)
                        .map_or(0, |s| s.hi - s.lo);
                    BlockRow::zero(cell, phase, k, days)
                })
                .collect();
            let members: Vec<&BlockRow> = keys
                .iter()
                .filter_map(|k| {
                    blocks
                        .iter()
                        .find(|b| b.block == *k)
                        .or_else(|| zeros.iter().find(|z| z.block == *k))
                })
                .collect();
            let (mut r, e) = compose_blocks(sp, &members, ctx);
            let c3 = coin3
                .get(&(cell.to_string(), phase.to_string(), sp.key.clone()))
                .or_else(|| {
                    if sp.key == "all" {
                        coin3.get(&(cell.to_string(), phase.to_string(), "tune".to_string()))
                    } else {
                        None
                    }
                });
            if let Some(c) = c3 {
                r.coins = usize::try_from(i64_from(c.coins)).unwrap_or(0);
                r.best_coin = c.top1_sym.clone();
                r.no_best = r.usd - c.top1;
                r.no_top3 = r.usd - c.top3;
                if ctx.deposit > 0.0 {
                    r.no_best_pct = 100.0 * r.no_best / ctx.deposit;
                    r.no_top3_pct = 100.0 * r.no_top3 / ctx.deposit;
                }
            }
            (r, e)
        })
        .collect();
    Tables { rows }
}

/// The daily net $ of consecutive tune spans, one value per day (a block the book has no row for is zeros).
fn tune_daily(spans: &[Span], blocks: &[BlockRow]) -> Vec<f64> {
    let mut out: Vec<f64> = Vec::new();
    for sp in spans {
        match blocks.iter().find(|b| b.block == sp.key) {
            Some(b) => out.extend(b.daily.iter().copied()),
            None => out.extend(vec![0.0; usize::try_from(sp.hi - sp.lo).unwrap_or(0)]),
        }
    }
    out
}

fn i64_from(x: f64) -> i64 {
    super::num::i64_from_f64(x)
}

fn extra_md(rows: &[(Row, Extra)]) -> String {
    let mut md = head_md(&[
        "month",
        "fills",
        "end-of-tape % of fills",
        "end-of-tape net % of |net|",
        "netted % of fills (`how` 21)",
        "netted net % of |net|",
        "ties",
        "windows not joined %",
        "peak open ÷ D0",
        "p99 open ÷ D0",
        "pyramid depth % of D",
        "net $ per 1 000 $ mean open",
        "mean open $",
        "net bps per fill",
        "recovery days (daily close)",
    ]);
    for (r, e) in rows {
        let rec = if e.recovery_known {
            format!(
                "{}{}",
                e.recovery_days,
                if e.recovery_open { " (open)" } else { "" }
            )
        } else {
            "none".to_string()
        };
        md.push_str(&row_md(&[
            r.name.clone(),
            f(e.fills, 0),
            f(e.how3_share_pct, 2),
            f(e.how3_net_share_pct, 2),
            f(e.how21_share_pct, 2),
            f(e.how21_net_share_pct, 2),
            f(e.ties, 0),
            f(e.ovl_share_pct, 2),
            f(e.lev_peak, 2),
            f(e.lev_p99, 2),
            f(e.depth_pct_d, 1),
            f(e.net_per_k_open, 0),
            f(e.mean_open, 1),
            f(e.bps_per_fill, 2),
            rec,
        ]));
    }
    md
}

/// The robustness block of § 5 for the rows of one group of consecutive months (the calendar rows only, not the `all` row).
fn robust_md(
    label: &str,
    rows: &[(Row, Extra)],
    spans: &[Span],
    daily: &[f64],
    has_daily: bool,
) -> String {
    let cal: Vec<&Row> = rows
        .iter()
        .map(|r| &r.0)
        .filter(|r| r.key != "all")
        .collect();
    if cal.is_empty() {
        return String::new();
    }
    let n = cal.len();
    let ge0 = cal.iter().filter(|r| r.usd >= 0.0).count();
    let ge3 = cal.iter().filter(|r| r.pct >= 3.0).count();
    let worst = cal.iter().min_by(|a, b| a.pct.total_cmp(&b.pct));
    let best = cal.iter().max_by(|a, b| a.usd.total_cmp(&b.usd));
    let total: f64 = cal.iter().map(|r| r.usd).sum();
    let worst3 = if n >= 3 {
        cal.windows(3)
            .map(|w| w.iter().map(|r| r.pct).sum::<f64>())
            .fold(f64::INFINITY, f64::min)
    } else {
        f64::NAN
    };
    let lo = spans.iter().map(|s| s.lo).min().unwrap_or(0);
    let best_day = if has_daily {
        daily.iter().copied().fold(f64::NEG_INFINITY, f64::max)
    } else {
        f64::NEG_INFINITY
    };
    let cuts: Vec<(usize, usize)> = spans
        .iter()
        .map(|s| {
            (
                usize::try_from(s.lo - lo).unwrap_or(0),
                usize::try_from(s.hi - lo).unwrap_or(0),
            )
        })
        .collect();
    let carried = if has_daily {
        perehai_carried(daily, &cuts)
    } else {
        Vec::new()
    };
    format!(
        "- {label}: months ≥ 0: {ge0} of {n}; months ≥ 3 %: {ge3} of {n}; worst month {} ({} %); worst 3-month stretch {} % of D0; best month {} ({} $) and the sum without it {} $ (total {} $); net without the best day {} $; перехай carried across the months: {}.\n",
        worst.map_or("none".into(), |r| r.name.clone()),
        f(worst.map_or(f64::NAN, |r| r.pct), 2),
        f(worst3, 2),
        best.map_or("none".into(), |r| r.name.clone()),
        f(best.map_or(f64::NAN, |r| r.usd), 2),
        f(total - best.map_or(0.0, |r| r.usd), 2),
        f(total, 2),
        f(if best_day.is_finite() { total - best_day } else { f64::NAN }, 2),
        carried
            .iter()
            .zip(spans.iter())
            .map(|((d, open), s)| format!("{} {d}{}", s.key, if *open { " (open)" } else { "" }))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

fn tsv_rows(cell: &str, phase: &str, rows: &[(Row, Extra)]) -> String {
    let mut out = String::new();
    for (r, e) in rows {
        out.push_str(&format!(
            "{cell}\t{phase}\t{}\t{}\t{}\t{:.0}\t{:.4}\t{}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            r.key, r.days, r.positions, r.deposit, r.pct, f(pct_per30(r), 4), r.usd, r.dd_usd, r.dd_pct, r.wr, f(r.sharpe, 4), r.loss_run, r.perehai, f(r.best, 4), f(r.worst, 4), r.n_win, r.n_loss, f(r.avg_win, 4), f(r.avg_loss, 4), f(r.rr, 4),
            f(r.no_best, 4), f(r.no_top3, 4), f(e.net_per_k_open, 2), f(e.how3_share_pct, 3), f(e.lev_peak, 4), f(e.how21_share_pct, 3), f(e.ovl_share_pct, 3)
        ));
    }
    out
}

const TSV_HEAD: &str = "cell\tphase\tkey\tdays\tpositions\tdeposit_usd\tpct\tpct30\tusd\tdd_usd\tdd_pct\twr\tsharpe\tloss_run\tperehai\tbest\tworst\tn_win\tn_loss\tavg_win\tavg_loss\trr\tno_best\tno_top3\tnet_per_k_open\thow3_share_pct\tlev_peak\thow21_share_pct\tovl_share_pct\n";

fn cells_tsv(cells: &Cells, scored: &[Option<Scored>], tune_name: &[String]) -> String {
    let mut o = format!("cell\tstage\tbase\tentry\tregion\tctrl\tS\tS_mean\t{}\tmin_block\tband_lo\tband_hi\tphases\tratio_per_k_open\tnetted_pct\tcoins\tnet_usd\tadmitted\ta\tb\tc\td\te\th\tp\tf_flag\tpos30_min\tpos30_med\n", tune_name.iter().map(|n| format!("m_{n}")).collect::<Vec<_>>().join("\t"));
    for (i, d) in cells.defs.iter().enumerate() {
        let Some(s) = sc(scored, i) else { continue };
        let t = |x: Option<bool>| match x {
            Some(true) => "1",
            Some(false) => "0",
            None => "",
        };
        o.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{:.4}\t{:.4}\t{}\t{}\t{:.4}\t{:.4}\t{}\t{}\t{}\t{}\t{:.2}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            d.id, d.stage, d.base, d.entry, d.region, d.ctrl, s.s, s.s_mean,
            s.m_med.iter().map(|m| format!("{m:.4}")).collect::<Vec<_>>().join("\t"),
            tune_name.get(s.min_block).cloned().unwrap_or_default(), s.band.0, s.band.1, s.n_phases, f(s.ratio, 0), f(s.netted_pct, 2), f(s.coins, 0), s.net,
            u8::from(s.adm.ok), t(s.adm.a), t(s.adm.b), t(s.adm.c), t(s.adm.d), t(s.adm.e), t(s.adm.h), t(s.adm.p), t(s.adm.f_flag),
            f(s.pos30_min, 2), f(s.pos30_med, 2)
        ));
    }
    o
}

fn sens_tsv(cells: &Cells, pl: &Pipeline) -> String {
    let mut o = String::from("axis\tset\tn\tlevels\teta2\ttree\tbeta\tlevel_means\n");
    for (name, s) in [
        ("all", &pl.sens_all),
        ("R2", &pl.sens_r2),
        ("R3", &pl.sens_r3),
    ] {
        for a in &s.axes {
            o.push_str(&format!(
                "{}\t{name}\t{}\t{}\t{:.6}\t{:.6}\t{:.6}\t{}\n",
                cells.axes.get(a.axis).cloned().unwrap_or_default(),
                a.n,
                a.n_levels,
                a.eta2,
                a.tree,
                a.beta,
                a.level_mean
                    .iter()
                    .map(|m| format!("{m:.4}"))
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        }
    }
    o
}

fn same_base_control(cells: &Cells, base: &str) -> Option<usize> {
    cells.defs.iter().position(|d| {
        !d.ctrl.is_empty() && d.base == base && d.ctrl.to_lowercase().contains("live")
    })
}

/// `alpha-wick retune-report`.
pub fn run(a: &Args) -> Result<()> {
    let (t_lo, t_hi) = range_of(&a.tune)?;
    let tune_spans = calendar_spans(t_lo, t_hi);
    let mut spans = tune_spans.clone();
    if let Some(c) = &a.check {
        let (c_lo, c_hi) = range_of(c)?;
        if c_lo < t_hi && c_hi > t_lo {
            bail!("the check range overlaps the tune range");
        }
        spans.extend(calendar_spans(c_lo, c_hi));
    }
    let tune_idx: Vec<usize> = (0..tune_spans.len()).collect();
    let tune_name: Vec<String> = tune_spans.iter().map(|s| s.name.clone()).collect();
    if a.cells.is_empty() || a.cells.len() != a.book.len() {
        bail!("--cells and --book: the same number of files, at least one (one pair per stage)");
    }
    // several stages: a cell id is `<stage>:<id>` (the ids of the driver are unique inside one stage only); the stage name is the book's `stage=`
    let prefixes: Vec<String> = if a.book.len() == 1 {
        vec![String::new()]
    } else {
        let mut v: Vec<String> = Vec::new();
        for (i, b) in a.book.iter().enumerate() {
            let m = read_meta(b)?;
            let st = if m.stage.is_empty() {
                format!("k{i}")
            } else {
                m.stage
            };
            let pre = format!("{st}:");
            if v.contains(&pre) {
                bail!("two books carry the stage name {st:?}: give each its own `stage=` in the header");
            }
            v.push(pre);
        }
        v
    };
    let mut cells = merge_cells(
        a.cells
            .iter()
            .zip(prefixes.iter())
            .map(|(p, pre)| read_cells(p, &a.r3_inert, pre))
            .collect::<Result<Vec<_>>>()?,
    );
    for id in &a.live {
        let Some(d) = cells.defs.iter_mut().find(|d| d.id == *id) else {
            bail!("--live {id}: no such cell in the cells files");
        };
        d.ctrl = format!("live-{}", d.base.to_lowercase());
    }
    // no live control of a base kind that has controls: the first control of the kind, said loudly (the driver's cells.tsv has no control name)
    for kind in ["R3", "R2"] {
        let mut firsts = cells
            .defs
            .iter()
            .enumerate()
            .filter(|(_, d)| d.stage == "ctrl" && d.base == kind);
        let first = firsts.next().map(|x| x.0);
        let has_live = cells
            .defs
            .iter()
            .any(|d| d.stage == "ctrl" && d.base == kind && d.ctrl.to_lowercase().contains("live"));
        if let (Some(i), false) = (first, has_live) {
            if let Some(d) = cells.defs.get_mut(i) {
                d.ctrl = format!("live-{} (assumed)", kind.to_lowercase());
                cells.notes.push(format!(
                    "control naming: no `name` column and no `--live`: the first `ctrl` cell of base {kind} (`{}`) is read as the live {kind} control",
                    d.id
                ));
            }
        }
    }
    let coin3 = match &a.coin3 {
        Some(p) => read_coin3(p)?,
        None => Coin3::new(),
    };
    // the guards (h) need the book (the live controls' rows): they are set after the scan
    let mut cfg = Cfg::spec(a.d0, f64::NAN, f64::NAN);
    cfg.unknown_passes = a.unknown_passes;
    cfg.seed_min_admitted = a.seed_min_admitted;
    cfg.cand_min_l1 = a.cand_min_l1;
    cfg.min_pos_per30 = a.min_pos_per30;
    if (a.min_pos_per30 - 100.0).abs() > 1e-9 {
        cells.notes.push(format!(
            "READING NOT REGISTERED: bar (b) is {} positions per 30 days (registered 100; 0 = never rejects); label only, `pos30_min` / `pos30_med` of `cells-scored.tsv` hold the number per cell",
            f(a.min_pos_per30, 0)
        ));
    }
    cfg.filter_axes.clone_from(&a.filter_axes);
    // pass 1: every cell, sums per phase and block
    let scan = Scan::merge(
        a.book
            .iter()
            .zip(prefixes.iter())
            .map(|(b, pre)| scan_stats(b, &spans, pre))
            .collect::<Result<Vec<_>>>()?,
    )
    .ok_or_else(|| anyhow!("no book"))?;
    let (stats, caps, n_rows, outside) = (&scan.stats, scan.caps, scan.rows, scan.outside);
    for d in &mut cells.defs {
        if let Some(h) = scan.fillsets.get(&d.id) {
            d.fillset.clone_from(h);
        }
        if let Some((_, ph)) = scan
            .book_phases
            .iter()
            .find(|(pre, _)| d.id.starts_with(pre.as_str()))
        {
            d.want_phases.clone_from(ph);
        }
    }
    if scan.book_phases.iter().any(|(_, ph)| ph.is_empty()) {
        cells.notes.push("a book header has no `phases=`: the missing-phase condition (p) cannot be checked for its cells (`n/a`)".to_string());
    }
    if scan.meta.d0.is_finite() && (scan.meta.d0 - a.d0).abs() > 0.5 {
        cells.notes.push(format!(
            "the book's header says d0 = {} $ but the report is on D0 = {} $ (`--d0`): the book's `net_pct30` is not used, the % are recomputed on `--d0`",
            f(scan.meta.d0, 0),
            f(a.d0, 0)
        ));
    }
    if scan.missing > 0 {
        cells.notes.push(format!(
            "{} (cell, part, block) rows are missing in the book although the cell-part has others: read as a block with no position (the driver writes a row for an empty block, so this is a hole to look at)",
            scan.missing
        ));
    }
    // the guard (h) of each base kind: given on the command line, else 0.9 × the median over the parts of the book's own live control (В-339; no Python-made file)
    let ctrl_guards = control_guards(&cfg, &cells, stats, &tune_idx);
    let mut g_parts: Vec<String> = Vec::new();
    for (kind, given) in [("R3", a.guard_r3), ("R2", a.guard_r2)] {
        let cg = ctrl_guards.iter().find(|c| c.base == kind);
        let g = match (given, cg) {
            (Some(v), _) => {
                g_parts.push(format!(
                    "{kind} guard {} (given by --guard-{})",
                    f(v, 0),
                    kind.to_lowercase()
                ));
                v
            }
            (None, Some(c)) => {
                g_parts.push(format!(
                    "{kind} guard {} = {GUARD_SHARE} × the median {} of the live control `{}`'s {} parts ({})",
                    f(c.guard, 0),
                    f(c.median, 0),
                    c.cell,
                    c.parts.len(),
                    c.parts.iter().map(|(p, r)| format!("{p} {}", f(*r, 0))).collect::<Vec<_>>().join(" / ")
                ));
                c.guard
            }
            (None, None) => {
                g_parts.push(format!("{kind} guard NOT computable (no live {kind} control with rows in the book, no --guard-{}): (h) is `n/a` for its cells", kind.to_lowercase()));
                f64::NAN
            }
        };
        if kind == "R3" {
            cfg.guard_r3 = g;
        } else {
            cfg.guard_r2 = g;
        }
    }
    let (g2, g3) = (cfg.guard_r2, cfg.guard_r3);
    let g_note = format!("exposure guards (h), net $ per 1 000 $ of mean open notional pooled over the tune blocks: {}", g_parts.join("; "));
    let scored = score_all(&cfg, &cells, stats, &tune_idx, &coin3);
    let pl = pipeline(&cfg, &cells, &scored);
    let lo = lomo(&cfg, &cells, stats, &tune_idx, &coin3, 5);
    // finalists: controls, carried centres, picked seeds, the top admitted cells of each stage
    let mut fin: Vec<Finalist> = Vec::new();
    let add = |cell: usize, why: &str, fin: &mut Vec<Finalist>| {
        if !fin.iter().any(|x| x.cell == cell) {
            fin.push(Finalist {
                cell,
                why: why.to_string(),
            });
        }
    };
    for (i, d) in cells.defs.iter().enumerate() {
        if !d.ctrl.is_empty() {
            add(i, &format!("control {}", d.ctrl), &mut fin);
        }
    }
    for c in pl.cands.iter().filter(|c| c.carried) {
        add(c.cell, "carried centre", &mut fin);
    }
    for s in pl.seeds.iter().filter(|s| s.picked) {
        add(s.centre, "stage-2 seed centre", &mut fin);
    }
    {
        let q: Vec<&super::retunesel::Cand> = pl.cands.iter().filter(|c| c.qualifies).collect();
        let rest = pl.cands.iter().filter(|c| !c.qualifies);
        for (k, c) in q.into_iter().chain(rest).take(a.top_plateau).enumerate() {
            add(
                c.cell,
                &format!(
                    "top plateau #{} (block admitted {:.1} %, qualifies {})",
                    k + 1,
                    c.block_adm_pct,
                    if c.qualifies { "yes" } else { "no" }
                ),
                &mut fin,
            );
        }
    }
    for (i, d) in cells.defs.iter().enumerate() {
        if a.finalist_stages.contains(&d.stage) {
            add(i, &format!("cell of stage {}", d.stage), &mut fin);
        }
    }
    for stage in ["s1", "s2", "s3"] {
        let mut v: Vec<(usize, f64)> = cells
            .defs
            .iter()
            .enumerate()
            .filter(|(i, d)| d.stage == stage && sc(&scored, *i).is_some_and(|s| s.adm.ok))
            .map(|(i, _)| (i, sc(&scored, i).map_or(f64::NAN, |s| s.s)))
            .collect();
        v.sort_by(|x, y| y.1.total_cmp(&x.1));
        for (i, _) in v.into_iter().take(a.top) {
            add(i, &format!("top admitted {stage}"), &mut fin);
        }
    }
    // pass 2: the block rows (with `daily`) of the finalists only
    let want: BTreeSet<String> = fin.iter().map(|x| name_of(&cells, x.cell)).collect();
    let mut days: BTreeMap<(String, String), Vec<BlockRow>> = BTreeMap::new();
    if !want.is_empty() {
        for (b, pre) in a.book.iter().zip(prefixes.iter()) {
            days.extend(scan_blocks(b, pre, &|c: &str, _p: &str| want.contains(c))?);
        }
    }
    let tune_keys: Vec<String> = tune_spans.iter().map(|s| s.key.clone()).collect();
    let ctx = Ctx {
        caps,
        deposit: a.d0,
        lot_usd: a.lot_usd,
    };
    let all_range = Span {
        key: "all".into(),
        name: "all tune days".into(),
        lo: t_lo,
        hi: t_hi,
    };
    // the report
    let mut md = String::new();
    let mut tsv = String::from(TSV_HEAD);
    let n_tune_cells = cells
        .defs
        .iter()
        .filter(|d| {
            matches!(
                d.stage.as_str(),
                "s1" | "s1b" | "s2" | "ring" | "ctrl" | "edge"
            )
        })
        .count();
    let fillsets: BTreeSet<&str> = cells
        .defs
        .iter()
        .filter(|d| d.stage != "s3")
        .map(|d| d.fillset.as_str())
        .filter(|s| !s.is_empty())
        .collect();
    let canons: BTreeSet<&str> = cells
        .defs
        .iter()
        .filter(|d| d.stage != "s3")
        .map(|d| d.canon.as_str())
        .filter(|s| !s.is_empty())
        .collect();
    let best = pl
        .cands
        .iter()
        .find(|c| c.carried)
        .map(|c| (c.cell, "carried centre"))
        .or_else(|| {
            fin.iter()
                .find(|x| x.why.starts_with("top admitted"))
                .map(|x| (x.cell, "best admitted"))
        });
    let line1 = match best {
        Some((i, kind)) => {
            let s = sc(&scored, i);
            let base = cells.defs.get(i).map(|d| d.base.clone()).unwrap_or_default();
            let ctl = same_base_control(&cells, &base).and_then(|j| sc(&scored, j));
            format!(
                "{kind} `{}` ({base}): S = {} % of D0 per 30 days (worst tune block {}, phase band {} … {}); the same-base live control: S = {}. Tune score of ONE cell chosen among {n_tune_cells} — a direction, not a result.",
                name_of(&cells, i),
                f(s.map_or(f64::NAN, |x| x.s), 2),
                s.and_then(|x| tune_name.get(x.min_block).cloned()).unwrap_or_default(),
                f(s.map_or(f64::NAN, |x| x.band.0), 2),
                f(s.map_or(f64::NAN, |x| x.band.1), 2),
                f(ctl.map_or(f64::NAN, |x| x.s), 2)
            )
        }
        None => format!("не посчитано: no cell is admitted among {n_tune_cells} tune cells (the funnel below says which condition removes them)."),
    };
    md.push_str(&format!(
        "# TK-1125 retune report — reducer output\n\n**{line1}**\n\n"
    ));
    md.push_str(&format!(
        "Inputs: cells `{}` ({} cells), book `{}` ({n_rows} rows, {outside} outside the spans), D0 = {} $ (no leverage), tune {} ({}), check {}; {g_note}.\n\n",
        a.cells.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", "),
        cells.defs.len(),
        a.book.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", "),
        f(a.d0, 0),
        a.tune,
        tune_name.join(" / "),
        a.check.clone().unwrap_or_else(|| "none yet".into())
    ));
    let missing = [
        ("n_fills", caps.fills),
        ("n_win/usd_win/n_loss/usd_loss/best/worst", caps.wl),
        ("dd", caps.dd),
        ("loss_run", caps.runs),
        ("n_end/end_net/n_netted/netted_net", caps.how),
        ("n_ov", caps.ovl),
        ("mean_open/peak_open", caps.expo),
        ("p99_open", caps.p99),
        ("max_lots/max_lots_coin", caps.lots),
        ("coins/best_coin/no_best/no_top3", caps.coin),
        ("net_bps_fill", caps.bps),
        ("daily", caps.daily),
        ("fp_in", caps.fp),
    ]
    .iter()
    .filter(|(_, ok)| !ok)
    .map(|(n, _)| (*n).to_string())
    .collect::<Vec<_>>();
    if !missing.is_empty() {
        md.push_str(&format!(
            "**Not in the book (the numbers that need them are `none`, a condition that needs them is `n/a` and {}): {}**\n\n",
            if a.unknown_passes { "PASSES by --unknown-passes" } else { "does NOT admit the cell" },
            missing.join(", "),
        ));
    }
    if a.coin3.is_none() {
        md.push_str("No `coin3.tsv`: admission (c) reads the SUM over the tune blocks of the book's own `no_top3` (net without each block's three best coins) — it never exceeds the pooled number, so a pass is a pass and a fail may be a false fail; coins traded = the most coins of one block; the `all tune days` row has no best coin.\n\n");
    }
    for n in &cells.notes {
        md.push_str(&format!("**Note: {n}**\n\n"));
    }
    md.push_str("## 1. Funnel (§ 6.1 admission, per cell; (a) – (e) in every phase of the cell, (h) on the median over its phases, (p) every part the book header lists is there)\n\n");
    md.push_str(&funnel(&cells, &scored));
    md.push_str(&format!(
        "\nThe exposure guard (h): net $ per 1 000 $ of mean open notional pooled over the tune blocks ≥ {} (R3), {} (R2) — {}.\n",
        f(g3, 0),
        f(g2, 0),
        "0.9 × the median over the parts of the same-base live control (computed here from the book, not read from a file)"
    ));
    md.push_str(
        "\n## 2. Controls first (the live R3 / R2 and the R2 best, calendar months on D0)\n\n",
    );
    let mut sec8 = String::new();
    let mut robust = String::new();
    for x in &fin {
        let id = name_of(&cells, x.cell);
        let Some(d) = cells.defs.get(x.cell) else {
            continue;
        };
        let phase_rows: Vec<(&String, &Vec<BlockRow>)> = days
            .iter()
            .filter(|((c, _), _)| *c == id)
            .map(|((_, p), v)| (p, v))
            .collect();
        if phase_rows.is_empty() {
            continue;
        }
        // the median phase by net over the tune days
        let mut by_net: Vec<(f64, usize)> = phase_rows
            .iter()
            .enumerate()
            .map(|(k, (_, v))| {
                (
                    v.iter()
                        .filter(|r| tune_keys.contains(&r.block))
                        .map(|r| r.net)
                        .sum::<f64>(),
                    k,
                )
            })
            .collect();
        by_net.sort_by(|p, q| p.0.total_cmp(&q.0));
        let med = by_net.get((by_net.len().max(1) - 1) / 2).map_or(0, |x| x.1);
        let mut section = format!(
            "### `{id}` — {} ({}, base {}, stage {})\n\n",
            x.why, d.ctrl, d.base_full, d.stage
        );
        if let Some(s) = sc(&scored, x.cell) {
            section.push_str(&format!(
                "S = {} · v2 mean score {} · lowest block {} (per-block m %/30 d: {}) · phases {} · net per 1 000 $ mean open {} (guard {}) · coins traded {} · netted {} % of fills · admission a/b/c/d/e/h/p = {}/{}/{}/{}/{}/{}/{}{}.\n\n",
                f(s.s, 2),
                f(s.s_mean, 2),
                tune_name.get(s.min_block).cloned().unwrap_or_default(),
                s.m_med.iter().zip(tune_name.iter()).map(|(m, n)| format!("{n} {}", f(*m, 2))).collect::<Vec<_>>().join(", "),
                s.n_phases,
                f(s.ratio, 0),
                f(if d.base == "R3" { g3 } else { g2 }, 0),
                f(s.coins, 0),
                f(s.netted_pct, 1),
                yn(s.adm.a), yn(s.adm.b), yn(s.adm.c), yn(s.adm.d), yn(s.adm.e), yn(s.adm.h), yn(s.adm.p),
                if s.adm.f_flag == Some(true) { " · windows not joined (> 2 % of fills in overlapping windows)" } else { "" }
            ));
        }
        for (k, (ph, v)) in phase_rows.iter().enumerate() {
            let mut sp = spans.clone();
            sp.push(all_range.clone());
            let t = compose_all(&sp, &tune_keys, v, ctx, &coin3, &id, ph);
            tsv.push_str(&tsv_rows(&id, ph, &t.rows));
            if k == med {
                let rows: Vec<Row> = t.rows.iter().map(|r| r.0.clone()).collect();
                let (md_tab, _) = render(&rows);
                section.push_str(&format!("Phase `{ph}` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):\n\n{md_tab}\n{}\n", extra_md(&t.rows)));
                section.push_str(&drops_md(v, &tune_keys, ph));
                let tune_rows: Vec<(Row, Extra)> = t
                    .rows
                    .iter()
                    .filter(|r| tune_spans.iter().any(|s| s.key == r.0.key))
                    .cloned()
                    .collect();
                robust.push_str(&robust_md(
                    &format!("`{id}` phase {ph} tune"),
                    &tune_rows,
                    &tune_spans,
                    &tune_daily(&tune_spans, v),
                    ctx.caps.daily,
                ));
            }
        }
        // the phase band per month
        let mut band =
            String::from("Phase band, month % of D0 (min / median / max over the phases): ");
        for sp in &spans {
            let vals: Vec<f64> = phase_rows
                .iter()
                .map(|(_, v)| {
                    100.0 * v.iter().find(|b| b.block == sp.key).map_or(0.0, |b| b.net) / a.d0
                })
                .collect();
            band.push_str(&format!(
                "{} {} / {} / {}; ",
                sp.name,
                f(vals.iter().copied().fold(f64::INFINITY, f64::min), 2),
                f(median(&vals), 2),
                f(vals.iter().copied().fold(f64::NEG_INFINITY, f64::max), 2)
            ));
        }
        section.push_str(&format!("{band}\n\n"));
        if x.why.starts_with("control") {
            md.push_str(&section);
        } else {
            sec8.push_str(&section);
        }
    }
    md.push_str("\n## 3. Sensitivity of S to every axis (one at a time AND all at once)\n\n");
    md.push_str(&sens_section(&cells, &pl, &tune_name));
    md.push_str("\n## 4. Stage 1: the seeds\n\n");
    let (seed_md, seed_tsv) = seeds_section(&cells, &pl, &cfg);
    md.push_str(&seed_md);
    md.push_str("\n## 5. Stage 1b: one-axis-at-a-time profiles\n\n");
    md.push_str(&profile_section(&cells, &scored));
    md.push_str("\n## 6. Stage 2: plateau, ring, carried centres\n\n");
    let (plat_md, rings_tsv) = plateau_section(&cells, &pl, &cfg);
    md.push_str(&plat_md);
    md.push_str("\n## 7. Leave-one-month-out of the whole selection\n\n");
    md.push_str(&lomo_section(&cells, &lo, &tune_name));
    // H6: which block is the lowest, the top 5 against the controls
    let mut top5: Vec<(usize, f64)> = cells
        .defs
        .iter()
        .enumerate()
        .filter(|(i, d)| {
            matches!(d.stage.as_str(), "s1" | "s2") && sc(&scored, *i).is_some_and(|s| s.adm.ok)
        })
        .map(|(i, _)| (i, sc(&scored, i).map_or(f64::NAN, |s| s.s)))
        .collect();
    top5.sort_by(|x, y| y.1.total_cmp(&x.1));
    let last = tune_idx.len().saturating_sub(1);
    let in_last = top5
        .iter()
        .take(5)
        .filter(|(i, _)| sc(&scored, *i).is_some_and(|s| s.min_block == last))
        .count();
    let ctl_last = cells
        .defs
        .iter()
        .enumerate()
        .filter(|(i, d)| !d.ctrl.is_empty() && sc(&scored, *i).is_some_and(|s| s.min_block == last))
        .count();
    md.push_str(&format!(
        "\nH6: the lowest block is `{}` for {in_last} of the top 5 admitted cells and for {ctl_last} of {} controls (the 18-day block has ≈ 1.29 × the noise of a 30-day block, so the minimum falls on it more often by chance).\n",
        tune_name.get(last).cloned().unwrap_or_default(),
        cells.defs.iter().filter(|d| !d.ctrl.is_empty()).count()
    ));
    md.push_str("\n## 8. Calendar-month tables of the finalists (tune months, and the check months when the book has them)\n\n");
    md.push_str(&sec8);
    md.push_str("\n## 9. Robustness block (median phase)\n\n");
    md.push_str(&robust);
    md.push_str("\n## 10. Trial count and the label\n\n");
    md.push_str(&format!(
        "Trial count of the registration: {} (stage 1 16 384 + 1b 492 + 2 46 875 + stage 3 4 190, SPEC § 2). Realised in `cells.tsv`: {} cells of the tune stages (s1, s1b, s2, ring, controls, edge), {} of stage 3; distinct fill sets (hash of the `fp_in` series) among the tune cells: {}; distinct `canon` strings (the same trial counted once): {}. Label: «best of ≤ 3 carried, selected from {n_tune_cells} tune cells (distinct fill sets: {})».\n",
        a.trials,
        n_tune_cells,
        cells.defs.iter().filter(|d| d.stage == "s3").count(),
        if fillsets.is_empty() { "не посчитано (no `fp_in` column)".to_string() } else { fillsets.len().to_string() },
        if canons.is_empty() { "не посчитано (no `canon` column)".to_string() } else { canons.len().to_string() },
        if fillsets.is_empty() { "не посчитано".to_string() } else { fillsets.len().to_string() },
    ));
    fs::create_dir_all(&a.out)?;
    fs::write(a.out.join("retune-report.md"), md)?;
    fs::write(a.out.join("calmonth-finalists.tsv"), tsv)?;
    fs::write(
        a.out.join("cells-scored.tsv"),
        cells_tsv(&cells, &scored, &tune_name),
    )?;
    fs::write(a.out.join("sensitivity.tsv"), sens_tsv(&cells, &pl))?;
    fs::write(a.out.join("stage2-seeds.tsv"), seed_tsv)?;
    fs::write(a.out.join("rings-to-run.tsv"), rings_tsv)?;
    println!(
        "{{\"stage\":\"retune-report\",\"cells\":{},\"scored\":{},\"admitted\":{},\"book_rows\":{n_rows},\"finalists\":{},\"carried\":{},\"seeds_picked\":{}}}",
        cells.defs.len(),
        scored.iter().flatten().count(),
        scored.iter().flatten().filter(|s| s.adm.ok).count(),
        fin.len(),
        pl.cands.iter().filter(|c| c.carried).count(),
        pl.seeds.iter().filter(|s| s.picked).count()
    );
    Ok(())
}
