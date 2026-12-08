//! `alpha pump rl2`: arms (RL seeds on real / placebo predictions, rules, keyed RND) over every decision point, run in parallel
//! (one thread per arm), their outputs under `--out/<arm>/`.

#![allow(clippy::needless_range_loop)]

use super::env::Env;
use super::gemm::gemm_nn;
use super::net::{self, Adam, HeadTab, Net, Work};
use super::rules::{keyed_unif, Marginals, Rule};
use super::sweep::{
    calib_line, calibration_gate, fill_line, hourly_line, kind_header, round_line, run_arm,
    usage_csv, ArmCfg, ArmOut, CALIB_HEADER, FILLS_HEADER, HOURLY_HEADER, ROUNDS_HEADER, TM_NAMES,
};
use super::sweep::{cpu, train_step, Batch, StepBufs};
use super::{BATCH, DIMS, HID, N_DIM, N_IN, N_MKT, N_OUT_PAD, N_PRED};
use crate::pump::cli::{pass, StreamArgs};
use crate::pump::pass::{Decisions, NF};
use crate::pump::runs::Rng;
use anyhow::{bail, Context, Result};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;

#[derive(Debug, clap::Args)]
pub struct Rl2Args {
    #[command(flatten)]
    pub s: StreamArgs,
    #[arg(long)]
    pub out: PathBuf,
    /// Market predictions of the real models (f32 LE, n_dec × 19, row-major, NaN before the first fit).
    #[arg(long)]
    pub mpreds: Option<PathBuf>,
    #[arg(long)]
    pub mpreds_placebo: Option<PathBuf>,
    /// R_60m q0.5 predictions (f32 LE, n_dec × 1): used only by greedy-median, never a policy input.
    #[arg(long)]
    pub mpreds_r60: Option<PathBuf>,
    #[arg(long)]
    pub mpreds_r60_placebo: Option<PathBuf>,
    /// SYNTHETIC predictions (a function of the 5-minute return and keyed noise): for timing and tests only.
    #[arg(long)]
    pub synthetic: bool,
    #[arg(long, default_value = "965,966,967,968,969")]
    pub seeds: String,
    /// Arms: rl, placebo, rules (hold, long, short, mom, mr, gm), rnd (needs the usage of the rl arms in --out).
    #[arg(long, default_value = "rl")]
    pub arms: String,
    /// Arms run at the same time (one thread each).
    #[arg(long, default_value_t = 7)]
    pub threads: usize,
    #[arg(long, default_value_t = 200)]
    pub rnd_seeds: usize,
    /// Only the first N decision points (speed slices).
    #[arg(long)]
    pub max_points: Option<usize>,
    /// Do not merge identical sessions (the exactness gate).
    #[arg(long)]
    pub no_merge: bool,
    #[arg(long, default_value_t = 0)]
    pub log_every: usize,
    /// Keep every round's weights on disk.
    #[arg(long)]
    pub save_weights: bool,
    /// Transfer (amendment 14): the out dir of a finished run on another pump; each rl_<seed> / pl_<seed> arm starts from
    /// that run's `<arm>/final_net.bin` (online and target net) and keeps learning. Rules and RND arms are unaffected.
    #[arg(long)]
    pub init_net: Option<PathBuf>,
}

/// The final weights of a finished arm (`final_net.bin`, f32 LE, N_PARAM values).
pub fn load_net(path: &Path) -> Result<Vec<f32>> {
    let b = std::fs::read(path).with_context(|| path.display().to_string())?;
    if b.len() != net::N_PARAM * 4 {
        bail!(
            "{}: {} bytes, expected {}",
            path.display(),
            b.len(),
            net::N_PARAM * 4
        );
    }
    let w: Vec<f32> = b
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    if w.iter().any(|v| !v.is_finite()) {
        bail!("{}: non-finite weights", path.display());
    }
    Ok(w)
}

fn read_col(path: &Path, n: usize) -> Result<Vec<f32>> {
    let b = std::fs::read(path).with_context(|| path.display().to_string())?;
    if b.len() != n * 4 {
        bail!(
            "{}: {} bytes, expected {} (n {} × 4)",
            path.display(),
            b.len(),
            n * 4,
            n
        );
    }
    Ok(b.chunks_exact(4)
        .map(|c| f32::from_le_bytes(c.try_into().expect("4")))
        .collect())
}

fn read_preds(path: &Path, n: usize) -> Result<Vec<f32>> {
    let b = std::fs::read(path).with_context(|| path.display().to_string())?;
    if b.len() != n * N_PRED * 4 {
        bail!(
            "{}: {} bytes, expected {} (n {} × {} × 4)",
            path.display(),
            b.len(),
            n * N_PRED * 4,
            n,
            N_PRED
        );
    }
    Ok(b.chunks_exact(4)
        .map(|c| f32::from_le_bytes(c.try_into().expect("4")))
        .collect())
}

/// SYNTHETIC predictions: noise plus a share of the 5-minute return in σ5 units; NaN before the first 300 decisions.
pub fn synthetic_preds(dec: &Decisions, n: usize, key: u64) -> Vec<f32> {
    let mut v = vec![f32::NAN; n * N_PRED];
    for d in 300.min(n)..n {
        let ret5 = dec.feat[d * NF + 3];
        let s = (dec.sigma5[d] as f64).max(0.002);
        let z = if ret5.is_finite() {
            ret5 as f64 / s
        } else {
            0.0
        };
        for k in 0..N_PRED {
            let noise = (keyed_unif(key, d as u64, k as u64) - 0.5) * 2.0;
            v[d * N_PRED + k] = (0.4 * z * if k % 3 == 0 { -1.0 } else { 1.0 } + noise) as f32;
        }
    }
    v
}

fn write_outputs(dir: &Path, o: &ArmOut, t: &[i64]) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    let mut s = format!(
        "d,t_ns,usd,deaths,fills,trips,liqs,first_death_ns,maxdd,min_x,usd_mkt,usd_out,lev_raised,lev_capped,{}\n",
        kind_header()
    );
    for (d, g) in o.starts.iter().enumerate() {
        let _ = write!(
            s,
            "{},{},{:.6},{},{},{},{},{},{:.4},{:.4},{:.2},{:.2},{},{}",
            d,
            t[d],
            g.d_eq,
            g.deaths,
            g.fills,
            g.trips,
            g.liqs,
            g.first_death,
            g.maxdd,
            g.mn,
            g.usd_mkt,
            g.usd_out,
            g.lev_raised,
            g.lev_capped
        );
        for k in g.kind_pnl {
            let _ = write!(s, ",{k:.4}");
        }
        s.push('\n');
    }
    std::fs::write(dir.join("sessions.csv"), s)?;
    let mut s = String::from(FILLS_HEADER);
    for f in &o.stream {
        s.push_str(&fill_line(f));
    }
    std::fs::write(dir.join("stream_fills.csv"), s)?;
    let mut s = String::from(HOURLY_HEADER);
    for h in &o.hourly {
        s.push_str(&hourly_line(h));
    }
    std::fs::write(dir.join("stream_hourly.csv"), s)?;
    let mut s = String::from(ROUNDS_HEADER);
    for r in &o.rounds {
        s.push_str(&round_line(r));
    }
    std::fs::write(dir.join("rounds.csv"), s)?;
    let s = usage_csv(&o.usage);
    std::fs::write(dir.join("usage.csv"), s)?;
    let mut s = String::from(CALIB_HEADER);
    for c in &o.calib {
        s.push_str(&calib_line(c));
    }
    std::fs::write(dir.join("calib.csv"), s)?;
    if let Some(w) = &o.final_net {
        let mut b = Vec::with_capacity(w.len() * 4);
        for v in w {
            b.extend_from_slice(&v.to_le_bytes());
        }
        std::fs::write(dir.join("final_net.bin"), b)?;
    }
    let tm = &o.timing;
    let mut s = String::new();
    let _ = writeln!(s, "points {} cpu_s {:.1}", tm.points, tm.cpu_s);
    let _ = writeln!(
        s,
        "class_steps {} unmerged_steps {} merge_ratio {:.2} mean_classes {:.1}",
        tm.cls_steps,
        tm.unmerged_steps,
        tm.unmerged_steps as f64 / tm.cls_steps.max(1) as f64,
        tm.cls_steps as f64 / tm.points.max(1) as f64
    );
    let _ = writeln!(
        s,
        "rollout_steps {} grad_steps {}",
        tm.roll_steps, tm.grad_steps
    );
    let _ = writeln!(s, "obs_rows {} distinct_rows {}", tm.rows, tm.uniq_rows);
    for (k, name) in TM_NAMES.iter().enumerate() {
        let _ = writeln!(s, "phase_{name}_s {:.2}", tm.s[k]);
    }
    let _ = writeln!(
        s,
        "stream: deaths {} fills {} (chain check {})",
        o.stream_own.deaths,
        o.stream_own.fills,
        (o.stream_own.d_eq - o.stream_seg.d_eq).abs() < 1e-6
    );
    std::fs::write(dir.join("timing.txt"), s)?;
    Ok(())
}

fn load_marginals(out: &Path, seeds: &[u64], n_hours: usize) -> Result<Marginals> {
    let mut usage: Vec<[Vec<u64>; N_DIM]> = (0..n_hours)
        .map(|_| std::array::from_fn(|d| vec![0u64; DIMS[d]]))
        .collect();
    let mut found = 0;
    for sd in seeds {
        let p = out.join(format!("rl_{sd}")).join("usage.csv");
        let Ok(txt) = std::fs::read_to_string(&p) else {
            continue;
        };
        found += 1;
        for l in txt.lines().skip(1) {
            let f: Vec<&str> = l.split(',').collect();
            let (h, dim, k, c): (usize, usize, usize, u64) =
                (f[0].parse()?, f[1].parse()?, f[2].parse()?, f[3].parse()?);
            if h < usage.len() {
                usage[h][dim][k] += c;
            }
        }
    }
    if found == 0 {
        bail!("RND needs usage.csv of the rl arms in {}", out.display());
    }
    Ok(Marginals::from_usage(&usage))
}

/// 99th percentile of the 1-minute adverse mark move over the window, in bps of the mark at the start of each second: for a long the
/// largest fall within the next 60 s, for a short the largest rise (the exploit audit's "2 × p99 adverse move" reference). Returns
/// (pooled over both directions, long, short, number of start seconds).
pub fn adverse_p99_bps(m: &crate::pump::pass::Market, t0: i64, t1: i64) -> (f64, f64, f64, usize) {
    let ns = m.msec_hi.len();
    if ns < 61 {
        return (0.0, 0.0, 0.0, 0);
    }
    let (s0, s1) = (m.sec_of(t0), m.sec_of(t1).min(ns).saturating_sub(60));
    let (mut lo_v, mut sh_v) = (Vec::new(), Vec::new());
    for s in s0..s1 {
        let p0 = m.mark_before(m.sec0 + s as i64 * 1_000_000_000) as f64;
        if p0 <= 0.0 {
            continue;
        }
        let (mut mn, mut mx) = (i64::MAX, i64::MIN);
        for k in s..s + 60 {
            if m.msec_hi[k] != i64::MIN {
                mx = mx.max(m.msec_hi[k]);
                mn = mn.min(m.msec_lo[k]);
            }
        }
        if mx == i64::MIN {
            continue;
        }
        lo_v.push(((p0 - mn as f64).max(0.0) / p0 * 1e4).max(0.0));
        sh_v.push(((mx as f64 - p0).max(0.0) / p0 * 1e4).max(0.0));
    }
    let q99 = |v: &mut Vec<f64>| -> f64 {
        if v.is_empty() {
            return 0.0;
        }
        v.sort_by(|a, b| a.total_cmp(b));
        v[((v.len() - 1) as f64 * 0.99).round() as usize]
    };
    let n = lo_v.len();
    let (l, sh) = (q99(&mut lo_v.clone()), q99(&mut sh_v.clone()));
    let mut both = lo_v;
    both.extend(sh_v);
    (q99(&mut both), l, sh, n)
}

pub fn rl2_cmd(a: Rl2Args) -> Result<()> {
    let t_all = Instant::now();
    std::fs::create_dir_all(&a.out)?;
    let (p, _w0, w1) = pass(&a.s)?;
    let n_all = p.dec.t.len();
    let w1_eff = match a.max_points {
        Some(m) if m < n_all => p.dec.t[m],
        _ => w1,
    };
    let e = Env::new(&p.mk, &p.dec, w1_eff, a.s.step_e8 as f64);
    let n = e.n();
    {
        let (p99, pl, ps, nw) = adverse_p99_bps(&p.mk, e.pts[0].t, w1_eff);
        let js = format!(
            "{{\n  \"p99_adverse_bps\": {p99:.3},\n  \"p99_adverse_long_bps\": {pl:.3},\n  \"p99_adverse_short_bps\": {ps:.3},\n  \"windows\": {nw},\n  \"definition\": \"p99 over the start seconds of W of the largest 1-minute adverse mark move (long: fall, short: rise) in bps of the mark at the start; pooled = both directions\"\n}}\n"
        );
        std::fs::write(a.out.join("adverse.json"), js)?;
    }
    eprintln!(
        "rl2: {} decision points (of {}), tick {} e8, W end {}",
        n, n_all, a.s.step_e8, w1_eff
    );
    let (preds, preds_pl) = if a.synthetic {
        eprintln!("rl2: SYNTHETIC predictions (timing and tests only)");
        (
            synthetic_preds(&p.dec, n, 11),
            synthetic_preds(&p.dec, n, 22),
        )
    } else {
        let f = a.mpreds.as_ref().context("--mpreds (or --synthetic)")?;
        let pl = match &a.mpreds_placebo {
            Some(x) => read_preds(x, n_all)?[..n * N_PRED].to_vec(),
            None => Vec::new(),
        };
        (read_preds(f, n_all)?[..n * N_PRED].to_vec(), pl)
    };
    // R_60m predictions for greedy-median (never a policy input)
    let (r60, r60_pl) = if a.synthetic {
        let f = |v: &[f32]| -> Vec<f32> {
            (0..n)
                .map(|d| v[d * N_PRED + 7] - v[d * N_PRED + 10])
                .collect()
        };
        (f(&preds), f(&preds_pl))
    } else {
        let one = |x: &Option<PathBuf>| -> Result<Vec<f32>> {
            match x {
                Some(f) => Ok(read_col(f, n_all)?[..n].to_vec()),
                None => Ok(Vec::new()),
            }
        };
        (one(&a.mpreds_r60)?, one(&a.mpreds_r60_placebo)?)
    };
    let seeds: Vec<u64> = a
        .seeds
        .split(',')
        .filter_map(|x| x.trim().parse().ok())
        .collect();
    let want: Vec<String> = a.arms.split(',').map(|x| x.trim().to_string()).collect();
    let n_hours = ((e.pts[n - 1].t - e.pts[0].t) / 3_600_000_000_000) as usize + 2;
    let merge = !a.no_merge;
    let wdir = |name: &str| -> Option<PathBuf> {
        if a.save_weights {
            let d = a.out.join(name);
            let _ = std::fs::create_dir_all(&d);
            Some(d)
        } else {
            None
        }
    };
    // stage 1: rl, placebo, rules; stage 2: rnd
    let mut jobs: Vec<(String, ArmCfg, bool)> = Vec::new(); // (name, cfg, placebo preds)
                                                            // transfer (amendment 14): the final nets of the source run, loaded up front (a missing arm is an error)
    let mut inits: std::collections::HashMap<String, Arc<Vec<f32>>> =
        std::collections::HashMap::new();
    if let Some(src) = &a.init_net {
        for (arm, pre) in [("rl", "rl"), ("placebo", "pl")] {
            if want.iter().any(|x| x == arm) {
                for &sd in &seeds {
                    let name = format!("{pre}_{sd}");
                    let w = load_net(&src.join(&name).join("final_net.bin"))?;
                    eprintln!(
                        "rl2: {name} starts from {}",
                        src.join(&name).join("final_net.bin").display()
                    );
                    inits.insert(name, Arc::new(w));
                }
            }
        }
    }
    let mut mk =
        |name: String, seed: u64, rule: Option<Rule>, marg: Option<Arc<Marginals>>, pl: bool| {
            let init = if rule.is_none() && marg.is_none() {
                inits.get(&name).cloned()
            } else {
                None
            };
            let sw = if rule.is_none() { wdir(&name) } else { None };
            let live = if rule.is_none() {
                Some(a.out.join(&name))
            } else {
                None
            };
            jobs.push((
                name.clone(),
                ArmCfg {
                    name,
                    seed,
                    rule,
                    merge,
                    marg,
                    save_weights: sw,
                    live_dir: live,
                    force_net: false,
                    init_net: init,
                },
                pl,
            ));
        };
    if want.iter().any(|x| x == "rl") {
        for &sd in &seeds {
            mk(format!("rl_{sd}"), sd, None, None, false);
        }
    }
    if want.iter().any(|x| x == "placebo") {
        if preds_pl.is_empty() {
            bail!("placebo arms need --mpreds-placebo");
        }
        for &sd in &seeds {
            mk(format!("pl_{sd}"), sd, None, None, true);
        }
    }
    if want.iter().any(|x| x == "rules") {
        for (nm, r) in [
            ("hold", Rule::Hold),
            ("long", Rule::Long),
            ("short", Rule::Short),
            ("mom", Rule::Mom),
            ("mr", Rule::Mr),
            ("gm", Rule::GreedyMedian),
        ] {
            if r == Rule::GreedyMedian && r60.is_empty() {
                eprintln!("rl2: greedy-median needs --mpreds-r60; the arm is skipped");
                continue;
            }
            mk(nm.to_string(), 0, Some(r), None, false);
        }
        if !r60_pl.is_empty() {
            mk("gm_pl".to_string(), 0, Some(Rule::GreedyMedian), None, true);
        }
    }
    let run_jobs = |jobs: Vec<(String, ArmCfg, bool)>| -> Result<()> {
        let next = AtomicUsize::new(0);
        let jobs: Vec<std::sync::Mutex<Option<(String, ArmCfg, bool)>>> = jobs
            .into_iter()
            .map(|j| std::sync::Mutex::new(Some(j)))
            .collect();
        let err: std::sync::Mutex<Option<anyhow::Error>> = std::sync::Mutex::new(None);
        std::thread::scope(|sc| {
            for _ in 0..a.threads.max(1).min(jobs.len().max(1)) {
                sc.spawn(|| loop {
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    if i >= jobs.len() {
                        break;
                    }
                    let (name, cfg, pl) = jobs[i].lock().expect("lock").take().expect("job");
                    let t0 = Instant::now();
                    let pr: &[f32] = if pl { &preds_pl } else { &preds };
                    let r6: &[f32] = if pl { &r60_pl } else { &r60 };
                    let out = run_arm(&e, &p.dec, pr, r6, cfg, a.log_every);
                    if let Err(x) = write_outputs(&a.out.join(&name), &out, &p.dec.t) {
                        *err.lock().expect("lock") = Some(x);
                    }
                    let tm = &out.timing;
                    eprintln!(
                        "arm {name}: {:.0} s; classes/point {:.1}, merge ×{:.1}, rounds {}, deaths of the stream {}",
                        t0.elapsed().as_secs_f64(),
                        tm.cls_steps as f64 / tm.points.max(1) as f64,
                        tm.unmerged_steps as f64 / tm.cls_steps.max(1) as f64,
                        out.rounds.len(),
                        out.stream_own.deaths
                    );
                    if !out.calib.is_empty() {
                        let g = calibration_gate(&out.calib);
                        eprintln!(
                            "arm {name}: calibration gate: rounds {}, last half n {}; (1) bias {:.4} sd {:.4} |bias|/sd {:.3} {}; (2) range of mean Q {:.4} / sd {:.3} {}; (3) rho_hat {:.6} rho {:.6} se {:.6} z {:.2} (rounds within 2 se: {}/{}) {}; (4) f_level max {:.4} mean {:.4} {}; ALL {}",
                            g.rounds, g.last_half_n, g.bias, g.sd, g.ratio, g.pass1, g.q_range, g.range_ratio, g.pass2,
                            g.rho_hat, g.rho, g.se, g.z, g.rounds_within_2se, g.rounds - g.rounds / 2, g.pass3,
                            g.f_level_max, g.f_level_mean, g.pass4, g.pass
                        );
                    }
                });
            }
        });
        match err.into_inner().expect("lock") {
            Some(x) => Err(x),
            None => Ok(()),
        }
    };
    run_jobs(jobs)?;
    if want.iter().any(|x| x == "rnd") {
        let marg = Arc::new(load_marginals(&a.out, &seeds, n_hours)?);
        let mut jobs2: Vec<(String, ArmCfg, bool)> = Vec::new();
        for k in 0..a.rnd_seeds {
            let sd = 1_000_000 + k as u64;
            jobs2.push((
                format!("rnd_{k}"),
                ArmCfg {
                    name: format!("rnd_{k}"),
                    seed: sd,
                    rule: Some(Rule::Rnd(sd)),
                    merge,
                    marg: Some(marg.clone()),
                    save_weights: None,
                    live_dir: None,
                    force_net: false,
                    init_net: None,
                },
                false,
            ));
        }
        run_jobs(jobs2)?;
    }
    eprintln!("rl2: done in {:.0} s", t_all.elapsed().as_secs_f64());
    Ok(())
}

#[derive(Debug, clap::Args)]
pub struct BenchArgs {
    #[arg(long, default_value_t = 20)]
    pub steps: usize,
}

/// Kernel and gradient-step speed on random data (no stream): CPU seconds of this thread.
pub fn bench_cmd(a: BenchArgs) -> Result<()> {
    let mut r = Rng(1);
    let mut rv = |n: usize| -> Vec<f32> { (0..n).map(|_| (r.unif() * 2.0 - 1.0) as f32).collect() };
    let (h, w) = (rv(BATCH * HID), rv(HID * HID));
    let mut c = vec![0f32; BATCH * HID];
    let reps = 30;
    let t = cpu();
    for _ in 0..reps {
        gemm_nn(BATCH, HID, HID, &h, HID, &w, HID, &mut c, HID, false);
    }
    let dt = cpu() - t;
    println!(
        "gemm_nn {}x{}x{}: {:.2} ms, {:.1} GMAC/s",
        BATCH,
        HID,
        HID,
        dt / reps as f64 * 1e3,
        (reps * BATCH * HID * HID) as f64 / dt / 1e9
    );
    let mut rng = Rng(5);
    let mut net = Net::new(&mut rng);
    let target = net.clone();
    let tab = HeadTab::new(&target.p);
    let mut adam = Adam::new();
    let mut bufs = StepBufs::default();
    let x = rv(BATCH * N_IN);
    let x2 = rv(BATCH * N_IN);
    let acts: Vec<[u8; N_DIM]> = (0..BATCH)
        .map(|i| std::array::from_fn(|d| ((i * 31 + d * 17) % DIMS[d]) as u8))
        .collect();
    let gret: Vec<f32> = (0..BATCH).map(|i| (i % 7) as f32 * 0.01).collect();
    let nstep = vec![32f32; BATCH];
    let b = Batch {
        x: &x,
        x2: &x2,
        acts: &acts,
        gret: &gret,
        nstep: &nstep,
        rho: 0.0004,
        f_level: 0.05,
    };
    let mut tm = [0f64; 6];
    for _ in 0..2 {
        train_step(&mut net, &target, &tab, &mut adam, &b, &mut bufs, &mut tm);
    }
    tm = [0.0; 6];
    let t = cpu();
    for _ in 0..a.steps {
        train_step(&mut net, &target, &tab, &mut adam, &b, &mut bufs, &mut tm);
    }
    let dt = cpu() - t;
    let mac = (BATCH * (N_IN * HID + HID * HID + HID * 93)) as f64 * 1.0; // one full forward of the batch
    println!(
        "gradient step (batch {}): {:.1} ms; stages ms: fwd online x2 {:.1}, target trunk {:.1}, online trunk {:.1}, td {:.1}, backward {:.1}, adam {:.1}",
        BATCH,
        dt / a.steps as f64 * 1e3,
        tm[0] / a.steps as f64 * 1e3,
        tm[1] / a.steps as f64 * 1e3,
        tm[2] / a.steps as f64 * 1e3,
        tm[3] / a.steps as f64 * 1e3,
        tm[4] / a.steps as f64 * 1e3,
        tm[5] / a.steps as f64 * 1e3
    );
    println!(
        "  = {:.0} M MAC of full forward per step-equivalent",
        mac / 1e6
    );
    // row forward (evaluation / rollouts): 192-row chunks with a shared market part
    let mkt = rv(N_MKT);
    let mut wk = Work::default();
    let rows = 192;
    let t = cpu();
    let n_rep = 2000;
    for _ in 0..n_rep {
        net::forward_shared(&net.p, &mkt, &x[..rows * N_IN], rows, &mut wk);
        let _ = net::greedy(&wk.o[..N_OUT_PAD]);
    }
    let dt = cpu() - t;
    println!(
        "forward_shared: {:.2} us per row (chunks of {})",
        dt / (n_rep * rows) as f64 * 1e6,
        rows
    );
    Ok(())
}
