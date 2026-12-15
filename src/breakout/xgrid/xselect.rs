//! TK-1110 gate G0: the join of the evaluator's box dumps (`<run>/dump/dump-<w>.bin`, 112 bytes a box) to the
//! walk-forward panels of `select.rs`, and the reading of a sweep by the registered procedures (protocol
//! `P-TK1110-wide-sweep-1`, §10, §11 and the amendments A1 – A6).
//!
//! A panel file names the panels: `panel <NAME> line=<K0N|K5N|…> base=<run dir>:<variant id> runs=<run dir>[,<run dir>…]`.
//! The records of the runs are the rows (sorted by run and variant id, so the report does not depend on the thread
//! that wrote a box), the base cell is appended as the last row with one cell (`WfCfg::base_row`). Every run is
//! checked complete: the cells of its boxes add up to the `variants` of its `run.json`.
//!
//! TK-1114 part S-A: `stake=loss-per-stop` on a panel line reads every row at the stake that gives it the base cell's loss per stop (a sizing rule: a wide stop at a smaller stake). The scale of a
//! row is the base's loss per stop over its own, each as the dump holds it (the sum of the stop trades over their count, `Rec::sum[0] / n[0]`); all 17 month nets of the row scale by that one
//! number, the counts stay. It is arithmetic on the dump, not an engine run (the engine has no stake key); the default (`stake=engine`) is the engine's stake and the report is the same bytes.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{bail, ensure, Context, Result};
use sha2::{Digest, Sha256};

use super::eval::DUMP_BYTES;
use super::out::{fx64, FX_SCALE, NM};
use super::select::{
    fmt_fx, render, walk_forward, MemPanel, Panel, Report, Rule, WfCfg, Window, LEAD_NULL_FOLDS,
};
use super::spec::{parse_spec, Source};
use crate::breakout::params::parse_variant_on;
use crate::breakout::tick_cli::base_of;

/// One box of the dump: the first variant, the variants it stands for, the 17 month nets (fixed point), the counts and
/// sums of the stop / small / win classes and the unresolved lots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rec {
    pub id: u64,
    pub cells: u64,
    pub net: [i32; NM],
    pub n: [u32; 3],
    pub sum: [i64; 3],
    pub unres: u32,
}

fn bytes<const K: usize>(b: &[u8], o: usize) -> [u8; K] {
    let mut a = [0u8; K];
    if let Some(s) = b.get(o..o + K) {
        a.copy_from_slice(s);
    }
    a
}

/// A money value stored as `f32` by the dump (percent of the deposit), to the fixed point of `out` (1e-4 %).
fn fx_at(b: &[u8], o: usize) -> i64 {
    fx64(f64::from(f32::from_le_bytes(bytes(b, o))))
}

/// One 112-byte record of `dump_rec` (`eval.rs`).
pub fn decode_rec(b: &[u8]) -> Rec {
    let mut net = [0i32; NM];
    for (m, x) in net.iter_mut().enumerate() {
        *x = i32::try_from(fx_at(b, 16 + 4 * m)).unwrap_or(i32::MAX);
    }
    let u = |o: usize| u32::from_le_bytes(bytes(b, o));
    Rec {
        id: u64::from_le_bytes(bytes(b, 0)),
        cells: u64::from_le_bytes(bytes(b, 8)),
        net,
        n: [u(84), u(88), u(92)],
        sum: [fx_at(b, 96), fx_at(b, 100), fx_at(b, 104)],
        unres: u(108),
    }
}

/// All boxes of the dump files of a directory, sorted by variant id; the files are the threads' outputs, in any order.
pub fn read_dump_dir(dir: &Path) -> Result<Vec<Rec>> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .with_context(|| dir.display().to_string())?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("dump-") && n.ends_with(".bin"))
        })
        .collect();
    files.sort();
    let mut out = Vec::new();
    for f in files {
        let b = fs::read(&f).with_context(|| f.display().to_string())?;
        ensure!(
            b.len() % DUMP_BYTES == 0,
            "{}: {} bytes are not whole boxes of {DUMP_BYTES}",
            f.display(),
            b.len()
        );
        out.extend(b.chunks_exact(DUMP_BYTES).map(decode_rec));
    }
    out.sort_unstable_by_key(|r| r.id);
    Ok(out)
}

pub(super) struct Run {
    dir: PathBuf,
    recs: Vec<Rec>,
    variants: u64,
}

impl Run {
    pub(super) fn open(dir: &Path) -> Result<Run> {
        let recs = read_dump_dir(&dir.join("dump"))?;
        let js: serde_json::Value = serde_json::from_slice(
            &fs::read(dir.join("run.json"))
                .with_context(|| format!("{}/run.json", dir.display()))?,
        )?;
        let variants = js
            .get("variants")
            .and_then(serde_json::Value::as_u64)
            .context("run.json has no `variants`")?;
        let cells: u64 = recs.iter().map(|r| r.cells).sum();
        ensure!(
            cells == variants,
            "{}: the boxes of the dump stand for {cells} variants, run.json says {variants}: the join is incomplete",
            dir.display()
        );
        Ok(Run {
            dir: dir.to_path_buf(),
            recs,
            variants,
        })
    }

    /// Directory name of the run (the paths of two builds' runs differ, the names do not).
    fn name(&self) -> &str {
        self.dir.file_name().and_then(|n| n.to_str()).unwrap_or("?")
    }

    /// sha256 over the boxes in id order (the dump files' own order is the threads' and is not part of it).
    fn digest(&self) -> String {
        let mut h = Sha256::new();
        for r in &self.recs {
            h.update(r.id.to_le_bytes());
            h.update(r.cells.to_le_bytes());
            for x in r.net {
                h.update(x.to_le_bytes());
            }
            for x in r.n {
                h.update(x.to_le_bytes());
            }
            for x in r.sum {
                h.update(x.to_le_bytes());
            }
            h.update(r.unres.to_le_bytes());
        }
        h.finalize().iter().map(|b| format!("{b:02x}")).collect()
    }

    fn find(&self, id: u64) -> Option<&Rec> {
        self.recs
            .binary_search_by_key(&id, |r| r.id)
            .ok()
            .and_then(|i| self.recs.get(i))
    }

    /// The source of the run (to name a variant): the spec or cell file, the entry line and the rule columns it was run with.
    pub(super) fn source(&self) -> Result<Source> {
        let js: serde_json::Value = serde_json::from_slice(&fs::read(self.dir.join("run.json"))?)?;
        let s = |k: &str| {
            js.get(k)
                .and_then(serde_json::Value::as_str)
                .map(str::to_string)
        };
        let graph = s("graph").map(PathBuf::from);
        let side = js
            .get("side")
            .and_then(serde_json::Value::as_i64)
            .unwrap_or(-1);
        let lat = js
            .get("lat_ms")
            .and_then(serde_json::Value::as_i64)
            .unwrap_or(4);
        let names: Vec<String> = fs::read_to_string(self.dir.join("rules.txt"))
            .unwrap_or_default()
            .lines()
            .map(str::to_string)
            .collect();
        let base0 = base_of(graph.as_deref())?;
        // a masked run (`--entries`, TK-1112) has no single entry line: its entry configs are the lines of `entries_file` and its variant ids carry the `en` axis (the id of the entry config); the
        // file must be the one the run read, its line count is `entry_configs` of run.json
        let entries = match s("entries_file") {
            Some(f) => {
                let es = super::mask::parse_entries(
                    &fs::read_to_string(&f).with_context(|| format!("entries file {f}"))?,
                    &base0,
                )?;
                let want = js.get("entry_configs").and_then(serde_json::Value::as_u64);
                ensure!(
                    want == Some(es.len() as u64),
                    "{f} holds {} entry configs, the run read {want:?}: the ids of its variants would name other configs",
                    es.len()
                );
                es
            }
            None => Vec::new(),
        };
        let base = match entries.first() {
            Some(e) => e.p.clone(),
            None => {
                let entry = s("entry")
                    .filter(|e| !e.trim().is_empty())
                    .context("run.json has neither an `entry` nor an `entries_file`")?;
                parse_variant_on(&entry, &base0)?.1
            }
        };
        if let Some(p) = s("spec") {
            Source::from_spec(
                &base,
                parse_spec(&fs::read_to_string(&p)?)?,
                side,
                lat,
                &names,
                &entries,
            )
        } else if let Some(p) = s("cells_file") {
            Source::from_lines(&base, &fs::read_to_string(&p)?, side, lat, &names, &entries)
        } else {
            bail!("run.json has neither `spec` nor `variants`")
        }
    }
}

struct PanelIn {
    name: String,
    line: String,
    base: (usize, u64),
    runs: Vec<usize>,
    stake: Stake,
}

/// How the stake of the rows of a panel is read (TK-1114 part S-A).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stake {
    /// The engine's: 500 $ a trade, the nets as the dump holds them.
    Engine,
    /// Every row at the stake that makes its loss per stop the base's.
    LossPerStop,
    /// The same, with no stake above the engine's (a row whose stop is tighter than the base's stays at 1: a stake above 1 is leverage, the deposit has none).
    LossPerStopCap,
}

impl Stake {
    fn parse(v: &str) -> Result<Stake> {
        match v {
            "engine" => Ok(Stake::Engine),
            "loss-per-stop" => Ok(Stake::LossPerStop),
            "loss-per-stop-cap1" => Ok(Stake::LossPerStopCap),
            o => bail!("panel file: stake={o}: engine | loss-per-stop | loss-per-stop-cap1"),
        }
    }
}

/// The line of a panel as the report names it: a stake other than the engine's is part of the name.
fn line_of(p: &PanelIn) -> String {
    match p.stake {
        Stake::Engine => p.line.clone(),
        Stake::LossPerStop => format!("{} stake=loss-per-stop", p.line),
        Stake::LossPerStopCap => format!("{} stake=loss-per-stop-cap1", p.line),
    }
}

/// `num / den` rounded half away from zero (`den` is not 0).
fn rdiv(num: i128, den: i128) -> i128 {
    let (n, d) = if den < 0 { (-num, -den) } else { (num, den) };
    let h = d / 2;
    if n >= 0 {
        (n + h) / d
    } else {
        -((-n + h) / d)
    }
}

/// The month nets of box `x` at the stake that gives it the loss per stop of box `b`: each net times `(b.sum0 / b.n0) / (x.sum0 / x.n0)`, in integer arithmetic, rounded half away from zero. A box
/// with no stop trade, or with stops that did not lose (no loss to equalise), or a base with none, is left at the engine's stake (`None`); with `cap` so is a box whose scale is above 1.
fn scale_to_base(x: &Rec, b: &Rec, cap: bool) -> Option<[i32; NM]> {
    let ok = |r: &Rec| r.n[0] > 0 && r.sum[0] < 0;
    if !ok(x) || !ok(b) {
        return None;
    }
    let num = i128::from(b.sum[0]) * i128::from(x.n[0]);
    let den = i128::from(b.n[0]) * i128::from(x.sum[0]);
    if cap && num.abs() > den.abs() {
        return None;
    }
    let mut out = [0i32; NM];
    for (o, &v) in out.iter_mut().zip(&x.net) {
        *o = i32::try_from(rdiv(i128::from(v) * num, den)).ok()?;
    }
    Some(out)
}

fn parse_panels(text: &str, runs: &mut Vec<Run>) -> Result<Vec<PanelIn>> {
    let mut idx: BTreeMap<PathBuf, usize> = BTreeMap::new();
    let mut open = |d: &str, runs: &mut Vec<Run>| -> Result<usize> {
        let p = PathBuf::from(d);
        if let Some(&i) = idx.get(&p) {
            return Ok(i);
        }
        runs.push(Run::open(&p)?);
        idx.insert(p, runs.len() - 1);
        Ok(runs.len() - 1)
    };
    let mut out = Vec::new();
    for l in text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let mut t = l.split_whitespace();
        ensure!(t.next() == Some("panel"), "panel file: `{l}`");
        let name = t.next().context("panel name")?.to_string();
        let (mut line, mut base, mut rs, mut stake) =
            (String::new(), None, Vec::new(), Stake::Engine);
        for kv in t {
            let (k, v) = kv
                .split_once('=')
                .with_context(|| format!("`{kv}` is not key=value"))?;
            match k {
                "line" => line = v.to_string(),
                "base" => {
                    let (d, id) = v.rsplit_once(':').context("base=<dir>:<id>")?;
                    base = Some((open(d, runs)?, id.parse::<u64>()?));
                }
                "stake" => stake = Stake::parse(v)?,
                "runs" => {
                    for d in v.split(',') {
                        rs.push(open(d, runs)?);
                    }
                }
                _ => bail!("panel file: unknown key `{k}`"),
            }
        }
        out.push(PanelIn {
            name,
            line,
            base: base.context("a panel needs base=<dir>:<id>")?,
            runs: rs,
            stake,
        });
    }
    Ok(out)
}

/// Row tag of a record: run index in the high bits, variant id in the low 40.
fn tag_of(run: usize, id: u64) -> u64 {
    (u64::try_from(run).unwrap_or(0) << 40) | id
}

/// The panel of the runs' boxes with the base cell as the last row (`cells` 1). Rows are tagged `run << 40 | id`.
fn build_panel(runs: &[Run], p: &PanelIn) -> Result<(MemPanel, usize, u64)> {
    let br = runs.get(p.base.0).context("base run")?;
    let b = br
        .find(p.base.1)
        .with_context(|| format!("{}: no box with the base id {}", br.dir.display(), p.base.1))?;
    if p.stake != Stake::Engine {
        ensure!(
            b.n[0] > 0 && b.sum[0] < 0,
            "panel {}: stake=loss-per-stop needs a base cell with stop trades that lost, the base box has {} stops summing {}",
            p.name,
            b.n[0],
            fmt_fx(b.sum[0])
        );
    }
    let mut trials = Vec::new();
    let mut cells = Vec::new();
    let mut nets: Vec<[i32; NM]> = Vec::new();
    for &ri in &p.runs {
        let r = runs.get(ri).context("run index")?;
        for x in &r.recs {
            trials.push(tag_of(ri, x.id));
            cells.push(x.cells);
            nets.push(match p.stake {
                Stake::Engine => x.net,
                Stake::LossPerStop => scale_to_base(x, b, false).unwrap_or(x.net),
                Stake::LossPerStopCap => scale_to_base(x, b, true).unwrap_or(x.net),
            });
        }
    }
    let records = trials.len() as u64;
    trials.push(tag_of(p.base.0, b.id));
    cells.push(1);
    nets.push(b.net);
    let base_row = trials.len() - 1;
    Ok((
        MemPanel::from_parts(trials, cells, &nets),
        base_row,
        records,
    ))
}

struct Proc {
    name: &'static str,
    rule: Rule,
    window: Window,
    reverse: bool,
}

const PROCS: [Proc; 6] = [
    Proc {
        name: "total-expanding",
        rule: Rule::Total,
        window: Window::Expanding,
        reverse: false,
    },
    Proc {
        name: "monthsup-expanding",
        rule: Rule::MonthsUpThenTotal,
        window: Window::Expanding,
        reverse: false,
    },
    Proc {
        name: "total-rolling6",
        rule: Rule::Total,
        window: Window::Rolling(6),
        reverse: false,
    },
    Proc {
        name: "monthsup-rolling6",
        rule: Rule::MonthsUpThenTotal,
        window: Window::Rolling(6),
        reverse: false,
    },
    Proc {
        name: "total-reversed",
        rule: Rule::Total,
        window: Window::Expanding,
        reverse: true,
    },
    Proc {
        name: "monthsup-reversed",
        rule: Rule::MonthsUpThenTotal,
        window: Window::Expanding,
        reverse: true,
    },
];

/// The 16 monthly buckets and the 17th (the read days).
pub fn labels17() -> Vec<String> {
    let mut v: Vec<String> = (8..=12).map(|m| format!("2025-{m:02}")).collect();
    v.extend((1..=11).map(|m| format!("2026-{m:02}")));
    v.push("read days 14.11-10.12".to_string());
    v
}

#[allow(clippy::cast_precision_loss)]
fn pp(fx: i64, per: i64) -> String {
    format!("{:.2}", fx as f64 / FX_SCALE as f64 / per.max(1) as f64)
}

/// Own spread of the fold differences, pp (sample standard deviation of the 11 `Δ_fold`; printed beside the blind-spot line).
#[allow(clippy::cast_precision_loss)]
fn sd_pp(ds: &[i32]) -> f64 {
    let n = ds.len() as f64;
    if ds.len() < 2 {
        return 0.0;
    }
    let m = ds.iter().map(|&d| f64::from(d)).sum::<f64>() / n;
    let v = ds.iter().map(|&d| (f64::from(d) - m).powi(2)).sum::<f64>() / (n - 1.0);
    v.sqrt() / FX_SCALE as f64
}

/// What one reading says in counts (protocol A1).
struct Reading {
    panel: String,
    proc: &'static str,
    headline: bool,
    row: bool,
    core: bool,
    delta_pos: bool,
    nl_hits: u32,
    nl_draws: u32,
    csv: String,
}

fn reading(p: &PanelIn, pr: &Proc, r: &Report, records: u64) -> Reading {
    let dc = r.delta_counts(10);
    let ds: Vec<i32> = r.folds.iter().filter_map(|f| f.delta).collect();
    let core = r.lead_core().unwrap_or(false);
    let row = r.lead_row_without_trades().unwrap_or(false);
    let (dsum, wob) = dc.as_ref().map_or((0, 0), |c| (c.sum, c.sum_without_best));
    let (pos, zero, neg, hits) = dc
        .as_ref()
        .map_or((0, 0, 0, None), |c| (c.pos, c.zero, c.neg, c.null_hits));
    let nl = r.null_leads.clone().map_or((0, 0), |n| (n.hits, n.draws));
    let below = r.months_below_zero();
    let tsum: i64 = r.folds.iter().map(|f| i64::from(f.test_net)).sum();
    let picks: Vec<String> = r
        .folds
        .iter()
        .map(|f| format!("{}x{}", f.trial, f.cells))
        .collect();
    let dl: Vec<String> = ds.iter().map(|&d| fmt_fx(i64::from(d))).collect();
    let nfold = i64::try_from(ds.len().max(1)).unwrap_or(1);
    let csv = format!(
        "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
        p.name,
        line_of(p),
        pr.name,
        r.n_trials,
        records,
        r.folds.len(),
        pp(dsum, nfold),
        fmt_fx(dsum),
        fmt_fx(wob),
        pos,
        zero,
        neg,
        hits.map_or("nc".to_string(), |h| h.to_string()),
        below,
        i32::from(below == 0),
        i32::from(core),
        i32::from(row),
        nl.0,
        nl.1,
        pp(tsum, nfold),
        dl.join(";") + " | " + &picks.join(";"),
    );
    Reading {
        panel: p.name.clone(),
        proc: pr.name,
        headline: !pr.name.ends_with("rolling6") && !pr.name.ends_with("reversed"),
        row,
        core,
        delta_pos: dsum > 0,
        nl_hits: nl.0,
        nl_draws: nl.1,
        csv,
    }
}

const CSV_HEAD: &str = "panel,line,procedure,N_cells,records,folds,delta_oos_pp_month,delta_sum,delta_sum_without_best_fold,folds_above_0,folds_at_0,folds_below_0,folds_at_or_above_null90,test_months_below_0,no_minus_in_each_month,core_abdf,row_abdef,null_draws_meeting_core,null_draws,test_sum_pp_month,delta_list_then_picks\n";

/// The label of a panel from its two expanding readings (A5): the weaker of the two; `lead` is a lead pending stage 2.
fn panel_label(a: &Reading, b: &Reading) -> &'static str {
    let one = |r: &Reading| -> u8 {
        if r.row {
            3
        } else if r.delta_pos && r.core {
            2
        } else if r.delta_pos {
            1
        } else {
            0
        }
    };
    match one(a).min(one(b)) {
        3 => "lead (stage 2 pending)",
        2 => "noise at N (core met, null clause not)",
        1 => "noise at N or ten trades (one fold)",
        _ => "no money at this definition",
    }
}

pub struct XsOpts {
    pub panels: PathBuf,
    pub out: PathBuf,
    pub draws: u32,
    pub seed: u64,
    pub threads: usize,
    pub min_train: usize,
}

/// Names of the pick of a fold: run directory name, variant id, its keys, the classes of its trades.
fn pick_line(
    runs: &[Run],
    srcs: &mut BTreeMap<usize, Option<Source>>,
    tag: u64,
    cells: u64,
) -> String {
    let ri = usize::try_from(tag >> 40).unwrap_or(usize::MAX);
    let id = tag & ((1 << 40) - 1);
    let name = runs
        .get(ri)
        .and_then(|r| r.dir.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("?");
    let desc = srcs
        .entry(ri)
        .or_insert_with(|| runs.get(ri).and_then(|r| r.source().ok()))
        .as_ref()
        .map_or("(no source)".to_string(), |s| s.describe(id));
    let cl = runs
        .get(ri)
        .and_then(|r| r.find(id))
        .map_or(String::new(), |x| {
            format!(
                " | stops {}·{} small {}·{} wins {}·{} unres {}",
                x.n[0],
                fmt_fx(x.sum[0]),
                x.n[1],
                fmt_fx(x.sum[1]),
                x.n[2],
                fmt_fx(x.sum[2]),
                x.unres
            )
        });
    format!("{name}#{id} (x{cells}) {desc}{cl}")
}

pub fn run(o: XsOpts) -> Result<()> {
    let t0 = Instant::now();
    fs::create_dir_all(&o.out)?;
    let mut runs: Vec<Run> = Vec::new();
    let panels = parse_panels(&fs::read_to_string(&o.panels)?, &mut runs)?;
    ensure!(!panels.is_empty(), "no panels in {}", o.panels.display());
    eprintln!(
        "xselect: {} runs, {} boxes, {} variants read in {:.1} s",
        runs.len(),
        runs.iter().map(|r| r.recs.len()).sum::<usize>(),
        runs.iter().map(|r| r.variants).sum::<u64>(),
        t0.elapsed().as_secs_f64()
    );
    let mut join = String::new();
    for r in &runs {
        let _ = writeln!(
            join,
            "{}\t{} boxes\t{} variants\t{}",
            r.name(),
            r.recs.len(),
            r.variants,
            r.digest()
        );
    }
    fs::write(o.out.join("join.txt"), &join)?;
    let labels = labels17();
    let unit = "% of the 500 $ deposit (one place, no leverage), fixed point 4 decimals";
    let mut csv = String::from(CSV_HEAD);
    let mut all: Vec<Reading> = Vec::new();
    let mut labels_txt = String::new();
    let mut srcs: BTreeMap<usize, Option<Source>> = BTreeMap::new();
    for p in &panels {
        let tp = Instant::now();
        let (panel, base_row, records) = build_panel(&runs, p)?;
        let mut txt = format!(
            "== panel {} (line {}) · N = {} variants in {} records (+ the base cell as the last row; N excludes it) · base = run {}#{} ==\n\n",
            p.name,
            p.line,
            panel.total_cells() - 1,
            records,
            runs.get(p.base.0).map_or("?", Run::name),
            p.base.1
        );
        if p.stake != Stake::Engine {
            let cap = p.stake == Stake::LossPerStopCap;
            let b = runs.get(p.base.0).and_then(|r| r.find(p.base.1));
            let (mut left, mut above, mut top) = (0u64, 0u64, 1.0f64);
            for x in p
                .runs
                .iter()
                .filter_map(|&ri| runs.get(ri))
                .flat_map(|r| r.recs.iter())
            {
                match b.filter(|b| scale_to_base(x, b, cap).is_some()) {
                    None => left += 1,
                    Some(b) => {
                        let k = (b.sum[0] as f64 / f64::from(b.n[0]))
                            / (x.sum[0] as f64 / f64::from(x.n[0]));
                        if k > 1.0 {
                            above += 1;
                            top = top.max(k);
                        }
                    }
                }
            }
            let _ = writeln!(
                txt,
                "STAKE: every row is read at the stake that gives it the base cell's loss per stop (stops sum / stops count of its box; the 17 month nets scale by that one number, the counts stay){} — arithmetic on the dump, not an engine run, the engine has no stake key; {left} of {records} boxes stay at the engine's stake (no losing stop{}); {above} boxes are read at a stake above the engine's (leverage; the deposit has none), the largest {top:.2} times\n",
                if cap { ", never above the engine's stake" } else { "" },
                if cap { " or a scale above 1" } else { "" }
            );
        }
        let mut readings: Vec<Reading> = Vec::new();
        for pr in &PROCS {
            let mut cfg = WfCfg::new(16);
            cfg.window = pr.window;
            cfg.rule = pr.rule;
            cfg.min_train = o.min_train;
            cfg.null_draws = o.draws;
            cfg.seed = o.seed;
            cfg.threads = o.threads;
            cfg.base_row = Some(base_row);
            cfg.reverse = pr.reverse;
            let rep = walk_forward(&panel, &cfg)?;
            let _ = writeln!(txt, "--- procedure {} ---", pr.name);
            txt += &render(&rep, &labels, unit);
            for f in &rep.folds {
                let _ = writeln!(
                    txt,
                    "pick of fold {} (test {}): {}",
                    f.fold,
                    labels.get(f.test_month).map_or("?", String::as_str),
                    pick_line(&runs, &mut srcs, f.trial, f.cells)
                );
            }
            let ds: Vec<i32> = rep.folds.iter().filter_map(|f| f.delta).collect();
            let sd = sd_pp(&ds);
            let _ = writeln!(
                txt,
                "own spread of the 11 differences {:.2} pp, the bar sees {:.2} pp a month; ladder / stop picks (R1 – R5): blind below ≈ 1.5 – 1.8 pp a month at 11 folds; the difference null needs ≥ {LEAD_NULL_FOLDS} folds at or above its 90th\n",
                sd,
                2.8 * sd / 11f64.sqrt()
            );
            let rd = reading(p, pr, &rep, records);
            csv += &rd.csv;
            readings.push(rd);
        }
        // the 12th fold: trained on all 16 buckets, tested on the 17th (read days), printed apart, no null
        for (rule, nm) in [
            (Rule::Total, "total"),
            (Rule::MonthsUpThenTotal, "monthsup"),
        ] {
            let mut cfg = WfCfg::new(17);
            cfg.rule = rule;
            cfg.min_train = o.min_train;
            cfg.null_draws = 0;
            cfg.threads = o.threads;
            cfg.base_row = Some(base_row);
            let rep = walk_forward(&panel, &cfg)?;
            if let Some(f) = rep.folds.last() {
                let _ = writeln!(
                    txt,
                    "read days ({nm}, expanding, trained on the 16 buckets): pick {} | test {} | base {} | difference {}",
                    pick_line(&runs, &mut srcs, f.trial, f.cells),
                    fmt_fx(i64::from(f.test_net)),
                    f.base_test.map_or("nc".to_string(), |x| fmt_fx(i64::from(x))),
                    f.delta.map_or("nc".to_string(), |x| fmt_fx(i64::from(x)))
                );
            }
        }
        if let (Some(a), Some(b)) = (readings.first(), readings.get(1)) {
            let l = panel_label(a, b);
            let _ = writeln!(
                txt,
                "\nPANEL LABEL (the weaker of the two expanding procedures, trade-level clause pending): {l}"
            );
            let _ = writeln!(labels_txt, "{}\t{}\t{}", p.name, line_of(p), l);
        }
        fs::write(o.out.join(format!("{}.txt", p.name)), &txt)?;
        eprintln!(
            "xselect: panel {} in {:.1} s",
            p.name,
            tp.elapsed().as_secs_f64()
        );
        all.extend(readings);
    }
    fs::write(o.out.join("summary.csv"), &csv)?;
    let head: Vec<&Reading> = all.iter().filter(|r| r.headline).collect();
    let nrow = head.iter().filter(|r| r.row).count();
    let ncore = head.iter().filter(|r| r.core).count();
    let exp: f64 = head
        .iter()
        .map(|r| f64::from(r.nl_hits) / f64::from(r.nl_draws.max(1)))
        .sum();
    let mut s = format!(
        "headline readings (expanding window, 2 rules × {} panels): {}\nmeeting (a)(b)(d)(e)(f) (the row without the trade-level clause): {}\nmeeting the core (a)(b)(d)(f): {}\nreadings the null draws give the core, summed over the readings (draws meeting the core ÷ draws): {:.2}\n",
        panels.len(),
        head.len(),
        nrow,
        ncore,
        exp
    );
    for r in &head {
        if r.row {
            let _ = writeln!(s, "row met: {} · {}", r.panel, r.proc);
        }
    }
    s += "\npanel labels (weaker of the two expanding procedures):\n";
    s += &labels_txt;
    s += "\nside rows (rolling 6, reversed) meeting the row, found only there = «found after the look»:\n";
    for r in all.iter().filter(|r| !r.headline && r.row) {
        let _ = writeln!(s, "{} · {}", r.panel, r.proc);
    }
    fs::write(o.out.join("leads.txt"), &s)?;
    eprintln!("{s}");
    eprintln!(
        "xselect: {} panels in {:.1} s",
        panels.len(),
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}

#[cfg(test)]
#[path = "xselect_tests.rs"]
mod xselect_tests;
