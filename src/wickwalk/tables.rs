//! The tables of a set of walker runs (TK-1125 gap rows 5 / 6; Rust, rule В-339): per base x phase x cell, from `rows.f64` / `m.f64` / `cells.txt` of `alpha-wick walk` and the fills file of the run.
//!
//! Definitions (every one is a ratio with its denominator named in the output):
//! * money % = the cell's money in $ (the sum over its fills of `500 $ x net bps / 1e4`) in % of the SAME base and phase's `ctrl-live` money (the cell with no stop: only the live-centre exit); `ex-UAI` leaves the coin `UAIUSDT` out of both
//!   (the P5b / P5d convention: one coin of the month is the outlier); `all coins` leaves nothing out;
//! * largest drawdown % = the worst single coin's drawdown in % of that coin's ONE capital (`cap` of the fills file; coins without a capital are left out): `mtm` at the 1-s marks, `real` = realised only (the P5d definition);
//! * stopped % = the fills closed by a stop (how 8 / 9 / 17 / 19 / 20) in % of the base's fills (`ctrl-live`'s fill count; the base's fills are all the fills of the fills file); `of the cell's own` has the cell's fills as the denominator (they differ only where the ladder-off time drops fills);
//! * fills kept % = the cell's fills in % of the base's fills.

use super::io::{read_f64, read_fills, FillsFile};
use super::num::{f64_from_usize, i64_from_f64, u32_from_f64, usize_from_f64};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

/// The coin left out of the `ex-UAI` columns.
pub const UAI: &str = "UAIUSDT";
const POS: f64 = 500.0;

/// One run = one base at one phase.
#[derive(Clone, Debug)]
pub struct RunSpec {
    pub label: String,
    pub base: String,
    pub phase_ms: i64,
    pub fills: String,
    pub dir: String,
}

/// One cell of one run.
#[derive(Clone, Debug, Default)]
pub struct CellRes {
    pub name: String,
    pub fills: usize,
    pub stopped: usize,
    pub money_ex: f64,
    pub money_all: f64,
    pub dd_mtm_pct: f64,
    pub dd_mtm_coin: String,
    pub dd_real_pct: f64,
    pub dd_real_coin: String,
}

/// The cells of one run (the order of `cells.txt`) and the number of fills of the base.
#[derive(Clone, Debug)]
pub struct RunRes {
    pub spec: RunSpec,
    pub base_fills: usize,
    pub cells: Vec<CellRes>,
}

const STOP_HOW: [i64; 5] = [8, 9, 17, 19, 20];

/// The aggregates of one run: `rows` (13 columns), `m` (7 columns), the cell names, the fills file (symbols, capitals).
pub fn aggregate(
    spec: &RunSpec,
    ff: &FillsFile,
    names: &[String],
    rows: &[Vec<f64>],
    m: &[Vec<f64>],
) -> RunRes {
    let mut cap: HashMap<u32, f64> = HashMap::new();
    for r in &ff.rows {
        cap.entry(r.coin).or_insert(r.cap);
    }
    let sym = |c: u32| ff.syms.get(&c).cloned().unwrap_or_default();
    let mut cells: Vec<CellRes> = names
        .iter()
        .map(|n| CellRes {
            name: n.clone(),
            ..CellRes::default()
        })
        .collect();
    for r in rows {
        let [ci, coin, _, _, _, _, _, _, how, net, ..] = r.as_slice() else {
            continue; // `read_f64` hands over whole rows of 13 columns
        };
        let (coin, how) = (u32_from_f64(*coin), i64_from_f64(*how));
        let money = POS * net / 1e4;
        let Some(c) = cells.get_mut(usize_from_f64(*ci)) else {
            continue; // `load_run` refuses a row of a cell that `cells.txt` does not name
        };
        c.fills += 1;
        if STOP_HOW.contains(&how) {
            c.stopped += 1;
        }
        c.money_all += money;
        if sym(coin) != UAI {
            c.money_ex += money;
        }
    }
    for r in m {
        let [ci, coin, dd_mtm, dd_real, ..] = r.as_slice() else {
            continue; // `read_f64` hands over whole rows of 7 columns
        };
        let coin = u32_from_f64(*coin);
        let cp = cap.get(&coin).copied().unwrap_or(0.0);
        if cp <= 0.0 {
            continue;
        }
        let (dm, dr) = (dd_mtm / cp * 100.0, dd_real / cp * 100.0);
        let Some(c) = cells.get_mut(usize_from_f64(*ci)) else {
            continue;
        };
        if dm > c.dd_mtm_pct {
            c.dd_mtm_pct = dm;
            c.dd_mtm_coin = sym(coin);
        }
        if dr > c.dd_real_pct {
            c.dd_real_pct = dr;
            c.dd_real_coin = sym(coin);
        }
    }
    RunRes {
        spec: spec.clone(),
        base_fills: ff.rows.len(),
        cells,
    }
}

/// Read one run from disk.
pub fn load_run(spec: &RunSpec) -> Result<RunRes> {
    let ff = read_fills(Path::new(&spec.fills))?;
    let dir = Path::new(&spec.dir);
    let names: Vec<String> = fs::read_to_string(dir.join("cells.txt"))
        .with_context(|| format!("read {}/cells.txt", spec.dir))?
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    let rows = read_f64(&dir.join("rows.f64"), 13)?;
    let m = read_f64(&dir.join("m.f64"), 7)?;
    for r in &rows {
        let ci = r.first().copied().unwrap_or(f64::NAN);
        if usize_from_f64(ci) >= names.len() {
            bail!(
                "{}: a row of cell {} but {} cells",
                spec.label,
                ci,
                names.len()
            );
        }
    }
    Ok(aggregate(spec, &ff, &names, &rows, &m))
}

/// The runs file: one run per line, tab separated `label base phase_ms fills_path run_dir`; `#` lines are comments.
pub fn read_runs(path: &Path) -> Result<Vec<RunSpec>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut out = Vec::new();
    for ln in text.lines() {
        if ln.is_empty() || ln.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = ln.split('\t').collect();
        let [label, base, phase, fills, dir] = f.as_slice() else {
            bail!("runs row {ln:?} has {} fields, expected 5", f.len());
        };
        out.push(RunSpec {
            label: (*label).to_string(),
            base: (*base).to_string(),
            phase_ms: phase.parse().with_context(|| format!("phase {phase}"))?,
            fills: (*fills).to_string(),
            dir: (*dir).to_string(),
        });
    }
    Ok(out)
}

fn pct(a: f64, b: f64) -> f64 {
    if b != 0.0 {
        a / b * 100.0
    } else {
        f64::NAN
    }
}

fn f1(x: f64) -> String {
    if x.is_nan() {
        "n/a".to_string()
    } else {
        format!("{x:.1}")
    }
}

/// Cell names in the order of the first run; a name missing in another run is an error (the runs of one set walk the same cells).
fn cell_names(runs: &[RunRes]) -> Result<Vec<String>> {
    let Some(first) = runs.first() else {
        bail!("no runs");
    };
    let names: Vec<String> = first.cells.iter().map(|c| c.name.clone()).collect();
    for r in runs {
        let n: Vec<&String> = r.cells.iter().map(|c| &c.name).collect();
        if n.len() != names.len() || n.iter().zip(&names).any(|(a, b)| *a != b) {
            bail!(
                "run {} walks other cells than {}",
                r.spec.label,
                first.spec.label
            );
        }
    }
    Ok(names)
}

/// One row of the long table: a cell of a run with its ratios against the run's `ctrl-live`.
struct Row<'a> {
    run: &'a RunRes,
    c: &'a CellRes,
    kept: f64,
    stopped_base: f64,
    stopped_own: f64,
    money_ex: f64,
    money_all: f64,
}

fn rows_of<'a>(runs: &'a [RunRes], ctrl: &str) -> Result<Vec<Vec<Row<'a>>>> {
    let mut out = Vec::new();
    for run in runs {
        let b = run
            .cells
            .iter()
            .find(|c| c.name == ctrl)
            .ok_or_else(|| anyhow!("run {} has no cell {ctrl}", run.spec.label))?;
        let rows: Vec<Row> = run
            .cells
            .iter()
            .map(|c| Row {
                run,
                c,
                kept: pct(f64_from_usize(c.fills), f64_from_usize(run.base_fills)),
                stopped_base: pct(f64_from_usize(c.stopped), f64_from_usize(run.base_fills)),
                stopped_own: pct(f64_from_usize(c.stopped), f64_from_usize(c.fills)),
                money_ex: pct(c.money_ex, b.money_ex),
                money_all: pct(c.money_all, b.money_all),
            })
            .collect();
        out.push(rows);
    }
    Ok(out)
}

/// `tables.csv`: one line per base x phase x cell, every ratio with its denominator in the column name; the null columns are empty (the Rust nulls are not part of this run).
pub fn write_csv(runs: &[RunRes], ctrl: &str, path: &Path) -> Result<()> {
    let all = rows_of(runs, ctrl)?;
    let mut s = String::from("base\tphase_ms\tcell\tfills\tfills_kept_pct_of_base_fills\tstopped_fills\tstopped_pct_of_base_fills\tstopped_pct_of_cell_fills\tmoney_exUAI_usd\tmoney_exUAI_pct_of_ctrl_live\tmoney_all_usd\tmoney_all_pct_of_ctrl_live\tdd_mtm_pct_of_coin_capital\tdd_mtm_coin\tdd_real_pct_of_coin_capital\tdd_real_coin\tnull_dd_mtm_p5\tnull_dd_mtm_p95\n");
    for rows in &all {
        for r in rows {
            let _ = writeln!(
                s,
                "{}\t{}\t{}\t{}\t{:.3}\t{}\t{:.3}\t{:.3}\t{:.2}\t{:.3}\t{:.2}\t{:.3}\t{:.3}\t{}\t{:.3}\t{}\t\t",
                r.run.spec.base,
                r.run.spec.phase_ms,
                r.c.name,
                r.c.fills,
                r.kept,
                r.c.stopped,
                r.stopped_base,
                r.stopped_own,
                r.c.money_ex,
                r.money_ex,
                r.c.money_all,
                r.money_all,
                r.c.dd_mtm_pct,
                r.c.dd_mtm_coin,
                r.c.dd_real_pct,
                r.c.dd_real_coin
            );
        }
    }
    fs::write(path, s).with_context(|| format!("write {}", path.display()))?;
    Ok(())
}

/// The markdown tables: A = the mean over every base-phase and the thesis counts; B = per base, the four phases side by side.
pub fn write_md(runs: &[RunRes], ctrl: &str, money_floor: f64, path: &Path) -> Result<()> {
    let names = cell_names(runs)?;
    let all = rows_of(runs, ctrl)?;
    let nr = runs.len();
    let mut bases: Vec<String> = Vec::new();
    for r in runs {
        if !bases.contains(&r.spec.base) {
            bases.push(r.spec.base.clone());
        }
    }
    let ci_ctrl = names
        .iter()
        .position(|n| n == ctrl)
        .ok_or_else(|| anyhow!("no cell {ctrl}"))?;
    let mut s = String::new();
    let _ = writeln!(
        s,
        "# Stop cells, TK-1125 gap rows 5 / 6 (generated by `alpha-wick tables`)\n"
    );
    let _ = writeln!(
        s,
        "{nr} runs = {} base x phase. Denominators: **money %** = the cell's ex-UAI money in $ in % of the SAME base and phase's `{ctrl}` money (the cell with no stop; UAIUSDT left out of both); \
         **dd %** = the worst single coin's drawdown in % of that coin's one capital (MTM = at the 1-s marks, real = realised only), all coins; **stopped %** = fills closed by a stop (how 8 / 9 / 17 / 19) in % of the base's fills (`{ctrl}`'s count); \
         **kept %** = the cell's fills in % of the base's fills. The null columns (`null_dd_mtm_p5` / `p95` in `tables.csv`) are EMPTY: the Rust nulls are not part of this run.\n",
        nr
    );
    let _ = writeln!(
        s,
        "## A. Mean over the {nr} base-phases; thesis counts (cut = the cell's MTM dd < the base's at that base-phase; keep = money % >= {money_floor:.0})\n"
    );
    let _ = writeln!(
        s,
        "| cell | MTM dd % (mean, worst of {nr}) | real dd % (mean) | money % ex-UAI (mean, min - max) | money % all coins (mean) | stopped % of base fills | kept % | MTM dd cut (of {nr}) | cut and keep (of {nr}) | cut and keep, per base (of 4 each) |"
    );
    let _ = writeln!(s, "|---|---|---|---|---|---|---|---|---|---|");
    for (i, n) in names.iter().enumerate() {
        let (mut dd, mut ddw, mut rd, mut me, mut mmin, mut mmax, mut ma, mut sb, mut kp) = (
            0.0,
            0.0f64,
            0.0,
            0.0,
            f64::INFINITY,
            f64::NEG_INFINITY,
            0.0,
            0.0,
            0.0,
        );
        let (mut cut, mut cutkeep) = (0usize, 0usize);
        let mut per_base: Vec<usize> = vec![0; bases.len()];
        for (rows, run) in all.iter().zip(runs) {
            let (Some(r), Some(b)) = (rows.get(i), rows.get(ci_ctrl)) else {
                bail!("run {} has no row of cell {n}", run.spec.label);
            };
            dd += r.c.dd_mtm_pct;
            ddw = ddw.max(r.c.dd_mtm_pct);
            rd += r.c.dd_real_pct;
            me += r.money_ex;
            mmin = mmin.min(r.money_ex);
            mmax = mmax.max(r.money_ex);
            ma += r.money_all;
            sb += r.stopped_base;
            kp += r.kept;
            let is_cut = r.c.dd_mtm_pct < b.c.dd_mtm_pct;
            if is_cut {
                cut += 1;
            }
            if is_cut && r.money_ex >= money_floor {
                cutkeep += 1;
                let bi = bases.iter().position(|x| *x == run.spec.base).unwrap_or(0);
                if let Some(pb) = per_base.get_mut(bi) {
                    *pb += 1;
                }
            }
        }
        let n_f = f64_from_usize(nr);
        let _ = writeln!(
            s,
            "| `{n}` | {} ({}) | {} | {} ({} - {}) | {} | {} | {} | {cut} | {cutkeep} | {} |",
            f1(dd / n_f),
            f1(ddw),
            f1(rd / n_f),
            f1(me / n_f),
            f1(mmin),
            f1(mmax),
            f1(ma / n_f),
            f1(sb / n_f),
            f1(kp / n_f),
            bases
                .iter()
                .zip(&per_base)
                .map(|(b, c)| format!("{b} {c}"))
                .collect::<Vec<_>>()
                .join(" / ")
        );
    }
    let _ = writeln!(
        s,
        "\n## B. Per base, the phases side by side (values at +0 / +250 / +500 / +750 ms in this order of the runs file)\n"
    );
    for b in &bases {
        let sel: Vec<(&RunRes, &Vec<Row>)> = runs
            .iter()
            .zip(&all)
            .filter(|(r, _)| r.spec.base == *b)
            .collect();
        let ph: Vec<String> = sel
            .iter()
            .map(|(r, _)| r.spec.phase_ms.to_string())
            .collect();
        let _ = writeln!(s, "### {b} (phases {} ms)\n", ph.join(" / "));
        let _ = writeln!(
            s,
            "| cell | MTM dd % of the coin's capital | real dd % | money % ex-UAI of `{ctrl}` | money % all coins | stopped % of base fills | kept % of base fills |"
        );
        let _ = writeln!(s, "|---|---|---|---|---|---|---|");
        for (i, n) in names.iter().enumerate() {
            let col = |f: &dyn Fn(&Row) -> f64| {
                sel.iter()
                    .map(|(_, rows)| rows.get(i).map_or_else(|| "n/a".to_string(), |r| f1(f(r))))
                    .collect::<Vec<_>>()
                    .join(" / ")
            };
            let _ = writeln!(
                s,
                "| `{n}` | {} | {} | {} | {} | {} | {} |",
                col(&|r| r.c.dd_mtm_pct),
                col(&|r| r.c.dd_real_pct),
                col(&|r| r.money_ex),
                col(&|r| r.money_all),
                col(&|r| r.stopped_base),
                col(&|r| r.kept)
            );
        }
        s.push('\n');
    }
    fs::write(path, s).with_context(|| format!("write {}", path.display()))?;
    Ok(())
}

/// The whole command: load every run of the runs file, write `tables.csv` and `tables.md` to `out_dir`.
pub fn tables(runs_file: &Path, out_dir: &Path, ctrl: &str, money_floor: f64) -> Result<()> {
    let specs = read_runs(runs_file)?;
    if specs.is_empty() {
        bail!("no runs in {}", runs_file.display());
    }
    let mut runs = Vec::new();
    for sp in &specs {
        runs.push(load_run(sp)?);
    }
    fs::create_dir_all(out_dir)?;
    write_csv(&runs, ctrl, &out_dir.join("tables.csv"))?;
    write_md(&runs, ctrl, money_floor, &out_dir.join("tables.md"))?;
    println!(
        "{{\"stage\":\"tables\",\"runs\":{},\"cells\":{}}}",
        runs.len(),
        runs.first().map_or(0, |r| r.cells.len())
    );
    Ok(())
}
