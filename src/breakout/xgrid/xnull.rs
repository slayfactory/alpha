//! TK-1111: the nulls and selectors the turbo-critic's record of wide sweep 1 asks for, computed from the stored box
//! dumps of the sweep (no engine run): `kb/task/TK-1110/results/`, `docs/research/reviews/tk1110-turbo-critic-2026-12-15.md`
//! sections 1 and 4 (steps 0a – 0e).
//!
//! Per panel and procedure (the four registered ones, the «worst month first» selectors, the strata of the loss of one
//! stop): the walk-forward picks, the fold differences to the base cell in the same month, and
//!  1. the within-month rank of the pick (labels permuted within each month: the rank is uniform on 0…1; z of the sum),
//!  2. the sign flip of the 11 fold differences with the pick sequence held (exact, 2^k patterns),
//!  3. the sign flip with re-selection ([`super::select::flip_null`]),
//!  4. Holm over the readings of a family (an info column, RULEBOOK §3).
//!
//! `--titrate` instead prints the boxes of a run whose description matches `key=v1|v2 …` (the `rf` titration).
//! Counts and sums are printed; no typical-value word appears in a header.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{ensure, Context, Result};

use super::fastnull::{flip_null_many, FastNull, Reading};
use super::out::FX_SCALE;
use super::select::{
    flip_null, fmt_fx, rank_counts, walk_forward, FlipNull, Report, Rule, WfCfg, Window,
};
use super::spec::Source;
use super::xselect::{build_panel_cap, labels17, parse_panels, pick_line, stratum_levels, Run};

pub struct XnOpts {
    pub panels: PathBuf,
    pub out: PathBuf,
    pub draws: u32,
    pub seed: u64,
    pub threads: usize,
    pub min_train: usize,
    /// Panel names to read (comma list; empty = all) and to skip (comma list of substrings).
    pub only: String,
    pub skip: String,
    /// `--titrate`: run directories (comma list) whose boxes are printed instead of the nulls; `filter` = `key=v1|v2 …`.
    pub titrate: Option<String>,
    pub filter: String,
    /// The reference null (`flip_null`, one reading per pass) instead of the fast one (`fastnull`, all readings of a panel in one pass); the same numbers.
    pub null_ref: bool,
}

/// One procedure of the TK-1111 reading.
struct XProc {
    name: &'static str,
    family: &'static str,
    rule: Rule,
    reverse: bool,
    /// Stratum: the loss of one stop at most this in size, fixed point (`None` = any).
    cap: Option<i64>,
}

const CAP16: i64 = 16_000;
const CAP25: i64 = 25_000;
const CAP33: i64 = 33_000;
/// The strata, tightest first (the fast null reads them as nested levels).
const CAPS: [i64; 3] = [CAP16, CAP25, CAP33];

fn procs() -> Vec<XProc> {
    let p = |name, family, rule, reverse, cap| XProc {
        name,
        family,
        rule,
        reverse,
        cap,
    };
    vec![
        p("total-expanding", "registered", Rule::Total, false, None),
        p(
            "monthsup-expanding",
            "registered",
            Rule::MonthsUpThenTotal,
            false,
            None,
        ),
        p("total-reversed", "registered", Rule::Total, true, None),
        p(
            "monthsup-reversed",
            "registered",
            Rule::MonthsUpThenTotal,
            true,
            None,
        ),
        p(
            "worst-expanding",
            "worst-first",
            Rule::WorstThenTotal,
            false,
            None,
        ),
        p(
            "worst-reversed",
            "worst-first",
            Rule::WorstThenTotal,
            true,
            None,
        ),
        p(
            "upworst-expanding",
            "worst-first",
            Rule::UpWorstTotal,
            false,
            None,
        ),
        p(
            "upworst-reversed",
            "worst-first",
            Rule::UpWorstTotal,
            true,
            None,
        ),
        p(
            "total-expanding-lps1.6",
            "strata",
            Rule::Total,
            false,
            Some(CAP16),
        ),
        p(
            "total-reversed-lps1.6",
            "strata",
            Rule::Total,
            true,
            Some(CAP16),
        ),
        p(
            "total-expanding-lps2.5",
            "strata",
            Rule::Total,
            false,
            Some(CAP25),
        ),
        p(
            "total-reversed-lps2.5",
            "strata",
            Rule::Total,
            true,
            Some(CAP25),
        ),
        p(
            "total-expanding-lps3.3",
            "strata",
            Rule::Total,
            false,
            Some(CAP33),
        ),
        p(
            "total-reversed-lps3.3",
            "strata",
            Rule::Total,
            true,
            Some(CAP33),
        ),
    ]
}

/// Standard normal distribution function (Numerical Recipes `erfcc`, relative error below 1.2e-7).
pub fn phi(z: f64) -> f64 {
    let x = -z / std::f64::consts::SQRT_2;
    let a = x.abs();
    let t = 1.0 / (1.0 + 0.5 * a);
    let poly = -a * a - 1.265_512_23
        + t * (1.000_023_68
            + t * (0.374_091_96
                + t * (0.096_784_18
                    + t * (-0.186_288_06
                        + t * (0.278_868_07
                            + t * (-1.135_203_98
                                + t * (1.488_515_87 + t * (-0.822_152_23 + t * 0.170_872_77))))))));
    let r = t * poly.exp();
    let erfc = if x >= 0.0 { r } else { 2.0 - r };
    0.5 * erfc
}

/// Holm step-down adjusted p-values of one family (in the order of `ps`).
pub fn holm(ps: &[f64]) -> Vec<f64> {
    let m = ps.len();
    let mut idx: Vec<usize> = (0..m).collect();
    idx.sort_by(|&a, &b| ps[a].total_cmp(&ps[b]));
    let mut out = vec![0.0; m];
    let mut run = 0.0f64;
    for (k, &i) in idx.iter().enumerate() {
        run = run.max(((m - k) as f64 * ps[i]).min(1.0));
        out[i] = run;
    }
    out
}

/// The exact sign-flip p of the sum of `ds` with the pick sequence held: the share of the 2^k sign patterns whose sum is
/// at or above the real sum (NaN for no fold or more than 20).
pub fn exact_flip_p(ds: &[i32]) -> f64 {
    let k = ds.len();
    if k == 0 || k > 20 {
        return f64::NAN;
    }
    let real: i64 = ds.iter().map(|&d| i64::from(d)).sum();
    let mut ge = 0u64;
    for mask in 0u32..(1u32 << k) {
        let s: i64 = ds
            .iter()
            .enumerate()
            .map(|(i, &d)| {
                if (mask >> i) & 1 == 1 {
                    -i64::from(d)
                } else {
                    i64::from(d)
                }
            })
            .sum();
        if s >= real {
            ge += 1;
        }
    }
    ge as f64 / (1u64 << k) as f64
}

/// z of the within-month ranks: u = (variants above + half of the equal) / N per fold, the sum of k uniform ranks has
/// expected value k/2 and variance k/12 under permuted labels; a good pick has a small u and a negative z.
pub fn rank_z(us: &[f64]) -> f64 {
    let k = us.len() as f64;
    if us.is_empty() {
        return f64::NAN;
    }
    (us.iter().sum::<f64>() - k / 2.0) / (k / 12.0).sqrt()
}

/// One reading: a procedure of a panel.
struct Row {
    panel: String,
    line: String,
    family: &'static str,
    proc: &'static str,
    n_cells: u64,
    records: u64,
    folds: usize,
    dsum: i64,
    pos: usize,
    neg: usize,
    zero: usize,
    worst_test: i32,
    below0: usize,
    base_below0: usize,
    distinct: usize,
    z: f64,
    p_rank: f64,
    p_fix: f64,
    flip: FlipNull,
    p_re: f64,
    holm_re_fam: f64,
    holm_re_all: f64,
    holm_fix_fam: f64,
    holm_fix_all: f64,
}

fn pp(fx: i64, per: usize) -> f64 {
    fx as f64 / FX_SCALE as f64 / per.max(1) as f64
}

const CSV_HEAD: &str = "panel,line,family,procedure,N_cells,records,folds,delta_pp_month,folds_above_0,folds_below_0,folds_at_0,worst_test_month_pp,test_months_below_0,base_months_below_0,distinct_picks,rank_z,p_rank,p_flip_fixed_picks,flip_draws,p_flip_reselect,folds_above_0_ge_draws,null_sum_lo5_pp_month,null_sum_hi95_pp_month,holm_reselect_family,holm_reselect_all,holm_fixed_family,holm_fixed_all\n";

fn csv_row(r: &Row) -> String {
    format!(
        "{},{},{},{},{},{},{},{:.2},{},{},{},{:.2},{},{},{},{:.2},{:.4},{:.4},{},{:.4},{},{:.2},{:.2},{:.4},{:.4},{:.4},{:.4}\n",
        r.panel,
        r.line,
        r.family,
        r.proc,
        r.n_cells,
        r.records,
        r.folds,
        pp(r.dsum, r.folds),
        r.pos,
        r.neg,
        r.zero,
        f64::from(r.worst_test) / FX_SCALE as f64,
        r.below0,
        r.base_below0,
        r.distinct,
        r.z,
        r.p_rank,
        r.p_fix,
        r.flip.draws,
        r.p_re,
        r.flip.ge_pos,
        pp(r.flip.lo5, r.folds),
        pp(r.flip.hi95, r.folds),
        r.holm_re_fam,
        r.holm_re_all,
        r.holm_fix_fam,
        r.holm_fix_all,
    )
}

fn fold_text(
    rep: &Report,
    us: &[f64],
    labels: &[String],
    mut name: impl FnMut(u64, u64) -> String,
) -> String {
    let mut t = String::new();
    for (f, u) in rep.folds.iter().zip(us) {
        let _ = writeln!(
            t,
            "fold {} (test {}): pick {} | test {} | base {} | difference {} | rank u {:.3}",
            f.fold,
            labels.get(f.test_month).map_or("?", String::as_str),
            name(f.trial, f.cells),
            fmt_fx(i64::from(f.test_net)),
            f.base_test
                .map_or("nc".to_string(), |x| fmt_fx(i64::from(x))),
            f.delta.map_or("nc".to_string(), |x| fmt_fx(i64::from(x))),
            u
        );
    }
    t
}

/// The re-selection nulls of all procedures of a panel in one pass over its records (the strata are levels of the same
/// rows); the full panel stays in `built` (key 0) for the walks.
fn fast_null(
    runs: &[Run],
    p: &super::xselect::PanelIn,
    ps: &[XProc],
    o: &XnOpts,
    built: &mut BTreeMap<i64, (super::select::MemPanel, usize, u64)>,
) -> Result<FastNull> {
    let t = Instant::now();
    if let Entry::Vacant(e) = built.entry(0) {
        e.insert(build_panel_cap(runs, p, None)?);
    }
    let (panel, base_row, _) = built.get(&0).context("panel")?;
    let level = stratum_levels(runs, p, &CAPS)?;
    let readings: Vec<Reading> = ps
        .iter()
        .map(|pr| Reading {
            rule: pr.rule,
            reverse: pr.reverse,
            stratum: pr
                .cap
                .and_then(|c| CAPS.iter().position(|&x| x == c))
                .unwrap_or(CAPS.len()),
        })
        .collect();
    let mut cfg = WfCfg::new(16);
    cfg.min_train = o.min_train;
    cfg.seed = o.seed;
    cfg.threads = o.threads;
    let f = flip_null_many(panel, &level, &readings, &cfg, *base_row, o.draws)?;
    eprintln!(
        "xnull: panel {} fast null: {} readings x {} draws on {} records ({} distinct rows) in {:.1} s",
        p.name,
        readings.len(),
        o.draws,
        f.records,
        f.distinct,
        t.elapsed().as_secs_f64()
    );
    Ok(f)
}

fn wanted(o: &XnOpts, name: &str) -> bool {
    let only: Vec<&str> = o.only.split(',').filter(|s| !s.is_empty()).collect();
    let skip: Vec<&str> = o.skip.split(',').filter(|s| !s.is_empty()).collect();
    (only.is_empty() || only.contains(&name)) && !skip.iter().any(|s| name.contains(s))
}

pub fn run(o: XnOpts) -> Result<()> {
    if let Some(dirs) = &o.titrate {
        return titrate(dirs, &o.filter, &o.out);
    }
    let t0 = Instant::now();
    fs::create_dir_all(&o.out)?;
    let mut runs: Vec<Run> = Vec::new();
    let panels = parse_panels(&fs::read_to_string(&o.panels)?, &mut runs)?;
    eprintln!(
        "xnull: {} runs, {} boxes read in {:.1} s",
        runs.len(),
        runs.iter().map(|r| r.recs.len()).sum::<usize>(),
        t0.elapsed().as_secs_f64()
    );
    let labels = labels17();
    let ps = procs();
    let mut rows: Vec<Row> = Vec::new();
    let mut srcs: BTreeMap<usize, Option<Source>> = BTreeMap::new();
    for p in panels.iter().filter(|p| wanted(&o, &p.name)) {
        let tp = Instant::now();
        let mut txt = format!("== panel {} (line {}) ==\n", p.name, p.line);
        let mut built: BTreeMap<i64, (super::select::MemPanel, usize, u64)> = BTreeMap::new();
        let fast = if o.null_ref {
            None
        } else {
            Some(fast_null(&runs, p, &ps, &o, &mut built)?)
        };
        for (pi, pr) in ps.iter().enumerate() {
            let key = pr.cap.unwrap_or(0);
            if let Entry::Vacant(e) = built.entry(key) {
                e.insert(build_panel_cap(&runs, p, pr.cap)?);
            }
            let (panel, base_row, records) = built.get(&key).context("panel")?;
            if *records == 0 {
                let _ = writeln!(
                    txt,
                    "--- {} [{}]: no record in the stratum ---\n",
                    pr.name, pr.family
                );
                continue;
            }
            let mut cfg = WfCfg::new(16);
            cfg.window = Window::Expanding;
            cfg.rule = pr.rule;
            cfg.min_train = o.min_train;
            cfg.null_draws = 0;
            cfg.seed = o.seed;
            cfg.threads = o.threads;
            cfg.base_row = Some(*base_row);
            cfg.reverse = pr.reverse;
            let rep = walk_forward(panel, &cfg)?;
            let ds: Vec<i32> = rep.folds.iter().filter_map(|f| f.delta).collect();
            let us: Vec<f64> = rep
                .folds
                .iter()
                .map(|f| {
                    let (above, equal) = rank_counts(panel, f.test_month, f.test_net);
                    (above as f64 + equal as f64 / 2.0) / f.n_trials.max(1) as f64
                })
                .collect();
            let z = rank_z(&us);
            let flip = match fast.as_ref().and_then(|f| f.nulls.get(pi)) {
                Some(f) => f.clone(),
                None => flip_null(panel, &cfg, *base_row, o.draws)?,
            };
            ensure!(
                flip.real_sum == ds.iter().map(|&d| i64::from(d)).sum::<i64>(),
                "{} {}: the flip null's real sum differs from the walk's",
                p.name,
                pr.name
            );
            let distinct: BTreeSet<u64> = rep.folds.iter().map(|f| f.trial).collect();
            let row = Row {
                panel: p.name.clone(),
                line: p.line.clone(),
                family: pr.family,
                proc: pr.name,
                n_cells: rep.n_trials.saturating_sub(1),
                records: *records,
                folds: rep.folds.len(),
                dsum: flip.real_sum,
                pos: ds.iter().filter(|&&d| d > 0).count(),
                neg: ds.iter().filter(|&&d| d < 0).count(),
                zero: ds.iter().filter(|&&d| d == 0).count(),
                worst_test: rep.folds.iter().map(|f| f.test_net).min().unwrap_or(0),
                below0: rep.months_below_zero(),
                base_below0: rep
                    .folds
                    .iter()
                    .filter(|f| f.base_test.is_some_and(|b| b < 0))
                    .count(),
                distinct: distinct.len(),
                z,
                p_rank: phi(z),
                p_fix: exact_flip_p(&ds),
                p_re: (1.0 + f64::from(flip.ge_sum)) / (f64::from(flip.draws) + 1.0),
                flip,
                holm_re_fam: 1.0,
                holm_re_all: 1.0,
                holm_fix_fam: 1.0,
                holm_fix_all: 1.0,
            };
            let _ = writeln!(
                txt,
                "--- {} [{}] N {} variants in {} records ---",
                pr.name, pr.family, row.n_cells, row.records
            );
            txt += &fold_text(&rep, &us, &labels, |tag, cells| {
                pick_line(&runs, &mut srcs, tag, cells)
            });
            let _ = writeln!(
                txt,
                "sum of the differences {:.2} pp a month (folds above 0: {}, below 0: {}, at 0: {}); rank z {:.2} (p {:.4}); sign flip, picks held, exact over 2^{}: p {:.4}; sign flip with re-selection ({} draws): p {:.4}, folds above 0 reached in {} draws, null sum 5th … 95th {:.2} … {:.2} pp a month\n",
                pp(row.dsum, row.folds),
                row.pos,
                row.neg,
                row.zero,
                row.z,
                row.p_rank,
                row.folds,
                row.p_fix,
                row.flip.draws,
                row.p_re,
                row.flip.ge_pos,
                pp(row.flip.lo5, row.folds),
                pp(row.flip.hi95, row.folds)
            );
            rows.push(row);
        }
        fs::write(o.out.join(format!("{}.txt", p.name)), &txt)?;
        eprintln!(
            "xnull: panel {} in {:.1} s",
            p.name,
            tp.elapsed().as_secs_f64()
        );
    }
    // Holm per family and over all readings, on the re-selection p and on the held-picks p
    let fams: BTreeSet<&'static str> = rows.iter().map(|r| r.family).collect();
    let all_re: Vec<f64> = rows.iter().map(|r| r.p_re).collect();
    let all_fix: Vec<f64> = rows.iter().map(|r| r.p_fix).collect();
    let (h_re, h_fix) = (holm(&all_re), holm(&all_fix));
    for (r, (a, b)) in rows.iter_mut().zip(h_re.iter().zip(&h_fix)) {
        r.holm_re_all = *a;
        r.holm_fix_all = *b;
    }
    for f in fams {
        let idx: Vec<usize> = rows
            .iter()
            .enumerate()
            .filter(|(_, r)| r.family == f)
            .map(|(i, _)| i)
            .collect();
        let hr = holm(&idx.iter().map(|&i| rows[i].p_re).collect::<Vec<_>>());
        let hf = holm(&idx.iter().map(|&i| rows[i].p_fix).collect::<Vec<_>>());
        for (k, &i) in idx.iter().enumerate() {
            rows[i].holm_re_fam = hr[k];
            rows[i].holm_fix_fam = hf[k];
        }
    }
    let mut csv = String::from(CSV_HEAD);
    for r in &rows {
        csv += &csv_row(r);
    }
    fs::write(o.out.join("xnull.csv"), &csv)?;
    eprintln!(
        "xnull: {} readings, {} draws each, in {:.1} s",
        rows.len(),
        o.draws,
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}

/// The boxes of the runs whose description holds every `key=v1|v2` of the filter, one line each:
/// run, first variant id, variants, description, the 17 month nets, class counts and sums (stops, small minuses, wins), unresolved lots.
fn titrate(dirs: &str, filter: &str, out: &Path) -> Result<()> {
    let want: Vec<(String, Vec<String>)> = filter
        .split_whitespace()
        .filter_map(|t| t.split_once('='))
        .map(|(k, v)| (k.to_string(), v.split('|').map(str::to_string).collect()))
        .collect();
    fs::create_dir_all(out)?;
    let mut s = String::from("run\tid\tcells\tdescription\tnets_17\tstops_n\tstops_sum\tsmall_n\tsmall_sum\twins_n\twins_sum\tunres\n");
    let mut kept = 0usize;
    for d in dirs.split(',').filter(|d| !d.is_empty()) {
        let run = Run::open(Path::new(d))?;
        let src = run.source()?;
        for x in &run.recs {
            let desc = src.describe(x.id);
            let toks: BTreeMap<&str, &str> = desc
                .split_whitespace()
                .filter_map(|t| t.split_once('='))
                .collect();
            if !want.iter().all(|(k, vs)| {
                toks.get(k.as_str())
                    .is_some_and(|v| vs.iter().any(|w| w == v))
            }) {
                continue;
            }
            kept += 1;
            let nets: Vec<String> = x.net.iter().map(|&v| fmt_fx(i64::from(v))).collect();
            let _ = writeln!(
                s,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                run.name(),
                x.id,
                x.cells,
                desc,
                nets.join(";"),
                x.n[0],
                fmt_fx(x.sum[0]),
                x.n[1],
                fmt_fx(x.sum[1]),
                x.n[2],
                fmt_fx(x.sum[2]),
                x.unres
            );
        }
    }
    fs::write(out.join("titration.tsv"), &s)?;
    eprintln!(
        "xnull: titration {kept} boxes -> {}/titration.tsv",
        out.display()
    );
    Ok(())
}

#[cfg(test)]
#[path = "xnull_tests.rs"]
mod xnull_tests;
