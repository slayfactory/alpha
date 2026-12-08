//! `alpha pump build|runs` (TK-965).
//! build: one pass over `<stream>/*.evc.zst` → `<out>/decisions.bin`, `labels.bin` (90 templates × 2 sides), `events.csv`.
//! runs: the same pass + labels of the frames' templates + `preds.bin` / `preds_placebo.bin` (Python) → `runs.csv`,
//! `trades_<variant>.csv` (immortal stream from the first start point), `eq_<variant>.csv`, `cand_scores.csv`.

use super::cache;
use super::io;
use super::label::templates;
use super::mlabel;
use super::pass::{Cfg, Pass, NF, NS_MIN};
use super::rl;
use super::runs::{
    self, candidates, frame, frame_a, hold, Chooser, Ctx, FixedPolicy, ModelPolicy, Preds,
    RndPolicy, RunRes, Scores, SideMode, TradeRec,
};
use anyhow::{Context, Result};
use clap::Subcommand;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Debug, Subcommand)]
pub enum PumpCommand {
    /// Decision points, features and labels of every template.
    Build {
        #[command(flatten)]
        s: StreamArgs,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 7)]
        threads: usize,
    },
    /// Market labels of amendment 8 (§1): decisions.bin + mlabels.bin.
    Mlabels {
        #[command(flatten)]
        s: StreamArgs,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 7)]
        threads: usize,
    },
    /// Roguelike runs: B, A, LONG, SHORT, MOM, MR, RND, PLACEBO, HOLD.
    Runs {
        #[command(flatten)]
        s: StreamArgs,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        preds: PathBuf,
        #[arg(long)]
        placebo: PathBuf,
        #[arg(long, default_value_t = 7)]
        threads: usize,
        #[arg(long, default_value_t = 200)]
        rnd_seeds: usize,
        #[arg(long, default_value_t = 300.0)]
        death: f64,
        /// Arms to compute: B (with A, LONG, SHORT, MOM, MR, PLACEBO, RND, HOLD), RLA, RLC (comma list).
        #[arg(long, default_value = "B")]
        arms: String,
        /// RL seeds (PS-1253: 965–969).
        #[arg(long, default_value = "965,966,967,968,969")]
        rl_seeds: String,
    },
    /// Amendment 8 (PS-1258): the learned policy over every lever, dense evaluation, nulls.
    Rl2(super::policy::run::Rl2Args),
    /// Kernel and gradient-step speed of the policy network on random data.
    Rl2Bench(super::policy::run::BenchArgs),
}

#[derive(Debug, clap::Args)]
pub struct StreamArgs {
    #[arg(long)]
    pub stream: PathBuf,
    /// W start / end, UTC `YYYY-MM-DDTHH:MM`.
    #[arg(long)]
    pub w0: String,
    #[arg(long)]
    pub w1: String,
    #[arg(long)]
    pub step_e8: i64,
    #[arg(long)]
    pub levels: usize,
}

fn ns(s: &str) -> Result<i64> {
    let t = chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M")
        .with_context(|| format!("time {s}"))?;
    Ok(t.and_utc().timestamp() * 1_000_000_000)
}

pub fn pass(s: &StreamArgs) -> Result<(Pass, i64, i64)> {
    let (w0, w1) = (ns(&s.w0)?, ns(&s.w1)?);
    let t = Instant::now();
    let mk_cfg = || Cfg {
        w0_ns: w0,
        w1_ns: w1,
        step_e8: s.step_e8,
        n_levels: s.levels,
    };
    // Pass cache (TK-965): `<stream>/pass-<key hash>.bin`, or PUMP_PASS_CACHE=<file>; PUMP_NO_PASS_CACHE=1 turns it off.
    let use_cache = std::env::var_os("PUMP_NO_PASS_CACHE").is_none();
    let key = cache::cache_key(&s.stream, &mk_cfg())?;
    let cpath = std::env::var_os("PUMP_PASS_CACHE")
        .map(PathBuf::from)
        .unwrap_or_else(|| cache::cache_path(&s.stream, &key));
    let loaded = if use_cache {
        cache::load(&cpath, &key, mk_cfg())?
    } else {
        None
    };
    let p = match loaded {
        Some(p) => {
            eprintln!(
                "pass cache {}: loaded in {:.1} s",
                cpath.display(),
                t.elapsed().as_secs_f64()
            );
            p
        }
        None => {
            let mut p = Pass::new(mk_cfg());
            p.run_dir(&s.stream)?;
            eprintln!(
                "pass computed in {:.1} s (CPU s: pass thread {:.1}, merge thread {:.1}, decode+sort workers {:.1})",
                t.elapsed().as_secs_f64(),
                p.stage_cpu[0],
                p.stage_cpu[1],
                p.stage_cpu[2]
            );
            if use_cache {
                let ts = Instant::now();
                match cache::save(&cpath, &key, &p) {
                    Ok(()) => eprintln!(
                        "pass cache {}: saved in {:.1} s",
                        cpath.display(),
                        ts.elapsed().as_secs_f64()
                    ),
                    Err(e) => eprintln!("pass cache not saved: {e:#}"),
                }
            }
            p
        }
    };
    eprintln!(
        "pass: {} trades, {} book msgs, {} ladders ({} entries), {} decisions, breaks {}, crossed {}, late {}, top equal/better/deeper {:?}, {:.1} s",
        p.mk.tr_ts.len(),
        p.mk.b_ts.len(),
        p.mk.lad_na.len(),
        p.mk.lad.len(),
        p.dec.t.len(),
        p.book.breaks,
        p.book.crossed,
        p.late,
        p.top_check,
        t.elapsed().as_secs_f64()
    );
    let mut by_type = [0u64; 12];
    for &ty in &p.dec.etype {
        by_type[ty as usize] += 1;
    }
    eprintln!(
        "events raw {:?}, decisions by type {:?}",
        p.dec.event_counts, by_type
    );
    for (name, r) in ["all", "E3 window", "<= $5k"].iter().zip(p.fill_bias) {
        let n = r[0].max(1.0);
        let m = r[1] / n;
        let sd = (r[2] / n - m * m).max(0.0).sqrt();
        eprintln!(
            "fill bias {name}: n {:.0}, mean {:+.3} bps, sd {:.3}, se {:.4}",
            r[0],
            m,
            sd,
            sd / n.sqrt()
        );
    }
    eprintln!(
        "fill bias skipped {}, dropped trade rows (price or qty ≤ 0) {}",
        p.fill_bias_skip, p.bad_trades
    );
    Ok((p, w0, w1))
}

pub fn dispatch(cmd: PumpCommand) -> Result<()> {
    match cmd {
        PumpCommand::Rl2(a) => super::policy::run::rl2_cmd(a),
        PumpCommand::Rl2Bench(a) => super::policy::run::bench_cmd(a),
        PumpCommand::Build { s, out, threads } => build(&s, &out, threads),
        PumpCommand::Mlabels { s, out, threads } => mlabels_cmd(&s, &out, threads),
        PumpCommand::Runs {
            s,
            out,
            preds,
            placebo,
            threads,
            rnd_seeds,
            death,
            arms,
            rl_seeds,
        } => {
            let arms: Vec<String> = arms.split(',').map(|x| x.trim().to_string()).collect();
            let seeds: Vec<u64> = rl_seeds
                .split(',')
                .filter_map(|x| x.trim().parse().ok())
                .collect();
            runs_cmd(
                &s, &out, &preds, &placebo, threads, rnd_seeds, death, &arms, &seeds,
            )
        }
    }
}

fn build(s: &StreamArgs, out: &Path, threads: usize) -> Result<()> {
    std::fs::create_dir_all(out)?;
    let (p, _w0, w1) = pass(s)?;
    io::write_decisions(&out.join("decisions.bin"), &p.dec, NF)?;
    let mut ev = String::from("etype,count\n");
    for (k, c) in p.dec.event_counts.iter().enumerate() {
        let _ = writeln!(ev, "{k},{c}");
    }
    std::fs::write(out.join("events.csv"), ev)?;
    let t = Instant::now();
    let mut ctx = Ctx::new(&p.mk, &p.dec, w1);
    let nt = ctx.tmpls.len();
    // only the templates of the 128 candidate frames + A (PS-1251 §5); the other models stay empty (NaN)
    let need = needed_templates();
    std::fs::write(
        out.join("models.txt"),
        need.iter()
            .flat_map(|k| [2 * k, 2 * k + 1])
            .map(|m| m.to_string())
            .collect::<Vec<_>>()
            .join(","),
    )?;
    let mut outs = Vec::with_capacity(2 * nt);
    for k in 0..nt {
        if need.contains(&k) {
            ctx.fill_template(k, threads);
            let [l, sh] = std::mem::take(&mut ctx.outs[k]);
            outs.push(l);
            outs.push(sh);
        } else {
            outs.push(vec![None; ctx.n()]);
            outs.push(vec![None; ctx.n()]);
        }
    }
    io::write_labels(&out.join("labels.bin"), &outs)?;
    eprintln!(
        "labels: {} templates × 2 × {} decisions, {:.1} s",
        nt,
        ctx.n(),
        t.elapsed().as_secs_f64()
    );
    Ok(())
}

/// `pump mlabels`: the pass, decisions.bin and the 11 market labels of every decision (amendment 8 §1).
fn mlabels_cmd(s: &StreamArgs, out: &Path, threads: usize) -> Result<()> {
    std::fs::create_dir_all(out)?;
    let (p, _w0, w1) = pass(s)?;
    io::write_decisions(&out.join("decisions.bin"), &p.dec, NF)?;
    let t = Instant::now();
    let o = mlabel::compute(&p.mk, &p.dec, w1, threads);
    io::write_mlabels(&out.join("mlabels.bin"), &o)?;
    let cnt = |m: u8| o.flags.iter().filter(|&&f| f & m != 0).count();
    eprintln!(
        "mlabels: {} decisions × {} labels, {:.1} s; p0 from last trade {}, no trade before next decision {}, no price {}",
        o.n,
        mlabel::N_ML,
        t.elapsed().as_secs_f64(),
        cnt(mlabel::F_MID_TRADE),
        cnt(mlabel::F_ND_EMPTY),
        cnt(mlabel::F_NO_PRICE)
    );
    for (k, name) in mlabel::ML_NAMES.iter().enumerate() {
        let cens = o.close[k]
            .iter()
            .filter(|&&c| c == mlabel::NO_CLOSE)
            .count();
        eprintln!("  {name}: censored {cens} of {}", o.n);
    }
    Ok(())
}

/// Templates of the 128 candidate frames + frame A, sorted.
fn needed_templates() -> Vec<usize> {
    let mut need: Vec<usize> = candidates().into_iter().map(|id| frame(id).tmpl).collect();
    need.push(frame_a().tmpl);
    need.sort_unstable();
    need.dedup();
    need
}

/// Deviation 08.12 (critic): 40 matched RND series per RL seed (200 per arm); B keeps `--rnd-seeds` (200).
const RL_RND_SEEDS: usize = 40;

const RUN_HDR: &str = "variant,seed,start_ns,pnl,lives,first_death_ns,trades,entries_long,expo_h,max_dd,third1,third2,third3
";

fn run_row(rows: &mut String, v: &str, seed: u64, r: &RunRes) {
    let _ = writeln!(
        rows,
        "{},{},{},{:.4},{},{},{},{},{:.4},{:.4},{:.4},{:.4},{:.4}",
        v,
        seed,
        r.start_ns,
        r.pnl,
        r.lives,
        r.first_death_ns,
        r.trades,
        r.entries_long,
        r.expo_h,
        r.max_dd,
        r.thirds[0],
        r.thirds[1],
        r.thirds[2]
    );
}

fn eq_csv(path: &Path, res: &[RunRes]) -> Result<()> {
    let mut eq = String::new();
    for r in res {
        let _ = writeln!(
            eq,
            "{},{}",
            r.start_ns,
            r.eq_hourly
                .iter()
                .map(|x| format!("{x:.2}"))
                .collect::<Vec<_>>()
                .join(",")
        );
    }
    std::fs::write(path, eq)?;
    Ok(())
}

/// One RL arm (RLA / RLC): per seed the learner, its PLACEBO (rewards permuted), and the baselines matched to the RL runs
/// (LONG / SHORT / MOM / MR at the RL entries, RND hour- and side-matched); rows → `rl_<ARM>.csv`.
#[allow(clippy::too_many_arguments)]
fn rl_arm(
    ctx: &Ctx,
    arm: &str,
    starts: &[(usize, i64)],
    preds: &Preds,
    sc: &Scores,
    death: f64,
    threads: usize,
    rnd_seeds: usize,
    seeds: &[u64],
    tb: [i64; 2],
    out: &Path,
) -> Result<()> {
    let c = arm == "RLC";
    let mut rows = String::from(RUN_HDR);
    for &seed in seeds {
        for placebo in [false, true] {
            let t = Instant::now();
            let cfg = rl::ArmCfg {
                c: if c { Some((preds, sc)) } else { None },
                seed,
                placebo,
                death,
                threads,
                thirds: tb,
                round_every: rl::ROUND_EVERY,
                round_gap_ns: rl::ROUND_GAP_NS,
            };
            let ao = rl::run_arm(ctx, starts, &cfg);
            let name = if placebo {
                format!("{arm}-PLACEBO")
            } else {
                arm.to_string()
            };
            for r in &ao.runs {
                run_row(&mut rows, &name, seed, r);
            }
            eq_csv(&out.join(format!("eq_{name}_{seed}.csv")), &ao.runs)?;
            trades_csv(&out.join(format!("trades_{name}_{seed}.csv")), &ao.stream)?;
            eprintln!(
                "{name} seed {seed}: {} runs, {} rounds, {:.1} s",
                ao.runs.len(),
                ao.rounds,
                t.elapsed().as_secs_f64()
            );
            if placebo {
                continue;
            }
            let chooser = || {
                if c {
                    Chooser::Score(sc)
                } else {
                    Chooser::Fixed(frame_a())
                }
            };
            for (bn, mode) in [
                ("LONG", SideMode::Long),
                ("SHORT", SideMode::Short),
                ("MOM", SideMode::Mom),
                ("MR", SideMode::Mr),
            ] {
                let idx: Vec<usize> = (0..starts.len()).collect();
                let res = crate::breakout::par_map(&idx, threads, |&k| {
                    let mut chosen = vec![false; ctx.n()];
                    for &(d, _) in &ao.entries[k] {
                        chosen[d as usize] = true;
                    }
                    let mut pol = FixedPolicy {
                        chooser: chooser(),
                        chosen,
                        side_mode: mode,
                    };
                    runs::run(
                        ctx,
                        &mut pol,
                        starts[k].0,
                        starts[k].1,
                        Some(death),
                        tb,
                        None,
                    )
                });
                for r in &res {
                    run_row(&mut rows, &format!("{arm}-{bn}"), seed, r);
                }
            }
            let jobs: Vec<(usize, usize)> = (0..rnd_seeds)
                .flat_map(|sd| (0..starts.len()).map(move |k| (sd, k)))
                .collect();
            let res = crate::breakout::par_map(&jobs, threads, |&(sd, k)| {
                let (d, t0) = starts[k];
                let mut pol = RndPolicy::new(
                    ctx,
                    d,
                    t0,
                    &ao.runs[k],
                    chooser(),
                    seed * 1_000_000 + sd as u64 * 100_003 + k as u64,
                );
                pol.plain = true;
                (sd, runs::run(ctx, &mut pol, d, t0, Some(death), tb, None))
            });
            for (sd, r) in &res {
                run_row(
                    &mut rows,
                    &format!("{arm}-RND"),
                    seed * 1000 + *sd as u64,
                    r,
                );
            }
        }
        std::fs::write(out.join(format!("rl_{arm}.csv")), &rows)?;
    }
    Ok(())
}

fn trades_csv(path: &Path, v: &[TradeRec]) -> Result<()> {
    let mut s = String::from("d,t_in,t_out,side,tmpl,frame,size,net,r_usd,kind,life,expo_h\n");
    for r in v {
        let _ = writeln!(
            s,
            "{},{},{},{},{},{},{},{:.4},{:.4},{},{},{:.5}",
            r.d,
            r.t_in,
            r.t_out,
            r.side,
            r.tmpl,
            r.frame,
            r.size,
            r.net,
            r.r_usd,
            r.kind,
            r.life,
            r.expo_h
        );
    }
    std::fs::write(path, s)?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn runs_cmd(
    s: &StreamArgs,
    out: &Path,
    preds_p: &Path,
    placebo_p: &Path,
    threads: usize,
    rnd_seeds: usize,
    death: f64,
    arms: &[String],
    rl_seeds: &[u64],
) -> Result<()> {
    std::fs::create_dir_all(out)?;
    let (p, w0, w1) = pass(s)?;
    let n = p.dec.t.len();
    // the pass does not need the predictions: a run may start before the fits end and wait here for both files
    for f in [preds_p, placebo_p] {
        if !f.exists() {
            eprintln!("waiting for {}", f.display());
        }
        while !f.exists() {
            std::thread::sleep(std::time::Duration::from_secs(30));
        }
    }
    let preds = Preds::new(io::read_preds(preds_p, n)?);
    let placebo = Preds::new(io::read_preds(placebo_p, n)?);
    let mut ctx = Ctx::new(&p.mk, &p.dec, w1);
    let cands: Vec<_> = candidates().into_iter().map(frame).collect();
    let t = Instant::now();
    let need = needed_templates();
    for &k in &need {
        ctx.fill_template(k, threads);
    }
    eprintln!(
        "labels for {} templates: {:.1} s",
        need.len(),
        t.elapsed().as_secs_f64()
    );
    // the first fit: the first decision with any finite live prediction
    let d_fit = (0..n)
        .find(|&d| preds.pred.iter().any(|v| v[d].is_finite()))
        .context("no prediction")?;
    let t_fit = p.dec.t[d_fit];
    let third = (w1 - w0) / 3;
    let tb = [w0 + third, w0 + 2 * third];
    let t = Instant::now();
    let sc = Scores::build(&ctx, &preds, &cands, d_fit, t_fit, threads);
    let sc_pl = Scores::build(&ctx, &placebo, &cands, d_fit, t_fit, threads);
    let mut cs = String::from("frame,tmpl,score,n_closed,placebo_score\n");
    let fp = sc_pl.final_scores();
    for (k, (id, sco, nc)) in sc.final_scores().into_iter().enumerate() {
        let _ = writeln!(
            cs,
            "{},{},{:.4},{},{:.4}",
            id,
            frame(id).tmpl,
            sco,
            nc,
            fp[k].1
        );
    }
    std::fs::write(out.join("cand_scores.csv"), cs)?;
    eprintln!("shadow streams: {:.1} s", t.elapsed().as_secs_f64());
    // start points every 5 min from the first fit to W end − 2 h
    let mut starts: Vec<(usize, i64)> = Vec::new();
    let mut ts = t_fit;
    while ts <= w1 - 120 * NS_MIN {
        let d = p.dec.t.partition_point(|&x| x < ts);
        starts.push((d, ts));
        ts += 5 * NS_MIN;
    }
    eprintln!("{} start points from {}", starts.len(), t_fit);
    let ctx = &ctx;
    let variants: [(&str, SideMode, bool, bool); 7] = [
        ("B", SideMode::Model, true, false),
        ("A", SideMode::Model, false, false),
        ("LONG", SideMode::Long, true, false),
        ("SHORT", SideMode::Short, true, false),
        ("MOM", SideMode::Mom, true, false),
        ("MR", SideMode::Mr, true, false),
        ("PLACEBO", SideMode::Model, true, true),
    ];
    let mut rows = String::from("variant,seed,start_ns,pnl,lives,first_death_ns,trades,entries_long,expo_h,max_dd,third1,third2,third3\n");
    let row = |rows: &mut String, v: &str, seed: usize, r: &RunRes| {
        let _ = writeln!(
            rows,
            "{},{},{},{:.4},{},{},{},{},{:.4},{:.4},{:.4},{:.4},{:.4}",
            v,
            seed,
            r.start_ns,
            r.pnl,
            r.lives,
            r.first_death_ns,
            r.trades,
            r.entries_long,
            r.expo_h,
            r.max_dd,
            r.thirds[0],
            r.thirds[1],
            r.thirds[2]
        );
    };
    for arm in arms.iter().filter(|a| a.starts_with("RL")) {
        rl_arm(
            ctx,
            arm,
            &starts,
            &preds,
            &sc,
            death,
            threads,
            RL_RND_SEEDS.min(rnd_seeds),
            rl_seeds,
            tb,
            out,
        )?;
    }
    if !arms.iter().any(|a| a == "B") {
        return Ok(());
    }
    let mut b_runs: Vec<RunRes> = Vec::new();
    for (name, mode, scored, pl) in variants {
        let t = Instant::now();
        let (pr, scr) = if pl {
            (&placebo, &sc_pl)
        } else {
            (&preds, &sc)
        };
        let mk = || ModelPolicy {
            preds: pr,
            chooser: if scored {
                Chooser::Score(scr)
            } else {
                Chooser::Fixed(frame_a())
            },
            side_mode: mode,
        };
        let res = crate::breakout::par_map(&starts, threads, |&(d, t0)| {
            runs::run(ctx, &mut mk(), d, t0, Some(death), tb, None)
        });
        for r in &res {
            row(&mut rows, name, 0, r);
        }
        let mut eq = String::new();
        for r in &res {
            let _ = writeln!(
                eq,
                "{},{}",
                r.start_ns,
                r.eq_hourly
                    .iter()
                    .map(|x| format!("{x:.2}"))
                    .collect::<Vec<_>>()
                    .join(",")
            );
        }
        std::fs::write(out.join(format!("eq_{name}.csv")), eq)?;
        // immortal stream from the first start point
        let mut log = Vec::new();
        runs::run(
            ctx,
            &mut mk(),
            starts[0].0,
            starts[0].1,
            None,
            tb,
            Some(&mut log),
        );
        trades_csv(&out.join(format!("trades_{name}.csv")), &log)?;
        eprintln!(
            "{name}: {} runs, {:.1} s",
            res.len(),
            t.elapsed().as_secs_f64()
        );
        if name == "B" {
            b_runs = res;
        }
    }
    // RND: side- and hour-matched to B, B's frame schedule
    let t = Instant::now();
    let jobs: Vec<(usize, usize)> = (0..rnd_seeds)
        .flat_map(|sd| (0..starts.len()).map(move |k| (sd, k)))
        .collect();
    let res = crate::breakout::par_map(&jobs, threads, |&(sd, k)| {
        let (d, t0) = starts[k];
        let mut pol = RndPolicy::new(
            ctx,
            d,
            t0,
            &b_runs[k],
            Chooser::Score(&sc),
            965_000 + sd as u64 * 100_003 + k as u64,
        );
        (sd, runs::run(ctx, &mut pol, d, t0, Some(death), tb, None))
    });
    for (sd, r) in &res {
        row(&mut rows, "RND", *sd, r);
    }
    eprintln!(
        "RND: {} runs, {:.1} s",
        res.len(),
        t.elapsed().as_secs_f64()
    );
    // HOLD
    let res = crate::breakout::par_map(&starts, threads, |&(d, t0)| hold(ctx, d, t0, death, tb));
    let mut eq = String::new();
    for r in &res {
        row(&mut rows, "HOLD", 0, r);
        let _ = writeln!(
            eq,
            "{},{}",
            r.start_ns,
            r.eq_hourly
                .iter()
                .map(|x| format!("{x:.2}"))
                .collect::<Vec<_>>()
                .join(",")
        );
    }
    std::fs::write(out.join("eq_HOLD.csv"), eq)?;
    std::fs::write(out.join("runs.csv"), rows)?;
    let _ = templates;
    Ok(())
}
