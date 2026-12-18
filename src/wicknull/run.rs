//! The two drivers: `run_metrics` (the per-coin metric table and the per-cell summary of every cell of a run, in % of the coin's ONE capital) and `run_jobs` (the nulls and the verdicts of a list of jobs).
//!
//! A job = one observed cell `cell` read against the reference cell `ref` (the ungated list the draws thin out), the excluded coin `excl`, the way `q` is set (`qkind`) and the draws' `modes`:
//! * `share`        q = 1 - fills(cell) / fills(ref)                         (the §1.2 null of P1 / P4 / P5b);
//! * `share-guard`  the same, but a cell with no fewer fills than its reference (q <= 1e-12) or none has no null (P7b / P9);
//! * `money`        q = clip(1 - money(cell) / money(ref), 0, 1), the money without the excluded coin: the SAME base's fills refused at random until the null keeps the cell's money in expectation (P5b's «selective» null).
//!
//! Verdict flags per (job, mode) (% of the coin's one capital, the episode statistics without the excluded coin): `low_i` = episodes < -2 % below the null's p5, `low_ii` = the ten worst episodes below p5, `lower` = either (strict),
//! `lower_tol` = either with the 1e-12 margin of P7b / P9, `low_dd` = the largest drawdown below p5, `eps_above_p95`, `money_below_p5`, `money_above_p95`, `book_below_p5`. The count over the phases of one (cell, ref, excl, qkind, mode) is the
//! «beats the null at k of n phases» line (`verdict_k`).

use super::io::{ff, write_tsv, JobSpec, Run};
use super::metrics::{book_dd, coin_metrics, episode_spans, Fill, Metrics};
use super::nullstat::{
    null_draws_queue, par_map, CoinTable, DrawTask, Mode, NullStat, Ref, SortedSet, CHUNK, J_BOOK,
    J_DD_EX, J_EPS_EX, J_MONEY, J_W10_EX, STAT,
};
use super::stats::np_sum;
use super::{Month, POS};
use crate::wickwalk::num::f64_from_usize;
use anyhow::Result;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::time::Instant;

/// A row of the per-coin table on the coin's one capital (`wick_p1r2_agg.per_coin_table`): the %-columns that scale with the capital are rescaled exactly from the coin's own-capital metrics.
pub struct CoinRow {
    pub id: u32,
    pub sym: String,
    pub m: Metrics,
    pub cap_own: f64,
}

pub fn per_coin_table(fills: &[Fill], coins: &CoinTable, month: Month) -> Vec<CoinRow> {
    let mut by: BTreeMap<u32, Vec<Fill>> = BTreeMap::new();
    for f in fills {
        by.entry(f.coin).or_default().push(*f);
    }
    let mut rows: Vec<CoinRow> = by
        .into_iter()
        .map(|(id, g)| {
            let mut m = coin_metrics(&g, true, month);
            let cap = coins.cap.get(id as usize).copied().unwrap_or(f64::NAN);
            let f = m.capital / cap;
            let cap_own = m.capital;
            m.net_pct *= f;
            m.gross_profit_pct *= f;
            m.gross_loss_pct *= f;
            m.max_dd_pct *= f;
            m.capital = cap;
            CoinRow {
                id,
                sym: coins.sym.get(id as usize).cloned().unwrap_or_default(),
                m,
                cap_own,
            }
        })
        .collect();
    rows.sort_by(|a, b| a.sym.cmp(&b.sym));
    rows
}

fn argmax_non_nan(v: impl Iterator<Item = (usize, f64)>) -> Option<(usize, f64)> {
    let mut best: Option<(usize, f64)> = None;
    for (i, x) in v {
        if x.is_nan() {
            continue;
        }
        if best.is_none_or(|(_, b)| x > b) {
            best = Some((i, x));
        }
    }
    best
}

/// The coin with the largest realised drawdown % (the first of equals, by symbol) of a cell.
pub fn worst_coin(fills: &[Fill], coins: &CoinTable, month: Month) -> Option<String> {
    let t = per_coin_table(fills, coins, month);
    argmax_non_nan(t.iter().enumerate().map(|(i, r)| (i, r.m.max_dd_pct)))
        .and_then(|(i, _)| t.get(i).map(|r| r.sym.clone()))
}

const SUMMARY_HEAD: [&str; 22] = [
    "cell",
    "fills",
    "coins",
    "dd_max",
    "dd_coin",
    "dd_max_exUAI",
    "dd_exUAI_coin",
    "mtm_max",
    "mtm_coin",
    "mtm_max_exUAI",
    "mtm_exUAI_coin",
    "book_cap_usd",
    "book_dd_pct",
    "book_dd_pct_exUAI",
    "eps",
    "eps_lt2",
    "eps_lt2_exUAI",
    "eps_lt5",
    "worst10_loss_pp",
    "worst10_loss_pp_exUAI",
    "money_usd",
    "money_exUAI_usd",
];

fn sym_or_dash(v: Option<(usize, f64)>, t: &[CoinRow]) -> (String, f64) {
    v.and_then(|(i, x)| t.get(i).map(|r| (r.sym.clone(), x)))
        .unwrap_or(("-".to_string(), f64::NAN))
}

fn summary_row(run: &Run, ci: usize, excl: &str) -> Vec<String> {
    let fills: &[Fill] = run.fills.get(ci).map_or(&[], Vec::as_slice);
    let coins = &run.coins;
    let is_excl_coin = |f: &Fill| coins.sym.get(f.coin as usize).is_some_and(|s| s == excl);
    let t = per_coin_table(fills, coins, run.month);
    let is_ex = |r: &CoinRow| r.sym == excl;
    let (dd_coin, dd_max) = sym_or_dash(
        argmax_non_nan(t.iter().enumerate().map(|(i, r)| (i, r.m.max_dd_pct))),
        &t,
    );
    let (dd_ex_coin, dd_max_ex) = sym_or_dash(
        argmax_non_nan(
            t.iter()
                .enumerate()
                .filter(|(_, r)| !is_ex(r))
                .map(|(i, r)| (i, r.m.max_dd_pct)),
        ),
        &t,
    );
    let mtm: Vec<f64> = t
        .iter()
        .map(|r| {
            run.mtm
                .get(ci)
                .and_then(|h| h.get(&r.id))
                .map_or(f64::NAN, |m| m[0] / r.m.capital * 100.0)
        })
        .collect();
    let (mtm_coin, mtm_max) = sym_or_dash(argmax_non_nan(mtm.iter().copied().enumerate()), &t);
    let (mtm_ex_coin, mtm_max_ex) = sym_or_dash(
        argmax_non_nan(
            mtm.iter()
                .copied()
                .enumerate()
                .filter(|(i, _)| t.get(*i).is_some_and(|r| !is_ex(r))),
        ),
        &t,
    );
    let all: Vec<&Fill> = fills.iter().collect();
    let kept: Vec<&Fill> = fills.iter().filter(|f| !is_excl_coin(f)).collect();
    let (bcap, bdd) = book_dd(&all);
    let (bcap_u, bdd_u) = book_dd(&kept);
    // the episodes: per coin by symbol, the fills in the entry order, the sum of an episode as numpy's pairwise sum of its slice
    let mut ep_all: Vec<f64> = Vec::new();
    let mut ep_ex: Vec<f64> = Vec::new();
    for r in &t {
        let mut g: Vec<&Fill> = fills.iter().filter(|f| f.coin == r.id).collect();
        g.sort_by(|a, b| a.t_in.total_cmp(&b.t_in));
        let ti: Vec<f64> = g.iter().map(|f| f.t_in).collect();
        let to: Vec<f64> = g.iter().map(|f| f.t_out).collect();
        let usd: Vec<f64> = g.iter().map(|f| f.usd()).collect();
        for (a, b) in episode_spans(&ti, &to) {
            let v = usd.get(a..b).map_or(0.0, np_sum) / r.m.capital * 100.0;
            ep_all.push(v);
            if !is_ex(r) {
                ep_ex.push(v);
            }
        }
    }
    let lt = |v: &[f64], x: f64| v.iter().filter(|&&e| e < x).count();
    let w10 = |v: &[f64]| {
        let mut s = v.to_vec();
        s.sort_by(f64::total_cmp);
        -np_sum(s.split_at(s.len().min(10)).0)
    };
    let usd_all: Vec<f64> = fills.iter().map(Fill::usd).collect();
    let usd_ex: Vec<f64> = fills
        .iter()
        .filter(|f| !is_excl_coin(f))
        .map(Fill::usd)
        .collect();
    vec![
        run.cells.get(ci).cloned().unwrap_or_default(),
        fills.len().to_string(),
        t.len().to_string(),
        ff(dd_max),
        dd_coin,
        ff(dd_max_ex),
        dd_ex_coin,
        ff(mtm_max),
        mtm_coin,
        ff(mtm_max_ex),
        mtm_ex_coin,
        ff(bcap),
        ff(if bcap > 0.0 {
            bdd / bcap * 100.0
        } else {
            f64::NAN
        }),
        ff(if bcap_u > 0.0 {
            bdd_u / bcap_u * 100.0
        } else {
            f64::NAN
        }),
        ep_all.len().to_string(),
        lt(&ep_all, -2.0).to_string(),
        lt(&ep_ex, -2.0).to_string(),
        lt(&ep_all, -5.0).to_string(),
        ff(w10(&ep_all)),
        ff(w10(&ep_ex)),
        ff(np_sum(&usd_all)),
        ff(np_sum(&usd_ex)),
    ]
}

const COIN_HEAD: [&str; 22] = [
    "cell",
    "coin",
    "trades",
    "net_pct",
    "gross_profit_pct",
    "gross_loss_pct",
    "max_dd_pct",
    "sharpe",
    "sharpe_ann",
    "best_pct",
    "worst_pct",
    "max_losses_row",
    "win_pct",
    "mfe_med_pct",
    "mfe_min_pct",
    "mae_med_pct",
    "mae_worst_pct",
    "capital",
    "cap_own",
    "mtm_dd_pct",
    "float_min_pct",
    "net_usd",
];

pub const UNITS: &str = "\
every % is of the coin's ONE capital in $ (coins.tsv, the E1 base's: the most positions open at one instant x 500 $), never pooled; $ only in the last column and in the book / money columns
capital        the coin's one capital $; cap_own = the coin's own capital of this cell (the most positions open at one instant x 500 $)
net_pct        sum of the net $ of the fills / capital x 100 (gross_profit_pct / gross_loss_pct = the winners / the losers, same capital)
max_dd_pct     the largest fall of the running realised $ (fills in the order of exit, start 0) / capital x 100
sharpe         mean / std (ddof 1) of the daily returns of the coin's equity (the net $ realised on a GMT+4 day / cap_own, each day of the month, a day without a fill = 0), not annualised; sharpe_ann = x sqrt(365)
best_pct/worst_pct  the best / worst fill in % of its 500 $ position;  win_pct = share of fills with net > 0;  max_losses_row = the longest run of losing fills in the order of exit
mfe/mae        median and worst of the best / worst price of the position in % of the entry price, before fees
mtm_dd_pct     the largest drawdown of the equity marked at every 1-s close (the walker's m.f64 dd_mtm_usd) / capital x 100;  float_min_pct = the worst open result at a mark / capital x 100
summary.tsv    dd_max / mtm_max = the largest of the coins, % of the coin's capital (exUAI: without the excluded coin); book_dd_pct = the largest fall of the running realised $ of all fills / the book's capital (the most positions open at one instant x 500 $) x 100;
               eps = episodes (a fill opens one when no earlier fill of the coin is still open) in % of the coin's capital, eps_lt2 / eps_lt5 = the number below -2 % / -5 %, worst10_loss_pp = the sum of the ten worst as a loss in pp;
               money_usd = the net $ of all fills (the last column of the money, $)
";

pub fn run_metrics(run: &Run, excl: &str, out: &Path) -> Result<()> {
    std::fs::create_dir_all(out)?;
    let mut sum_rows = Vec::new();
    let mut coin_rows = Vec::new();
    for (ci, (cell, cell_fills)) in run.cells.iter().zip(&run.fills).enumerate() {
        if cell_fills.is_empty() {
            continue;
        }
        sum_rows.push(summary_row(run, ci, excl));
        for r in per_coin_table(cell_fills, &run.coins, run.month) {
            let mm = run.mtm.get(ci).and_then(|h| h.get(&r.id));
            let m = &r.m;
            coin_rows.push(vec![
                cell.clone(),
                r.sym.clone(),
                m.trades.to_string(),
                ff(m.net_pct),
                ff(m.gross_profit_pct),
                ff(m.gross_loss_pct),
                ff(m.max_dd_pct),
                ff(m.sharpe),
                ff(m.sharpe_ann),
                ff(m.best_pct),
                ff(m.worst_pct),
                ff(m.max_losses_row),
                ff(m.win_pct),
                ff(m.mfe_med_pct),
                ff(m.mfe_min_pct),
                ff(m.mae_med_pct),
                ff(m.mae_worst_pct),
                ff(m.capital),
                ff(r.cap_own),
                ff(mm.map_or(f64::NAN, |x| x[0] / m.capital * 100.0)),
                ff(mm.map_or(f64::NAN, |x| x[2] / m.capital * 100.0)),
                ff(m.net_usd),
            ]);
        }
    }
    write_tsv(&out.join("summary.tsv"), &SUMMARY_HEAD, &sum_rows)?;
    write_tsv(&out.join("per-coin.tsv"), &COIN_HEAD, &coin_rows)?;
    std::fs::write(out.join("units.txt"), UNITS)?;
    Ok(())
}

const NULL_HEAD: [&str; 13] = [
    "phase",
    "cell",
    "ref",
    "excl",
    "qkind",
    "mode",
    "q",
    "stat",
    "obs",
    "p5",
    "p50",
    "p95",
    "share_draws_at_least_as_good",
];

const VERDICT_HEAD: [&str; 16] = [
    "phase",
    "cell",
    "ref",
    "excl",
    "qkind",
    "mode",
    "q",
    "low_i",
    "low_ii",
    "lower",
    "lower_tol",
    "low_dd",
    "eps_above_p95",
    "money_below_p5",
    "money_above_p95",
    "book_below_p5",
];

const K_HEAD: [&str; 14] = [
    "cell",
    "ref",
    "excl_spec",
    "qkind",
    "mode",
    "n_phases",
    "k_lower",
    "k_lower_tol",
    "k_low_i",
    "k_low_ii",
    "k_low_dd",
    "k_eps_above_p95",
    "k_money_below_p5",
    "k_money_above_p95",
];

#[derive(Clone, Copy, Default)]
struct Flags {
    low_i: bool,
    low_ii: bool,
    lower: bool,
    lower_tol: bool,
    low_dd: bool,
    eps_above_p95: bool,
    money_below_p5: bool,
    money_above_p95: bool,
    book_below_p5: bool,
}

fn flags(ns: &[NullStat]) -> Flags {
    let (Some(i), Some(ii), Some(dd), Some(mo), Some(bk)) = (
        ns.get(J_EPS_EX),
        ns.get(J_W10_EX),
        ns.get(J_DD_EX),
        ns.get(J_MONEY),
        ns.get(J_BOOK),
    ) else {
        return Flags::default(); // a null of the 8 statistics always has all five
    };
    let tol = 1e-12;
    Flags {
        low_i: i.obs < i.p5,
        low_ii: ii.obs < ii.p5,
        lower: i.obs < i.p5 || ii.obs < ii.p5,
        lower_tol: i.obs < i.p5 - tol || ii.obs < ii.p5 - tol,
        low_dd: dd.obs < dd.p5,
        eps_above_p95: i.obs > i.p95,
        money_below_p5: mo.obs < mo.p5,
        money_above_p95: mo.obs > mo.p95,
        book_below_p5: bk.obs < bk.p5,
    }
}

pub struct NullOut {
    pub null_rows: Vec<Vec<String>>,
    pub verdict_rows: Vec<Vec<String>>,
    pub k_rows: Vec<Vec<String>>,
    /// the distinct null sets drawn
    pub n_sets: usize,
    /// seconds of the plan (references, q, the observed rows) and of the draws
    pub plan_s: f64,
    pub draw_s: f64,
}

type RefKey = (usize, Option<String>);

/// `ph<P>|cell` -> `cell`: the k-of-n table counts a cell over the phases, so the phase prefix of the exporter's names is not part of its key.
pub fn strip_phase(s: &str) -> &str {
    match s.strip_prefix("ph").and_then(|r| r.split_once('|')) {
        Some((p, rest)) if !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) => rest,
        _ => s,
    }
}

/// A job after the plan: the observed row, q, the null sets of its modes (an index into the queue's tasks, `None` where q is NaN).
struct Planned {
    job: usize,
    excl_name: String,
    q: f64,
    obs: [f64; 8],
    modes: Vec<(Mode, Option<usize>)>,
}

enum Item {
    /// a share-guard job with no null: its row only
    Skip(Vec<String>),
    Run(Planned),
}

/// A job with its cells resolved: the observed cell, the reference, the excluded coin, the cell whose fill count sets the share q.
struct Resolved {
    job: usize,
    d_i: usize,
    r_i: usize,
    q_i: usize,
    excl: Option<String>,
}

/// The nulls of a list of jobs in four stages, each parallel where it can be: (1) resolve the cells and the guard (serial, counts only); (2) build every distinct reference and the observed row of every distinct observed cell (parallel); (3) q, the null sets (serial, cheap); (4) the draws over one flat queue of (set, chunk) items and the sorted columns of every set (parallel); then the rows in the order of the jobs.
pub fn run_jobs(
    run: &Run,
    jobs: &[JobSpec],
    ndraw: usize,
    seed: u32,
    threads: usize,
) -> Result<NullOut> {
    let t0 = Instant::now();
    let nfills = |i: usize| run.fills.get(i).map_or(0, Vec::len);
    let mut worst: HashMap<usize, Option<String>> = HashMap::new();
    let mut out = NullOut {
        null_rows: Vec::new(),
        verdict_rows: Vec::new(),
        k_rows: Vec::new(),
        n_sets: 0,
        plan_s: 0.0,
        draw_s: 0.0,
    };
    // 1. resolve
    let mut items: Vec<Option<Item>> = Vec::with_capacity(jobs.len());
    let mut res: Vec<Resolved> = Vec::new();
    for (ji, j) in jobs.iter().enumerate() {
        let d_i = run.cell_index(&j.cell)?;
        let r_i = run.cell_index(&j.reference)?;
        let excl: Option<String> = match j.excl.as_str() {
            "-" => None,
            "@worst" => worst
                .entry(r_i)
                .or_insert_with(|| {
                    run.fills
                        .get(r_i)
                        .and_then(|f| worst_coin(f, &run.coins, run.month))
                })
                .clone(),
            s => Some(s.to_string()),
        };
        let q_i = if j.qcell == "-" {
            d_i
        } else {
            run.cell_index(&j.qcell)?
        };
        let (n_q, n_r) = (nfills(q_i), nfills(r_i));
        let q = 1.0 - f64_from_usize(n_q) / f64_from_usize(n_r.max(1));
        if j.qkind == "share-guard" && (q <= 1e-12 || n_q == 0) {
            items.push(Some(Item::Skip(vec![
                j.phase.clone(),
                j.cell.clone(),
                j.reference.clone(),
                "-".into(),
                j.qkind.clone(),
                "none".into(),
                ff(q),
                "no null (no fewer fills than the reference)".into(),
                "NaN".into(),
                "NaN".into(),
                "NaN".into(),
                "NaN".into(),
                "NaN".into(),
            ])));
        } else {
            items.push(None);
            res.push(Resolved {
                job: ji,
                d_i,
                r_i,
                q_i,
                excl,
            });
        }
    }
    // 2. the references (every distinct (cell, excluded coin) of a reference or an observed cell) and the observed rows, in parallel
    let mut keys: Vec<RefKey> = Vec::new();
    let mut key_ix: HashMap<RefKey, usize> = HashMap::new();
    for r in &res {
        for c in [r.r_i, r.d_i] {
            let k = (c, r.excl.clone());
            if !key_ix.contains_key(&k) {
                key_ix.insert(k.clone(), keys.len());
                keys.push(k);
            }
        }
    }
    let observed: std::collections::HashSet<usize> = res
        .iter()
        .filter_map(|r| key_ix.get(&(r.d_i, r.excl.clone())).copied())
        .collect();
    let built: Vec<std::result::Result<(Ref, Option<[f64; 8]>), String>> =
        par_map(keys.len(), threads, |ki| {
            let Some((cell, excl)) = keys.get(ki) else {
                return Err(format!("no key {ki}"));
            };
            let Some(cf) = run.fills.get(*cell).filter(|f| !f.is_empty()) else {
                return Err(format!(
                    "cell {:?} has no fills in the month",
                    run.cells.get(*cell).map_or("?", String::as_str)
                ));
            };
            let mut r = Ref::new(cf, &run.coins)?;
            r.set_excl(excl.as_deref());
            let obs = observed.contains(&ki).then(|| {
                r.stat(
                    &super::nullstat::all_kept(cf.len()),
                    &mut Default::default(),
                )
            });
            Ok((r, obs))
        });
    let mut refs: Vec<(Ref, Option<[f64; 8]>)> = Vec::with_capacity(built.len());
    for b in built {
        refs.push(b.map_err(|e| anyhow::anyhow!(e))?);
    }
    // 3. q and the distinct null sets (a set = reference x excluded coin x q x mode; the cells of a base-phase share one share-null)
    let mut set_ix: HashMap<(usize, u64, Mode), usize> = HashMap::new();
    let mut sets: Vec<(usize, f64, Mode)> = Vec::new();
    for r in &res {
        let j = jobs
            .get(r.job)
            .ok_or_else(|| anyhow::anyhow!("job {} is not in the list", r.job))?;
        let r_ref = *key_ix
            .get(&(r.r_i, r.excl.clone()))
            .ok_or_else(|| anyhow::anyhow!("job {} has no reference", r.job))?;
        let obs = key_ix
            .get(&(r.d_i, r.excl.clone()))
            .and_then(|&k| refs.get(k))
            .and_then(|x| x.1)
            .ok_or_else(|| anyhow::anyhow!("job {} has no observed row", r.job))?;
        let (n_q, n_r) = (nfills(r.q_i), nfills(r.r_i));
        let mut q = 1.0 - f64_from_usize(n_q) / f64_from_usize(n_r.max(1));
        if j.qkind == "money" {
            let m_ref: Vec<f64> = run
                .fills
                .get(r.r_i)
                .map_or(&[][..], Vec::as_slice)
                .iter()
                .filter(|f| run.coins.sym.get(f.coin as usize) != r.excl.as_ref())
                .map(|f| POS * f.net)
                .collect();
            let money_ref = np_sum(&m_ref) / 1e4;
            q = if money_ref > 0.0 {
                (1.0 - obs[J_MONEY] / money_ref).clamp(0.0, 1.0)
            } else {
                f64::NAN
            };
        }
        let mut modes = Vec::with_capacity(j.modes.len());
        for &mode in &j.modes {
            if q.is_nan() {
                modes.push((mode, None));
                continue;
            }
            let ix = *set_ix.entry((r_ref, q.to_bits(), mode)).or_insert_with(|| {
                sets.push((r_ref, q, mode));
                sets.len() - 1
            });
            modes.push((mode, Some(ix)));
        }
        if let Some(slot) = items.get_mut(r.job) {
            *slot = Some(Item::Run(Planned {
                job: r.job,
                excl_name: r.excl.clone().unwrap_or_else(|| "-".to_string()),
                q,
                obs,
                modes,
            }));
        }
    }
    let items: Vec<Item> = items
        .into_iter()
        .map(|i| i.ok_or_else(|| anyhow::anyhow!("a job was not planned")))
        .collect::<Result<_>>()?;
    out.plan_s = t0.elapsed().as_secs_f64();
    // 4. the draws: one flat queue over (null set, draw chunk), the references resident; then each set's columns sorted once
    let t1 = Instant::now();
    let tasks: Vec<DrawTask> = sets
        .iter()
        .map(|&(rk, q, mode)| {
            refs.get(rk)
                .map(|x| DrawTask { r: &x.0, q, mode })
                .ok_or_else(|| anyhow::anyhow!("no reference {rk}"))
        })
        .collect::<Result<_>>()?;
    let draws = null_draws_queue(&tasks, ndraw, seed, threads, CHUNK);
    let sorted: Vec<SortedSet> = par_map(draws.len(), threads, |i| {
        SortedSet::new(draws.get(i).map_or(&[][..], Vec::as_slice))
    });
    out.n_sets = sets.len();
    out.draw_s = t1.elapsed().as_secs_f64();
    // 3. the rows, in the order of the jobs
    // (cell, ref, excl spec, qkind, mode) -> the number of phases and the sum of each flag
    let mut kacc: Vec<KAcc> = Vec::new();
    for it in &items {
        let pl = match it {
            Item::Skip(row) => {
                out.null_rows.push(row.clone());
                continue;
            }
            Item::Run(p) => p,
        };
        let j = jobs
            .get(pl.job)
            .ok_or_else(|| anyhow::anyhow!("job {} is not in the list", pl.job))?;
        let (q, obs, excl_name) = (pl.q, &pl.obs, &pl.excl_name);
        for &(mode, ix) in &pl.modes {
            let ns: Vec<NullStat> = match ix {
                None => (0..8)
                    .map(|_| NullStat {
                        obs: f64::NAN,
                        p5: f64::NAN,
                        p50: f64::NAN,
                        p95: f64::NAN,
                        share: f64::NAN,
                    })
                    .collect(),
                Some(ix) => sorted
                    .get(ix)
                    .ok_or_else(|| anyhow::anyhow!("no null set {ix}"))?
                    .summarise(obs),
            };
            for ((&stat, &ob), s) in STAT.iter().zip(obs.iter()).zip(&ns) {
                out.null_rows.push(vec![
                    j.phase.clone(),
                    j.cell.clone(),
                    j.reference.clone(),
                    excl_name.clone(),
                    j.qkind.clone(),
                    mode.name().into(),
                    ff(q),
                    stat.into(),
                    ff(if q.is_nan() { ob } else { s.obs }),
                    ff(s.p5),
                    ff(s.p50),
                    ff(s.p95),
                    ff(s.share),
                ]);
            }
            let fl = flags(&ns);
            let b = |x: bool| u8::from(x).to_string();
            out.verdict_rows.push(vec![
                j.phase.clone(),
                j.cell.clone(),
                j.reference.clone(),
                excl_name.clone(),
                j.qkind.clone(),
                mode.name().into(),
                ff(q),
                b(fl.low_i),
                b(fl.low_ii),
                b(fl.lower),
                b(fl.lower_tol),
                b(fl.low_dd),
                b(fl.eps_above_p95),
                b(fl.money_below_p5),
                b(fl.money_above_p95),
                b(fl.book_below_p5),
            ]);
            let kk = (
                strip_phase(&j.cell).to_string(),
                strip_phase(&j.reference).to_string(),
                j.excl.clone(),
                j.qkind.clone(),
                mode.name(),
            );
            let add = [
                fl.lower,
                fl.lower_tol,
                fl.low_i,
                fl.low_ii,
                fl.low_dd,
                fl.eps_above_p95,
                fl.money_below_p5,
                fl.money_above_p95,
            ]
            .map(usize::from);
            match kacc.iter_mut().find(|e| e.key == kk) {
                Some(e) => {
                    e.n += 1;
                    for (a, v) in e.s.iter_mut().zip(add) {
                        *a += v;
                    }
                }
                None => kacc.push(KAcc {
                    key: kk,
                    n: 1,
                    s: add,
                }),
            }
        }
    }
    // the k-of-n table: the number of phases where the cell is below the null
    for e in &kacc {
        let mut row = vec![
            e.key.0.clone(),
            e.key.1.clone(),
            e.key.2.clone(),
            e.key.3.clone(),
            e.key.4.to_string(),
            e.n.to_string(),
        ];
        row.extend(e.s.iter().map(usize::to_string));
        out.k_rows.push(row);
    }
    Ok(out)
}

struct KAcc {
    key: (String, String, String, String, &'static str),
    n: usize,
    s: [usize; 8],
}

pub fn write_null_out(o: &NullOut, out: &Path) -> Result<()> {
    std::fs::create_dir_all(out)?;
    write_tsv(&out.join("null.tsv"), &NULL_HEAD, &o.null_rows)?;
    write_tsv(&out.join("verdict.tsv"), &VERDICT_HEAD, &o.verdict_rows)?;
    write_tsv(&out.join("verdict-k.tsv"), &K_HEAD, &o.k_rows)?;
    Ok(())
}
