//! `tools/p42/tk1125/wick_entry_export.py ctx` in Rust (rule В-339): the flat context of the entry engines (`alpha-wickentry`) cut from the windows of `alpha-wickwin build`, the burst table, the wick events,
//! the hour-rank table and the minute store. The Python exporter carries the 13.11.2026 bound (`setups.DAY1`, `coin_fit.DAY1`, `levers.NH` asserts); here the last day, the month and the files are parameters.
//!
//! Owner: «а че ноябрь есть декабря нет» · «я не писал переделываем в раст. я писал всё в раст».
//!
//! Output (`out`): `windows.tsv` (`coin sym D wend src dfl`: the windows of the month, a coin's windows by `D`, `src` 0 = frozen, 1 + `why` = skipped, `dfl` the coin's own floor in sigma at the window start,
//! `nan` = fewer than `MINKNOWN` earlier known bursts or no ladder; the open variant, whose windows carry `selmask`, has `nan` only without a ladder: the floor of 2 - 4 known bursts is computed and labelled by the
//! sidecar column `fl_n`), `tk.tsv` (`sym <tab> known wick times`), `rank.tsv` (`sym <tab> hour rank row`), `natr/<SYM>.f32` (`setups.coin_bars()[0]`, little endian `f32`,
//! `(day1 - DAY0 + 1) * 1440` values). The text of a float is Python's `repr` (`wickwalk::sizelabels::py_repr`), so the files are byte for byte what the Python exporter writes.

use super::io::{read_inputs, Inputs};
use super::windows::Span;
use crate::wickfit::bars::{natr_window_look, read_minutes_into_span, Minutes};
use crate::wickfit::levers::{known_mask, ladder_of};
use crate::wickfit::{DM, MINKNOWN};
use crate::wicknull::stats::percentile_sorted;
use crate::wickwalk::num::{f64_from_i64, i64_from_f64, usize_from_f64};
use crate::wickwalk::sizelabels::py_repr;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

/// `wick_entry_export.MS0` / `MS1` defaults: the base month 14.10 - 13.11.2026 of the A run.
pub const MS0_A: i64 = 1_791_936_000_000;
pub const MS1_A: i64 = 1_794_614_400_000;

pub struct CtxOpts {
    /// `syms.txt attrs.tsv events.tsv` (+ `rank.i16 rank-syms.txt` unless `rank_dir` names them)
    pub inputs: PathBuf,
    pub rank_dir: Option<PathBuf>,
    /// the output of `alpha-wickwin build`: `frozen.tsv`, `skipped.tsv`
    pub wins: PathBuf,
    pub m42: PathBuf,
    pub span: Span,
    /// the month: windows with `wend > ms0` and `D < ms1`
    pub ms0: i64,
    pub ms1: i64,
    pub only: Vec<String>,
    pub threads: usize,
    pub out: PathBuf,
    /// the candles of the NATR files: `LOOK` (180 = 3 h) writes the stored `natr/`; another value (TK-1125: 1 440 = 24 h) writes the same series over that many candles to `natr_dir`
    pub natr_look: usize,
    pub natr_dir: String,
}

pub struct CtxSummary {
    pub coins: usize,
    pub windows: usize,
    pub natr_files: usize,
    pub text: String,
}

/// One window of the frozen or the skipped set (`wick_entry_export.export_ctx` row of `U`).
struct Win {
    coin: usize,
    d: f64,
    wend: f64,
    src: i64,
    /// the selector mask of the open variant (`selmask` of `frozen.tsv` / `skipped.tsv`), `None` for the stored files
    sel: Option<u16>,
}

/// The named columns of a tab separated table with a header, as `f64` rows in the order of `want`.
pub(super) fn read_table(path: &Path, want: &[&str]) -> Result<Vec<Vec<f64>>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let head: Vec<&str> = lines
        .next()
        .ok_or_else(|| anyhow!("{}: empty", path.display()))?
        .split('\t')
        .collect();
    let mut at = Vec::with_capacity(want.len());
    for name in want {
        at.push(
            head.iter()
                .position(|h| h == name)
                .ok_or_else(|| anyhow!("{}: no column {name}", path.display()))?,
        );
    }
    let mut rows = Vec::new();
    for (n, ln) in lines.enumerate() {
        let v: Vec<&str> = ln.split('\t').collect();
        let mut row = Vec::with_capacity(at.len());
        for (&i, name) in at.iter().zip(want) {
            let x = v
                .get(i)
                .ok_or_else(|| anyhow!("{} row {}: too few fields", path.display(), n + 2))?;
            row.push(
                x.parse::<f64>()
                    .with_context(|| format!("{} row {} {name}: {x}", path.display(), n + 2))?,
            );
        }
        rows.push(row);
    }
    Ok(rows)
}

/// Whether the header of a tab separated table names a column.
fn has_col(path: &Path, name: &str) -> bool {
    fs::read_to_string(path)
        .ok()
        .and_then(|t| t.lines().next().map(|l| l.split('\t').any(|h| h == name)))
        .unwrap_or(false)
}

/// `wick_burst.coin_floor(depth_known, q=15)`: the 15 % quantile (numpy `percentile`, `linear`) of the finite positive depths; NaN when there are none.
pub fn coin_floor(depth_known: &[f64]) -> f64 {
    let mut d: Vec<f64> = depth_known
        .iter()
        .copied()
        .filter(|x| x.is_finite() && *x > 0.0)
        .collect();
    d.sort_by(f64::total_cmp);
    percentile_sorted(&d, 15.0)
}

/// The windows `U` of the frozen and the skipped sets (`frozen.tsv`, `skipped.tsv`): coin, `D`, `wend`, `src`; a window must not be in both sets.
fn read_windows(dir: &Path) -> Result<Vec<Win>> {
    let mut u = Vec::new();
    let sel_of = |x: Option<&f64>| x.map(|&v| u16::try_from(i64_from_f64(v)).unwrap_or(0));
    let (fz, sk) = (dir.join("frozen.tsv"), dir.join("skipped.tsv"));
    let open = has_col(&fz, "selmask") && has_col(&sk, "selmask");
    for r in read_table(
        &fz,
        if open {
            &["coin", "D", "wend", "selmask"]
        } else {
            &["coin", "D", "wend"]
        },
    )? {
        if let [coin, d, wend, rest @ ..] = r.as_slice() {
            u.push(Win {
                coin: usize_from_f64(*coin),
                d: *d,
                wend: *wend,
                src: 0,
                sel: sel_of(rest.first()),
            });
        }
    }
    for r in read_table(
        &sk,
        if open {
            &["coin", "D", "wend", "why", "selmask"]
        } else {
            &["coin", "D", "wend", "why"]
        },
    )? {
        if let [coin, d, wend, why, rest @ ..] = r.as_slice() {
            u.push(Win {
                coin: usize_from_f64(*coin),
                d: *d,
                wend: *wend,
                src: 1 + i64_from_f64(*why),
                sel: sel_of(rest.first()),
            });
        }
    }
    let mut seen = BTreeSet::new();
    for w in &u {
        if !seen.insert((w.coin, w.d.to_bits())) {
            bail!("a window is in both sets: coin {} D {}", w.coin, w.d);
        }
    }
    Ok(u)
}

/// The burst times and depths of every coin, in the order of `attrs.tsv` (`M[M[:, coin] == c]`).
fn bursts_of(inp: &Inputs) -> HashMap<usize, (Vec<f64>, Vec<f64>)> {
    let a = &inp.attrs;
    let mut out: HashMap<usize, (Vec<f64>, Vec<f64>)> = HashMap::new();
    for r in &a.rows {
        let g = |i: usize| r.get(i).copied().unwrap_or(f64::NAN);
        let e = out.entry(usize_from_f64(g(a.cols.coin))).or_default();
        e.0.push(g(a.cols.t_last));
        e.1.push(g(a.cols.depth_sig));
    }
    out
}

fn join<T: ToString>(v: &[T]) -> String {
    v.iter().map(T::to_string).collect::<Vec<_>>().join(",")
}

/// `\n`-joined lines with one `\n` at the end, as the Python writes them.
fn lines_text(lines: &[String]) -> String {
    lines.join("\n") + "\n"
}

/// `natr/<SYM>.f32` of every coin of `syms` that has minute bars in `[DAY0 - 1, day1]`; returns the number of files written.
fn write_natr(o: &CtxOpts, syms: &[String]) -> Result<usize> {
    let dir = o.out.join(&o.natr_dir);
    fs::create_dir_all(&dir).with_context(|| format!("create {}", dir.display()))?;
    let npos = usize::try_from((o.span.day1 - o.span.day0 + 2) * i64::try_from(DM)?).unwrap_or(0);
    let next = AtomicUsize::new(0);
    let written = AtomicUsize::new(0);
    let err: Mutex<Option<anyhow::Error>> = Mutex::new(None);
    std::thread::scope(|s| {
        for _ in 0..o.threads.max(1) {
            s.spawn(|| {
                let mut m = Minutes::with_len(npos);
                loop {
                    let Some(sym) = syms.get(next.fetch_add(1, Ordering::Relaxed)) else {
                        break;
                    };
                    let mut step = || -> Result<bool> {
                        let path = o.m42.join(format!("{sym}.m42"));
                        if !read_minutes_into_span(&path, &mut m, o.span.day1)? {
                            return Ok(false);
                        }
                        let bytes: Vec<u8> = natr_window_look(&m, o.natr_look)
                            .iter()
                            .flat_map(|x| x.to_le_bytes())
                            .collect();
                        fs::write(dir.join(format!("{sym}.f32")), bytes)
                            .with_context(|| format!("write natr/{sym}.f32"))?;
                        Ok(true)
                    };
                    match step() {
                        Ok(true) => {
                            written.fetch_add(1, Ordering::Relaxed);
                        }
                        Ok(false) => {}
                        Err(e) => {
                            if let Ok(mut g) = err.lock() {
                                g.get_or_insert(e);
                            }
                            break;
                        }
                    }
                }
            });
        }
    });
    if let Ok(mut g) = err.lock() {
        if let Some(e) = g.take() {
            return Err(e);
        }
    }
    Ok(written.load(Ordering::Relaxed))
}

pub fn run(o: &CtxOpts) -> Result<CtxSummary> {
    let t0 = Instant::now();
    let inp = read_inputs(&o.inputs, o.rank_dir.as_deref())?;
    if inp.rank.nh != o.span.nh() {
        bail!(
            "the rank table has {} hours, the span {}..{} needs {}",
            inp.rank.nh,
            o.span.day0,
            o.span.day1,
            o.span.nh()
        );
    }
    let (ms0, ms1) = (f64_from_i64(o.ms0), f64_from_i64(o.ms1));
    let mut by_coin: BTreeMap<usize, Vec<Win>> = BTreeMap::new();
    for w in read_windows(&o.wins)?
        .into_iter()
        .filter(|w| w.wend > ms0 && w.d < ms1)
    {
        by_coin.entry(w.coin).or_default().push(w);
    }
    let bursts = bursts_of(&inp);
    let (no_t, no_d): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
    let mut wl = vec!["coin\tsym\tD\twend\tsrc\tdfl".to_string()];
    // the open variant: a sidecar with the known bursts, the known wicks and the selector mask of every window, in the row order of `windows.tsv` (its own six columns stay as the entry engines read them)
    let mut ol = vec!["coin\tsym\tD\twend\tnk\tnw\tselmask\tfl_n".to_string()];
    let mut open = false;
    let (mut tl, mut rl): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    let mut done: Vec<String> = Vec::new();
    let mut nwin = 0usize;
    for (c, mut ws) in by_coin {
        let sym = inp
            .syms
            .get(c)
            .ok_or_else(|| anyhow!("coin {c} is not in syms.txt"))?;
        if !o.only.is_empty() && !o.only.contains(sym) {
            continue;
        }
        let (t_last, depth) = bursts.get(&c).map_or((&no_t, &no_d), |b| (&b.0, &b.1));
        let mut tk = inp
            .events
            .get(sym)
            .map(|e| e.tk.clone())
            .unwrap_or_default();
        tk.sort_unstable();
        ws.sort_by(|a, b| a.d.total_cmp(&b.d));
        for w in &ws {
            if w.d != w.d.trunc() || w.wend != w.wend.trunc() {
                bail!("coin {c}: a window time is not a whole millisecond");
            }
            let kn = known_mask(t_last, w.d);
            let dk: Vec<f64> = depth
                .iter()
                .zip(&kn)
                .filter(|(_, &k)| k)
                .map(|(&x, _)| x)
                .collect();
            let nk = dk.len();
            let ladder = if nk >= 2 { ladder_of(&dk) } else { None };
            // the stored rule: the floor needs `MINKNOWN` known bursts. The open variant (a window with a selector mask, TK-1125 run G) computes it from every known burst once a ladder exists (2 or more finite positive
            // depths): a thin floor is a label (`fl_n` of the sidecar), never a reason to skip the window (the verifier's fix 1; the audit's G2 / D12). Without `selmask` the line is the stored one.
            let open_w = w.sel.is_some();
            let dfl = if ladder.is_none() || (nk < MINKNOWN && !open_w) {
                f64::NAN
            } else {
                coin_floor(&dk)
            };
            wl.push(format!(
                "{c}\t{sym}\t{}\t{}\t{}\t{}",
                i64_from_f64(w.d),
                i64_from_f64(w.wend),
                w.src,
                py_repr(dfl)
            ));
            if let Some(m) = w.sel {
                open = true;
                let nw = tk.partition_point(|&x| f64_from_i64(x) < w.d);
                // `fl_n`: the finite positive depths the window's floor is the 15 % quantile of (0 = no floor)
                let fl_n = if dfl.is_nan() {
                    0
                } else {
                    dk.iter().filter(|x| x.is_finite() && **x > 0.0).count()
                };
                ol.push(format!(
                    "{c}\t{sym}\t{}\t{}\t{nk}\t{nw}\t{m}\t{fl_n}",
                    i64_from_f64(w.d),
                    i64_from_f64(w.wend)
                ));
            }
            nwin += 1;
        }
        tl.push(format!("{sym}\t{}", join(&tk)));
        rl.push(format!("{sym}\t{}", join(&inp.rank.column(sym))));
        done.push(sym.clone());
    }
    fs::create_dir_all(&o.out).with_context(|| format!("create {}", o.out.display()))?;
    for (name, lines) in [("windows.tsv", &wl), ("tk.tsv", &tl), ("rank.tsv", &rl)] {
        fs::write(o.out.join(name), lines_text(lines)).with_context(|| format!("write {name}"))?;
    }
    if open {
        fs::write(o.out.join("windows-open.tsv"), lines_text(&ol))
            .context("write windows-open.tsv")?;
    }
    let natr_files = write_natr(o, &done)?;
    let text = format!(
        "ctx {}: {} coins, {nwin} windows, {natr_files} natr files, wall {:.1} s\n",
        o.out.display(),
        done.len(),
        t0.elapsed().as_secs_f64()
    );
    Ok(CtxSummary {
        coins: done.len(),
        windows: nwin,
        natr_files,
        text,
    })
}
