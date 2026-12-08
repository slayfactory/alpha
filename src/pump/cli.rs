//! `alpha pump build|runs` (TK-965).
//! build: one pass over `<stream>/*.evc.zst` → `<out>/decisions.bin`, `labels.bin` (90 templates × 2 sides), `events.csv`.
//! runs: the same pass + labels of the frames' templates + `preds.bin` / `preds_placebo.bin` (Python) → `runs.csv`,
//! `trades_<variant>.csv` (immortal stream from the first start point), `eq_<variant>.csv`, `cand_scores.csv`.

use super::io;
use super::label::templates;
use super::pass::{Cfg, Pass, NF, NS_MIN};
use super::runs::{
    self, candidates, frame, frame_a, hold, Chooser, Ctx, ModelPolicy, Preds, RndPolicy, RunRes,
    Scores, SideMode, TradeRec,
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
    },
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

fn pass(s: &StreamArgs) -> Result<(Pass, i64, i64)> {
    let (w0, w1) = (ns(&s.w0)?, ns(&s.w1)?);
    let t = Instant::now();
    let mut p = Pass::new(Cfg {
        w0_ns: w0,
        w1_ns: w1,
        step_e8: s.step_e8,
        n_levels: s.levels,
    });
    p.run_dir(&s.stream)?;
    eprintln!(
        "pass: {} trades, {} book msgs, {} decisions, breaks {}, crossed {}, {:.1} s",
        p.mk.tr_ts.len(),
        p.mk.b_ts.len(),
        p.dec.t.len(),
        p.book.breaks,
        p.book.crossed,
        t.elapsed().as_secs_f64()
    );
    Ok((p, w0, w1))
}

pub fn dispatch(cmd: PumpCommand) -> Result<()> {
    match cmd {
        PumpCommand::Build { s, out, threads } => build(&s, &out, threads),
        PumpCommand::Runs {
            s,
            out,
            preds,
            placebo,
            threads,
            rnd_seeds,
            death,
        } => runs_cmd(&s, &out, &preds, &placebo, threads, rnd_seeds, death),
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
    let mut outs = Vec::with_capacity(2 * nt);
    for k in 0..nt {
        ctx.fill_template(k, threads);
        let [l, sh] = std::mem::take(&mut ctx.outs[k]);
        outs.push(l);
        outs.push(sh);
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
) -> Result<()> {
    std::fs::create_dir_all(out)?;
    let (p, w0, w1) = pass(s)?;
    let n = p.dec.t.len();
    let preds = Preds::new(io::read_preds(preds_p, n)?);
    let placebo = Preds::new(io::read_preds(placebo_p, n)?);
    let mut ctx = Ctx::new(&p.mk, &p.dec, w1);
    let cands: Vec<_> = candidates().into_iter().map(frame).collect();
    let t = Instant::now();
    let mut need: Vec<usize> = cands.iter().map(|f| f.tmpl).collect();
    need.push(frame_a().tmpl);
    need.sort_unstable();
    need.dedup();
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
