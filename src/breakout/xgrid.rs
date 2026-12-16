//! TK-1108 (`breakout xgrid`): the grid engine — hundreds of millions of exit × portfolio variants of one entry config in one run.
//!
//! The entry config (which signals exist, where each lot fills) is built once per window by the engine itself into a per-signal table (`P42_XTABLE=<dir> breakout tick …`,
//! `table.rs`, format `kb/task/TK-1108/format.md`); a variant is then the exit keys and the portfolio keys. `kernel.rs` is the engine's position state machine on the
//! compressed tape of a lot, `walk.rs` the engine's portfolio book and the per-variant metrics, `spec.rs` the variant source (a cartesian spec or engine cell lines), `eval.rs` the
//! threaded driver. The old `breakout grid` (TK-790, the entry grid §13.84) keeps its name; this is the second grid, so the command is `xgrid`.
//! Every figure the tool prints is «seen, not pre-registered»: the grid is a tool, not a verdict.

pub mod batch;
pub mod blk;
pub mod cube;
pub mod eval;
pub mod gt;
pub mod index;
pub mod kernel;
pub mod mask;
pub mod nullrun;
pub mod out;
mod parwrite;
pub mod pgrid;
pub mod plug;
pub mod select;
pub mod signull;
pub mod spec;
pub mod table;
pub mod walk;
pub mod xcols;
pub mod xselect;

#[cfg(test)]
mod blk_tests;
#[cfg(test)]
mod tests;

use crate::breakout::params::{parse_variant_on, Params};
use crate::breakout::tick_cli::base_of;
use anyhow::{bail, Context, Result};
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

pub struct XOpts {
    pub tables: Vec<PathBuf>,
    pub graph: Option<PathBuf>,
    pub entry: String,
    /// TK-1112: the entry lines of a batch (one per config); the spec's `en` axis picks among them (instead of `entry`, which is then empty).
    pub entries: Option<PathBuf>,
    pub spec: Option<PathBuf>,
    pub variants: Option<PathBuf>,
    pub out: PathBuf,
    pub threads: usize,
    pub topk: usize,
    pub fc: bool,
    pub rank: String,
    pub dump: bool,
    pub check: bool,
    pub parity: bool,
    pub verify_boxes: usize,
    pub rung: u8,
    pub eblock: usize,
    pub xe_cols: Option<String>,
    /// TK-1112 part D: draws of the null built into the run (0 — off), its seed, the training months of its folds and the most distinct rows of the panel it keeps in memory.
    pub null_draws: u32,
    pub null_seed: u64,
    pub null_min_train: usize,
    pub null_max_rows: u64,
    /// TK-1112 part D: count the distinct result vectors even when the null is off (the evaluator hashes every emitted box then; with the null on it does it anyway).
    pub count_distinct: bool,
    /// TK-1112 part D: the critic's null on the mask and rule axes (`signull.rs`), `draws` 0 — off.
    pub signal_null: signull::Cfg,
}

/// Which table of a directory a run walks: the one config named by `--entry` (a single table, or a config of a batch cut out as its view), or the superset of a batch with the rows of each entry
/// config of `--entries` as a mask (TK-1112).
#[derive(Clone, Copy)]
enum Pick<'a> {
    One(&'a str),
    Masked(&'a [mask::Entry]),
}

type Slot = Result<(
    table::Table,
    kernel::RuleTab,
    Vec<Vec<u32>>,
    Vec<Vec<u64>>,
    Vec<walk::WtCol>,
)>;

/// One window directory: its table, its rule columns (beside the table, `breakout xcols` run on it; for a masked batch beside its superset, in `super/`) and the entry masks.
fn read_window(dir: &std::path::Path, pick: Pick, wts: &[String]) -> Slot {
    let (t, mut masks, xdir) = match pick {
        Pick::One(id) => (batch::read_table(dir, id)?, Vec::new(), dir.to_path_buf()),
        Pick::Masked(es) => {
            let (t, m) = mask::read_masked(dir, es)?;
            (t, m, dir.join("super"))
        }
    };
    // the columns beside the table — the native file of `breakout xcols` and the imported parts (`xcols.<tag>.json`, `plug.rs`), merged by name — when there are any
    let x = if !xcols::part_stems(&xdir)?.is_empty() {
        let x = xcols::Xcols::read(&xdir)?;
        x.check_rows(&t.sigs, &t.meta.syms)?;
        Some(x)
    } else {
        None
    };
    // the `from=` entries: the filter of their line on a value column of these columns (TK-1112)
    let mut filt = Vec::new();
    if let Pick::Masked(es) = pick {
        let vt = x.as_ref().map(plug::ValTab::from_xcols);
        filt = mask::derive_lists(&mut masks, es, vt.as_ref(), &xdir)?;
    }
    let rt = x
        .as_ref()
        .map_or_else(kernel::RuleTab::default, kernel::RuleTab::from_xcols);
    // the stake weight columns of the `wt` axis (TK-1114 part S), one weight per row of the table
    let wcols = wts
        .iter()
        .map(|n| plug::weight_col(x.as_ref(), n, t.sigs.len(), &t.meta.window))
        .collect::<Result<Vec<_>>>()?;
    Ok((t, rt, masks, filt, wcols))
}

/// Tables of the windows, chronological by the first owned day.
fn load_views(
    dirs: &[PathBuf],
    threads: usize,
    pick: Pick,
    wts: &[String],
) -> Result<Vec<walk::View>> {
    // tables are read (and indexed) in parallel, `threads` at a time
    let next = std::sync::atomic::AtomicUsize::new(0);
    let slots: Vec<std::sync::Mutex<Option<Slot>>> =
        dirs.iter().map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|sc| {
        for _ in 0..threads.max(1).min(dirs.len().max(1)) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= dirs.len() {
                    break;
                }
                let r = read_window(&dirs[i], pick, wts);
                if let Ok(mut g) = slots[i].lock() {
                    *g = Some(r);
                }
            });
        }
    });
    let mut tbs = Vec::new();
    for s in slots {
        match s.into_inner().ok().flatten() {
            Some(Ok(t)) => tbs.push(t),
            Some(Err(e)) => return Err(e),
            None => bail!("a table was not read"),
        }
    }
    tbs.sort_by(|a, b| a.0.meta.own_lo.cmp(&b.0.meta.own_lo));
    let views: Vec<walk::View> = tbs
        .into_iter()
        .map(|(t, rt, masks, filt, wcols)| {
            let mut v = walk::View::new(t);
            v.rules = rt;
            v.masks = masks;
            v.filt = filt;
            v.wts = wcols;
            v
        })
        .collect();
    if let Some(v0) = views.first() {
        if let Some(v) = views.iter().find(|v| v.rules.names != v0.rules.names) {
            bail!(
                "the rule columns of window {} differ from those of {}",
                v.name,
                v0.name
            );
        }
    }
    Ok(views)
}

/// The engine's external-exit file (`P42_XE`, TK-951): per named rule column (cell = its place in the list, from 1) and per signal that has a lot and a fire, the signal and the fire moment in epoch ms.
fn write_xe(views: &[walk::View], cols: &str, out: &std::path::Path) -> Result<()> {
    use std::fmt::Write as _;
    let names: Vec<&str> = cols
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let mut text = String::from("cell,sym,sig_ms,t_ms\n");
    // windows overlap by their warm-up days: one row per (cell, coin, signal), the engine refuses a repeat
    let mut seen = std::collections::HashSet::new();
    for v in views {
        for (k, n) in names.iter().enumerate() {
            let Some(ci) = v.rules.names.iter().position(|x| x == n) else {
                bail!("xe-cols: `{n}` is not a fire column of window {}", v.name);
            };
            for (i, sg) in v.tb.sigs.iter().enumerate() {
                let Some(r) = v.rules.at(Some(ci), i) else {
                    continue;
                };
                if sg.lot_lo == u32::MAX {
                    continue;
                }
                let sym =
                    v.tb.meta
                        .syms
                        .get(usize::from(sg.sym))
                        .map_or("", String::as_str);
                if !seen.insert((k, sym.to_string(), sg.sig_ms + v.t0)) {
                    continue;
                }
                let _ = writeln!(
                    text,
                    "{},{sym},{},{}",
                    k + 1,
                    sg.sig_ms + v.t0,
                    r.fire_ms + v.t0
                );
            }
        }
    }
    fs::write(out.join("xe.csv"), text)?;
    eprintln!(
        "xgrid: {} rule columns written to {}/xe.csv",
        names.len(),
        out.display()
    );
    Ok(())
}

pub fn run(o: XOpts) -> Result<()> {
    let t0 = Instant::now();
    let base0 = base_of(o.graph.as_deref())?;
    // a directory with `xbatch.json` is a batch of entry configs (part B): the table of the config named by the first token of `--entry`, or — with `--entries` — its superset table with
    // the rows of every entry config as a mask (the spec's `en` axis walks them in one run, TK-1112); any other directory is a single table
    let entries: Vec<mask::Entry> = match &o.entries {
        Some(f) => {
            if !o.entry.trim().is_empty() {
                bail!("xgrid: --entry and --entries are two ways to name the entry config(s): give one");
            }
            mask::parse_entries(
                &fs::read_to_string(f).with_context(|| f.display().to_string())?,
                &base0,
            )
            .with_context(|| format!("--entries {}", f.display()))?
        }
        None => Vec::new(),
    };
    let entry_id = o.entry.split_whitespace().next().unwrap_or("");
    let pick = if entries.is_empty() {
        Pick::One(entry_id)
    } else {
        Pick::Masked(&entries)
    };
    // the weight columns of the spec's `wt` axis (or the cells' `wt=`), read with the tables (TK-1114 part S)
    let wnames = match (&o.spec, &o.variants) {
        (Some(p), None) => spec::weight_names_in(
            &fs::read_to_string(p).with_context(|| p.display().to_string())?,
            true,
        )?,
        (None, Some(p)) => spec::weight_names_in(
            &fs::read_to_string(p).with_context(|| p.display().to_string())?,
            false,
        )?,
        _ => Vec::new(),
    };
    let mut views = load_views(&o.tables, o.threads, pick, &wnames)?;
    if views.is_empty() {
        bail!("xgrid: no tables");
    }
    let m0 = &views[0].tb.meta;
    let load_s = t0.elapsed().as_secs_f64();
    let base = if entries.is_empty() {
        parse_variant_on(&o.entry, &base0)
            .with_context(|| format!("--entry `{}`", o.entry))?
            .1
    } else {
        entries[0].p.clone()
    };
    let want = format!("{base:?}");
    for v in &views {
        if v.tb.meta.params_debug != want {
            bail!(
                "table {} was built for another entry config than --entry (graph / keys differ); rebuild or pass the line the table was built with",
                v.name
            );
        }
    }
    let side = if m0.side == "short" { -1 } else { 1 };
    let lat_ms = m0.lat_ms;
    fs::create_dir_all(&o.out)?;
    if o.check {
        return check(&views, &base, side, lat_ms);
    }
    if let Some(cols) = &o.xe_cols {
        return write_xe(&views, cols, &o.out);
    }
    let text_of = |p: &PathBuf| fs::read_to_string(p).with_context(|| p.display().to_string());
    let src = match (&o.spec, &o.variants) {
        (Some(s), None) => spec::Source::from_spec(
            &base,
            spec::parse_spec(&text_of(s)?)?,
            side,
            lat_ms,
            &views[0].rules.names,
            &entries,
        )?,
        (None, Some(v)) => spec::Source::from_lines(
            &base,
            &text_of(v)?,
            side,
            lat_ms,
            &views[0].rules.names,
            &entries,
        )?,
        _ => bail!("xgrid: exactly one of --spec / --variants"),
    };
    check_path_run(&src.path_rules_used(), o.fc, o.parity)?;
    if o.parity {
        let spec::Source::List {
            names,
            exits,
            ports,
        } = &src
        else {
            bail!("--parity needs --variants");
        };
        for v in &views {
            let dir = o.out.join(&v.name);
            fs::create_dir_all(&dir)?;
            for ((n, e), p) in names.iter().zip(exits).zip(ports) {
                fs::write(
                    dir.join(format!("{n}.csv")),
                    eval::trace_csv(v, e, p, (eval::kernel_of(o.rung), o.rung)),
                )?;
            }
        }
        eprintln!(
            "xgrid parity: {} windows × {} cells written to {}",
            views.len(),
            names.len(),
            o.out.display()
        );
        return Ok(());
    }
    let rank = eval::Rank::parse(&o.rank).context("--rank sum16 | worst | robust")?;
    let eo = eval::EvalOpts {
        threads: o.threads,
        topk: o.topk,
        fc: o.fc,
        rank,
        dump: o.dump.then(|| o.out.join("dump")),
        side,
        lat_ms,
        verify: o.verify_boxes,
        rung: o.rung,
        eblock: o.eblock,
        panel_rows: (o.null_draws > 0).then_some(o.null_max_rows),
        distinct_cap: (o.null_draws > 0 || o.count_distinct).then_some(o.null_max_rows),
    };
    let sigs: usize = views.iter().map(|v| v.tb.sigs.len()).sum();
    let (nl, nt, nh): (usize, usize, usize) = views.iter().fold((0, 0, 0), |a, v| {
        (
            a.0 + v.tb.lots.iter().filter(|l| l.present != 0).count(),
            a.1 + v.tb.ticks.len(),
            a.2 + v.tb.idx.iter().map(|i| i.hd.len()).sum::<usize>(),
        )
    });
    eprintln!("xgrid: tables hold {nl} lots, {nt} stored ticks, {nh} segment heads");
    eprintln!(
        "xgrid: {} windows, {} signals, {} exit configs, {} variants as written, {} threads (tables read in {:.2} s)",
        views.len(),
        sigs,
        src.e_count(),
        src.total(),
        o.threads,
        load_s
    );
    let res = eval::run(&views, &src, &eo)?;
    eval::write_top(&o.out, &src, &res, rank)?;
    let rate = res.variants as f64 / res.wall_s.max(1e-9);
    let mut js = serde_json::json!({
        "variants": res.variants,
        "walks": res.walks,
        "distinct_result_vectors": res.collected.as_ref().and_then(|c| c.distinct),
        "invalid_variants": res.invalid,
        "box_cells_rewalked": res.box_checked,
        "box_cells_different": res.box_bad,
        "variants_with_unresolved_lot": res.unres_variants,
        "signal_evals": res.sig_evals,
        "fast_lots": res.fast_lots,
        "fell_back_lots": res.fell_lots,
        "memo_lookups": res.memo.0,
        "memo_misses": res.memo.1,
        "result_cache_hits": res.res_hits,
        "fingerprints_salted": res.fp_salted,
        "fell_back_why_rule_degenerate": res.fell_why,
        "rule_lots_own_exit_first": res.rule_lots[0],
        "rule_lots_rule_exit_tables": res.rule_lots[1],
        "rule_lots_rung7_path": res.rule_lots[2],
        "wall_s": res.wall_s,
        "group_tables_s": res.gt_s,
        "group_tables_phase_s": res.gt_phase_s,
        "thread_timeline_s": res.timeline,
        "cpu_s": res.cpu_s,
        "exit_configs_per_s": src.e_count() as f64 / res.wall_s.max(1e-9),
        "rung": o.rung,
        "variants_per_s": rate,
        "threads": res.threads,
        "windows": views.len(),
        "signals": sigs,
        "rank": o.rank,
        "fc": o.fc,
        "entry_configs": entries.len(),
        // what `xselect` needs to name a variant of this run (TK-1110 G0)
        "entry": o.entry,
        "entries_file": o.entries.as_ref().map(|p| p.display().to_string()),
        "spec": o.spec.as_ref().map(|p| p.display().to_string()),
        "cells_file": o.variants.as_ref().map(|p| p.display().to_string()),
        "graph": o.graph.as_ref().map(|p| p.display().to_string()),
        "side": side,
        "lat_ms": lat_ms,
    });
    // rung 12: the result table of the run (reads, writes, and with `XGRID_VERIFY_RES` the outcomes found different on recomputation)
    js["result_table_hits"] = serde_json::json!(res.shared[0]);
    js["result_table_writes"] = serde_json::json!(res.shared[1]);
    js["result_table_differences"] = serde_json::json!(res.shared[2]);
    // the trial counter of the plug-in interface: one ledger line per run (`plug::ledger_line`), kept in run.json and appended to `ledger.jsonl` beside the run output (`P42_XLEDGER` overrides the path)
    let spec_file = o.spec.as_ref().or(o.variants.as_ref());
    let spec_text = spec_file.map_or(String::new(), |p| fs::read_to_string(p).unwrap_or_default());
    let mut used = plug::used_rules(&src, &views[0].rules.names);
    used.extend(mask::used_columns(&entries));
    used.extend(plug::used_path_rules(&src));
    used.extend(
        wnames
            .iter()
            .filter(|n| n.as_str() != spec::WEIGHT_TWO)
            .cloned(),
    );
    used.sort();
    used.dedup();
    // the columns of a masked run lie beside the superset of its batch
    let mut infos = if used.is_empty() {
        Vec::new()
    } else if entries.is_empty() {
        plug::col_infos(&o.tables[0]).unwrap_or_default()
    } else {
        plug::col_infos(&o.tables[0].join("super")).unwrap_or_default()
    };
    infos.extend(plug::path_infos());
    let entry_text = match &o.entries {
        Some(f) => format!("entries:{}", f.display()),
        None => o.entry.clone(),
    };
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let ledger = plug::ledger_line(
        &spec_file.map_or(String::new(), |p| p.display().to_string()),
        &spec_text,
        &entry_text,
        views.len(),
        sigs,
        src.total(),
        res.variants,
        res.walks,
        res.collected.as_ref().and_then(|c| c.distinct),
        &used,
        &infos,
        ts,
    );
    // the counter is not optional (record §F8): the default file is `ledger.jsonl` beside the run output, `P42_XLEDGER` overrides the path (one file for many runs)
    let ledger_path = plug::ledger_path(&o.out, std::env::var_os("P42_XLEDGER"));
    plug::append_ledger(&ledger_path, &ledger)?;
    let mut nb = sweep_null_block(
        &o,
        &views,
        (&base, &entries),
        &src,
        (&eo, &res),
        &entry_text,
    )?;
    // N of the null is the trial counter of the ledger line (part A): the cells as written, the cells evaluated, the walks, the distinct result vectors
    if let Some(m) = nb.as_object_mut() {
        m.insert(
            "N".to_string(),
            serde_json::json!({
                "cells_written": ledger["cells_written"],
                "cells": ledger["cells"],
                "walks": ledger["walks"],
                "distinct_result_vectors": ledger["distinct_result_vectors"],
                "from": "the ledger line of this run (plug::ledger_line)",
            }),
        );
    }
    js["ledger"] = ledger;
    js["weights"] = weights_block(&views, &wnames);
    js["null"] = nb;
    let mut snj = signal_null_block(&o, &mut views, &src, &entries, (&eo, &res))?;
    // the p values of the judged cells are those of rows picked out of N trials: N of the ledger stands beside them (the correction for the pick is the sign-flip null's `best_row`)
    if let Some(m) = snj.as_object_mut() {
        m.insert(
            "N".to_string(),
            serde_json::json!({"cells": js["ledger"]["cells"], "walks": js["ledger"]["walks"], "from": "the ledger line of this run"}),
        );
    }
    js["signal_null"] = snj;
    js["ledger_file"] = serde_json::json!(ledger_path.display().to_string());
    fs::write(o.out.join("rules.txt"), views[0].rules.names.join("\n"))?;
    fs::write(o.out.join("run.json"), serde_json::to_vec_pretty(&js)?)?;
    eprintln!(
        "xgrid: {} variants in {:.3} s = {:.3e} variants/s on {} threads ({} portfolio walks = {:.3e} walks/s; cpu {:.2} s = {:.3e} s per exit config; {} exit configs); invalid {}, with an unresolved lot {}; top {} written",
        res.variants,
        res.wall_s,
        rate,
        res.threads,
        res.walks,
        res.walks as f64 / res.wall_s.max(1e-9),
        res.cpu_s,
        res.cpu_s / src.e_count().max(1) as f64,
        src.e_count(),
        res.invalid,
        res.unres_variants,
        res.top.len()
    );
    if o.verify_boxes > 0 {
        eprintln!(
            "xgrid verify: {} cells re-walked one by one inside {} boxes, {} different",
            res.box_checked, res.walks, res.box_bad
        );
        if res.box_bad > 0 {
            bail!("{} cells differ from their box", res.box_bad);
        }
    }
    Ok(())
}

/// What a run's stake weights were (TK-1114 part S): per weight column the rows without a value (weight 0), the largest weight and whether it is above the cap of 1 (leverage — only the parity
/// control `two`), over all windows.
fn weights_block(views: &[walk::View], names: &[String]) -> serde_json::Value {
    let cols: Vec<serde_json::Value> = names
        .iter()
        .enumerate()
        .map(|(k, n)| {
            let (mut unknown, mut max_q, mut rows) = (0u64, 0u32, 0u64);
            for v in views {
                if let Some(c) = v.wts.get(k) {
                    unknown += u64::from(c.unknown);
                    max_q = max_q.max(c.max_q);
                    rows += c.q.len() as u64;
                }
            }
            serde_json::json!({
                "name": n,
                "rows": rows,
                "rows_without_value_weight_0": unknown,
                "max_weight": f64::from(max_q) / f64::from(walk::WT_ONE),
                "above_cap_leverage": max_q > walk::WT_ONE,
            })
        })
        .collect();
    serde_json::json!({
        "columns": cols,
        "note": "stake = the engine's 500 $ times the weight; the money of a cell is the engine trade times its weight, the counts are the engine trades' (a weight changes no decision of the book); no engine run at another stake",
    })
}

/// The rules on past trades (TK-1114 part P) read the first-come pass: the run needs `--fc` (the portfolio model of the sweeps), and `--parity` writes the book's trade list, which a rule does not
/// change (the pass acts after it) — a rule the run would silently not apply is refused.
fn check_path_run(rules: &[&str], fc: bool, parity: bool) -> Result<()> {
    if !rules.is_empty() && (!fc || parity) {
        bail!(
            "rules on past trades ({}) read the first-come pass: run with --fc and without --parity (the parity trace is the book's trade list, the rule acts after it)",
            rules.join(", ")
        );
    }
    Ok(())
}

/// The null built into the sweep (`nullrun.rs`): the base cell is walked once more on its own (the entry config as it is, the first config of a masked batch), the panel of the sweep is already in
/// memory (`EvalRes::collected`), the null redraws from it. A null that cannot be made is a line of `run.json` with its reason (`не посчитано`), never a failure of the sweep: its outputs are written.
fn sweep_null_block(
    o: &XOpts,
    views: &[walk::View],
    (base, entries): (&Params, &[mask::Entry]),
    src: &spec::Source,
    (eo, res): (&eval::EvalOpts, &eval::EvalRes),
    entry_text: &str,
) -> Result<serde_json::Value> {
    if o.null_draws == 0 {
        return Ok(serde_json::json!({"status": "off (--null-draws 0)"}));
    }
    let Some(rows) = res.collected.as_ref().and_then(|c| c.rows.as_ref()) else {
        return Ok(serde_json::json!({
            "status": format!("«не посчитано»: the threads' tables held more than --null-max-rows {} rows (a row two threads saw counts twice), the panel was not kept", o.null_max_rows)
        }));
    };
    let t = Instant::now();
    let made = (|| -> Result<(nullrun::SweepNull, String)> {
        let line = match entries.first() {
            Some(e) => format!("base en={}", e.id),
            None => "base".to_string(),
        };
        let bsrc = spec::Source::from_lines(
            base,
            &line,
            eo.side,
            eo.lat_ms,
            &views[0].rules.names,
            entries,
        )?;
        let beo = eval::EvalOpts {
            threads: 1,
            topk: 1,
            rank: eval::Rank::Sum16,
            dump: None,
            verify: 0,
            panel_rows: None,
            ..eo.clone()
        };
        let b = eval::run(views, &bsrc, &beo)?;
        let rec = b.top.first().context("the base cell has no score")?;
        let mut brow = [0i32; nullrun::MONTHS];
        for (d, &x) in brow.iter_mut().zip(&rec.net) {
            *d = nullrun::dump_net(x);
        }
        let mut cfg = nullrun::NullCfg::new(o.null_draws, o.null_seed, o.threads, eo.rank);
        cfg.min_train = o.null_min_train;
        Ok((nullrun::sweep_null(rows, &brow, &cfg)?, line))
    })();
    match made {
        Ok((sn, line)) => {
            let mut j = sn.to_json(rows, &format!("{entry_text} · {line}"));
            if let Some(id) = sn.best.real_row.and_then(|r| rows.id.get(r)) {
                j["best_row"]["real_best_row_describe"] = serde_json::json!(src.describe(*id));
            }
            j["wall_s"] = serde_json::json!(t.elapsed().as_secs_f64());
            j["distinct_rows_kept"] = serde_json::json!(rows.nets.len());
            let text = sn.text();
            fs::write(o.out.join("null.txt"), &text)?;
            eprint!("xgrid {text}");
            eprintln!(
                "xgrid: the null of {} draws took {:.2} s",
                o.null_draws,
                t.elapsed().as_secs_f64()
            );
            Ok(j)
        }
        Err(e) => {
            eprintln!("xgrid: the null was not made: {e:#}");
            Ok(serde_json::json!({"status": format!("«не посчитано»: {e:#}")}))
        }
    }
}

/// The critic's null on the mask and rule axes (`signull.rs`): the best applicable rows of the sweep against draws of the same count of signals per window and month. Never a failure of the sweep: a null that
/// cannot be made is a line of `run.json` with its reason; a self-check that fails is said loudly.
fn signal_null_block(
    o: &XOpts,
    views: &mut [walk::View],
    src: &spec::Source,
    entries: &[mask::Entry],
    (eo, res): (&eval::EvalOpts, &eval::EvalRes),
) -> Result<serde_json::Value> {
    let cfg = &o.signal_null;
    if cfg.draws == 0 {
        return Ok(serde_json::json!({"status": "off (--signal-null-draws 0)"}));
    }
    match signull::run(views, src, &res.top, entries, eo, cfg) {
        Ok(sn) => {
            let text = sn.text();
            fs::write(o.out.join("signal_null.txt"), &text)?;
            if let Some(p) = &sn.panel {
                fs::write(signull::panel_path(&o.out), serde_json::to_vec(p)?)?;
            }
            if let Some(t) = &sn.ident {
                fs::write(signull::ident_path(&o.out), t)?;
            }
            // TK-1117: the draws of every cell in draw order, the input of the family null
            if sn.applicable() {
                fs::write(
                    signull::draws_path(&o.out),
                    serde_json::to_vec(&sn.draws_json())?,
                )?;
            }
            eprint!("xgrid {text}");
            eprintln!(
                "xgrid: the signal-level null of {} draws took {:.2} s",
                cfg.draws, sn.wall_s
            );
            Ok(sn.to_json())
        }
        Err(e) => {
            eprintln!("xgrid: THE SIGNAL-LEVEL NULL FAILED: {e:#}");
            Ok(serde_json::json!({"status": format!("«не посчитано»: {e:#}")}))
        }
    }
}

/// Self-check: the table's base exit config must reproduce, per signal, the engine's own outcome stored in the table (`ref_net`, `ref_exit_ms`, `ref_kind`).
fn check(views: &[walk::View], base: &Params, side: i64, lat_ms: i64) -> Result<()> {
    let c = kernel::ExitC::new(&base.exit, side, lat_ms)?;
    let (mut n, mut bad, mut maxd) = (0usize, 0usize, 0f64);
    let mut shown = 0;
    let memo = kernel::Memo2::default();
    for v in views {
        for sg in &v.tb.sigs {
            if sg.lot_lo == u32::MAX || sg.ref_net.is_nan() {
                continue;
            }
            n += 1;
            for seg in [
                kernel::Kernel::Reference,
                kernel::Kernel::Segment,
                kernel::Kernel::Event,
                kernel::Kernel::Fast,
            ] {
                let o = kernel::sig_out(&c, &v.tb, sg, seg, None, &memo);
                let d = (o.net - sg.ref_net).abs();
                maxd = maxd.max(d);
                let kind_ok = o.kind == sg.ref_kind;
                if d > 1e-9 || o.exit_all != sg.ref_exit_ms || !kind_ok {
                    bad += 1;
                    if shown < 12 {
                        shown += 1;
                        eprintln!(
                            "MISMATCH {} ({seg:?} kernel) sig_ms {} sym {}: net {:.9} vs engine {:.9}; exit_ms {} vs {}; kind {} vs {}; unres {}",
                            v.name,
                            sg.sig_ms,
                            sg.sym,
                            o.net,
                            sg.ref_net,
                            o.exit_all,
                            sg.ref_exit_ms,
                            kernel::kind_name(o.kind),
                            kernel::kind_name(sg.ref_kind),
                            o.unres
                        );
                    }
                }
            }
        }
    }
    eprintln!("xgrid check: {n} signals × 4 kernels, {bad} mismatches, max |Δ net| {maxd:.3e}");
    if bad > 0 {
        bail!("{bad} of {n} signals differ from the engine");
    }
    Ok(())
}
