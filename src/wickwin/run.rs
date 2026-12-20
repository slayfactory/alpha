//! The driver of `alpha-wickwin build`: read the flat inputs, run one job per coin on a pool of threads (`levers.stage_run` / `coin_job`), lay the rows out in the order of the stored shard files, decide
//! (`decide::sets`) and write `windows.tsv`, `frozen.tsv`, `skipped.tsv` (+ `bf.tsv`) and `summary.txt`.

use super::decide::{sets, Sets};
use super::io::{read_inputs, CoinEv};
use super::windows::{coin_job, Bursts, Job, Span, WinRow};
use crate::wickfit::MINKNOWN;
use anyhow::{bail, Context, Result};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

pub struct Opts {
    pub inputs: PathBuf,
    /// the hour-rank table (`alpha-wickfit watch` output); default = the inputs directory
    pub rank_dir: Option<PathBuf>,
    pub root: PathBuf,
    pub span: Span,
    pub nsh: usize,
    pub threads: usize,
    pub want_fills: bool,
    /// only these coins (a smoke test: the shard dealing changes, so the row index `w` is no longer the stored one)
    pub only: Vec<String>,
    pub out: PathBuf,
}

pub struct Summary {
    pub text: String,
    pub sets: Sets,
}

fn num(x: f64) -> String {
    format!("{x}")
}

fn tsv(head: &[&str], rows: impl Iterator<Item = Vec<f64>>) -> String {
    let mut s = head.join("\t");
    s.push('\n');
    for r in rows {
        let line: Vec<String> = r.into_iter().map(num).collect();
        s.push_str(&line.join("\t"));
        s.push('\n');
    }
    s
}

pub fn run(o: &Opts) -> Result<Summary> {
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
    let a = &inp.attrs;
    let mut bursts: BTreeMap<usize, Bursts> = BTreeMap::new();
    for r in &a.rows {
        let g = |i: usize| r.get(i).copied().unwrap_or(f64::NAN);
        let coin = crate::wickwalk::num::usize_from_f64(g(a.cols.coin));
        let b = bursts.entry(coin).or_default();
        b.t_first.push(g(a.cols.t_first));
        b.t_last.push(g(a.cols.t_last));
        b.depth.push(g(a.cols.depth_sig));
        b.cls.push(g(a.cols.cls));
    }
    // `stage_run`: coins with >= MINKNOWN + 1 bursts, sorted by the burst count (descending, stable on the coin id)
    let mut coins: Vec<usize> = bursts
        .iter()
        .filter(|(_, b)| b.t_first.len() > MINKNOWN)
        .map(|(&c, _)| c)
        .collect();
    coins.sort_by_key(|c| std::cmp::Reverse(bursts.get(c).map_or(0, |b| b.t_first.len())));
    if !o.only.is_empty() {
        coins.retain(|c| inp.syms.get(*c).is_some_and(|s| o.only.contains(s)));
    }
    let empty = CoinEv::default();
    let jobs: Vec<(usize, &str, Vec<i16>)> = coins
        .iter()
        .map(|&c| {
            let sym = inp.syms.get(c).map_or("", String::as_str);
            (c, sym, inp.rank.column(sym))
        })
        .collect();
    let t_read = t0.elapsed().as_secs_f64();
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<Option<Vec<WinRow>>>> =
        Mutex::new((0..jobs.len()).map(|_| None).collect());
    std::thread::scope(|s| {
        for _ in 0..o.threads.max(1) {
            s.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::Relaxed);
                let Some((c, sym, rank_c)) = jobs.get(k) else {
                    break;
                };
                let Some(b) = bursts.get(c) else { continue };
                let job = Job {
                    coin: *c,
                    sym,
                    bursts: b,
                    ev: inp.events.get(*sym).unwrap_or(&empty),
                    rank_c,
                };
                let rows = coin_job(&job, o.span, &o.root, o.want_fills);
                if let Ok(mut g) = results.lock() {
                    if let Some(slot) = g.get_mut(k) {
                        *slot = Some(rows);
                    }
                }
            });
        }
    });
    let t_jobs = t0.elapsed().as_secs_f64();
    let mut res = results.into_inner().unwrap_or_default();
    // the shard files in the order of their names, the coins of shard s = coins[s::nsh]
    let nsh = o.nsh.max(1);
    let mut order: Vec<usize> = (0..nsh).collect();
    order.sort_by_key(|s| format!("shard{s}"));
    let mut rows: Vec<WinRow> = Vec::new();
    for s in order {
        for pos in (s..coins.len()).step_by(nsh) {
            if let Some(Some(v)) = res.get_mut(pos).map(Option::take) {
                rows.extend(v);
            }
        }
    }
    let st = sets(&rows);
    fs::create_dir_all(&o.out).with_context(|| format!("create {}", o.out.display()))?;
    let w = |name: &str, text: String| -> Result<()> {
        fs::write(o.out.join(name), text).with_context(|| format!("write {name}"))
    };
    let fnum = |x: usize| crate::wickwalk::num::f64_from_usize(x);
    w(
        "windows.tsv",
        tsv(
            &[
                "w", "coin", "fam", "id", "D", "wend", "status", "nk", "t_first", "t_last",
            ],
            rows.iter().enumerate().map(|(i, r)| {
                vec![
                    fnum(i),
                    fnum(r.coin),
                    f64::from(r.fam),
                    fnum(r.id),
                    r.d,
                    r.wend,
                    f64::from(r.status),
                    fnum(r.nk),
                    r.t_first,
                    r.t_last,
                ]
            }),
        ),
    )?;
    w(
        "frozen.tsv",
        tsv(
            &["w", "coin", "D", "wend", "vf", "nk"],
            st.frozen.iter().map(|r| r.to_vec()),
        ),
    )?;
    w(
        "skipped.tsv",
        tsv(
            &["w", "coin", "D", "wend", "vf", "nk", "why"],
            st.skipped.iter().map(|r| r.to_vec()),
        ),
    )?;
    if o.want_fills {
        w(
            "bf.tsv",
            tsv(
                &[
                    "w", "coin", "vid", "sd", "rung", "t_in", "p_in", "t_out", "p_out", "how",
                    "net", "level", "centre",
                ],
                st.bf.iter().map(|r| r.to_vec()),
            ),
        )?;
    }
    let mut text = String::new();
    let (mut h_ok, mut t_ok) = (0usize, 0usize);
    for r in &rows {
        if r.status == 0 {
            if r.fam == 0 {
                h_ok += 1;
            } else {
                t_ok += 1;
            }
        }
    }
    let _ = writeln!(
        text,
        "coins {}, window rows {} (history status 0: {}, armed status 0: {})",
        coins.len(),
        rows.len(),
        h_ok,
        t_ok
    );
    let _ = writeln!(
        text,
        "armed windows of the main selector {}, decided {} (stood aside {}), run {} windows, variants {:?}; not decided {}",
        st.n_armed,
        st.n_decided,
        st.n_decided - st.n_run,
        st.n_run,
        st.variants,
        st.skipped.iter().filter(|r| r.get(6).is_some_and(|&x| x > 0.5)).count()
    );
    let _ = writeln!(
        text,
        "frozen {}, skipped {}, base fills of the frozen variant {}",
        st.frozen.len(),
        st.skipped.len(),
        st.bf.len()
    );
    let _ = writeln!(
        text,
        "wall: inputs {:.1} s, coin jobs {:.1} s ({} threads), total {:.1} s",
        t_read,
        t_jobs - t_read,
        o.threads.max(1),
        t0.elapsed().as_secs_f64()
    );
    w("summary.txt", text.clone())?;
    Ok(Summary { text, sets: st })
}

/// Epoch day of `YYYY-MM-DD`.
pub fn epoch_day(date: &str) -> Result<i64> {
    let d = chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .with_context(|| format!("date {date}"))?;
    let e = chrono::NaiveDate::from_ymd_opt(1970, 1, 1).context("epoch")?;
    Ok((d - e).num_days())
}
