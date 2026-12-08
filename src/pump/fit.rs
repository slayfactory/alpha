//! `alpha pump fit` (TK-965 stage 2): the online fits of `tools/pump/tk965_fit.py` with the own GBM (`gbm.rs`).
//! Per model (template, side): a refit at T_r on ALL rows closed before T_r (first fit at 200 closed labels, then ≥ 200 new
//! closed labels AND ≥ 30 min since the last fit), predictions for the decisions with T_r < t ≤ T_{r+1}; a PLACEBO twin
//! with the labels permuted inside each fit set. Bins come from the first fit set of the model. Models run side by side.

use super::gbm::{Binner, Fitter, Matrix, Params, STRIDE};
use anyhow::{bail, Context, Result};
use std::path::Path;
use std::sync::Mutex;
use std::time::Instant;

/// CPU seconds of the calling thread (wall time on a loaded host says nothing about the cost of a fit).
fn cpu_s() -> f64 {
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: plain libc call writing into a local timespec.
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut ts) };
    ts.tv_sec as f64 + ts.tv_nsec as f64 * 1e-9
}

pub const K0: usize = 200;
pub const GAP_NS: i64 = 30 * 60 * 1_000_000_000;

pub struct Dec {
    pub n: usize,
    pub nf: usize,
    pub t: Vec<i64>,
    pub x: Vec<f32>,
}

pub struct Lab {
    pub net: Vec<f32>,
    pub r: Vec<f32>,
    pub last: Vec<i64>,
}

fn le_u64(b: &[u8], o: usize) -> usize {
    u64::from_le_bytes(b[o..o + 8].try_into().expect("8 bytes")) as usize
}

fn le_f32s(b: &[u8], o: usize, n: usize) -> Vec<f32> {
    b[o..o + 4 * n]
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes(c.try_into().expect("4 bytes")))
        .collect()
}

fn le_i64s(b: &[u8], o: usize, n: usize) -> Vec<i64> {
    b[o..o + 8 * n]
        .chunks_exact(8)
        .map(|c| i64::from_le_bytes(c.try_into().expect("8 bytes")))
        .collect()
}

pub fn read_dec(dir: &Path) -> Result<Dec> {
    let b = std::fs::read(dir.join("decisions.bin")).context("decisions.bin")?;
    if b.len() < 20 || &b[..4] != b"DEC1" {
        bail!("decisions.bin: not DEC1");
    }
    let (n, nf) = (le_u64(&b, 4), le_u64(&b, 12));
    if nf > STRIDE {
        bail!("nf {nf} > {STRIDE}");
    }
    let t = le_i64s(&b, 20, n);
    let o = 20 + 8 * n + n + 4 * n;
    let x = le_f32s(&b, o, n * nf);
    Ok(Dec { n, nf, t, x })
}

pub fn read_labels(dir: &Path) -> Result<(usize, Vec<Lab>)> {
    let b = std::fs::read(dir.join("labels.bin")).context("labels.bin")?;
    if b.len() < 20 || &b[..4] != b"LAB1" {
        bail!("labels.bin: not LAB1");
    }
    let (n, nm) = (le_u64(&b, 4), le_u64(&b, 12));
    let mut o = 20;
    let mut out = Vec::with_capacity(nm);
    for _ in 0..nm {
        let net = le_f32s(&b, o, n);
        o += 4 * n;
        let r = le_f32s(&b, o, n);
        o += 4 * n;
        let last = le_i64s(&b, o, n);
        o += 8 * n;
        o += n;
        out.push(Lab { net, r, last });
    }
    Ok((n, out))
}

#[derive(Debug, Clone, Copy)]
pub struct FitRow {
    pub r: usize,
    pub t: i64,
    pub m: usize,
    pub a: usize,
    pub b: usize,
}

/// The refit schedule of one model: `close_t` = close times of the usable labels, sorted; `dec_t` = decision times.
pub fn schedule(close_t: &[i64], dec_t: &[i64]) -> Vec<FitRow> {
    let next = |m_prev: usize, t_prev: Option<i64>| -> Option<(i64, usize)> {
        if m_prev + K0 > close_t.len() {
            return None;
        }
        let mut t = close_t[m_prev + K0 - 1] + 1;
        if let Some(tp) = t_prev {
            t = t.max(tp + GAP_NS);
        }
        Some((t, close_t.partition_point(|&x| x < t)))
    };
    let mut out = Vec::new();
    let mut cur = next(0, None);
    let mut r = 0;
    while let Some((t, m)) = cur {
        let nxt = next(m, Some(t));
        let t_next = nxt.map_or(i64::MAX, |x| x.0);
        let a = dec_t.partition_point(|&x| x <= t);
        let b = dec_t.partition_point(|&x| x <= t_next);
        out.push(FitRow { r, t, m, a, b });
        r += 1;
        cur = nxt;
    }
    out
}

pub fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// PLACEBO labels: the fit set's labels permuted by a stable argsort of hashed positions (model k, refit r).
pub fn permuted(y: &[f32], k: usize, r: usize) -> Vec<f32> {
    let mut keys: Vec<(u64, usize)> = (0..y.len())
        .map(|p| {
            (
                splitmix64(((k as u64) << 48) ^ ((r as u64) << 32) ^ (p as u64) ^ 0x965),
                p,
            )
        })
        .collect();
    keys.sort();
    keys.iter().map(|&(_, p)| y[p]).collect()
}

pub struct ModelOut {
    pub pred: Vec<f32>,
    pub plac: Vec<f32>,
    pub fits: Vec<(FitRow, f64, f64)>,
    pub first_a: Option<usize>,
}

/// Runs the whole online schedule of model `k`. `max_fits`: stop after that many fits (gate / smoke).
pub fn run_model(
    k: usize,
    dec: &Dec,
    lab: &Lab,
    p: &Params,
    max_fits: usize,
    fitter: &mut Fitter,
    placebo: bool,
) -> ModelOut {
    let n = dec.n;
    let nf = dec.nf;
    let ok = |i: usize| lab.net[i].is_finite() && lab.r[i].is_finite() && lab.r[i] > 0.0;
    let mut order: Vec<usize> = (0..n).filter(|&i| ok(i)).collect();
    order.sort_by_key(|&i| lab.last[i]);
    let close_t: Vec<i64> = order.iter().map(|&i| lab.last[i]).collect();
    let y_ord: Vec<f32> = order
        .iter()
        .map(|&i| (lab.net[i] / lab.r[i]).clamp(-3.0, 3.0))
        .collect();
    let sched = schedule(&close_t, &dec.t);
    let mut out = ModelOut {
        pred: vec![f32::NAN; n],
        plac: vec![f32::NAN; n],
        fits: Vec::new(),
        first_a: None,
    };
    let mut prep: Option<(Binner, Matrix)> = None;
    let mut done = 0usize;
    for fr in &sched {
        if done >= max_fits {
            break;
        }
        if fr.b <= fr.a {
            out.fits.push((*fr, 0.0, 0.0));
            continue;
        }
        let rows = &order[..fr.m];
        assert!(
            rows.iter().all(|&i| lab.last[i] < fr.t && dec.t[i] < fr.t),
            "leak at T {}",
            fr.t
        );
        let (bn, mx) = prep.get_or_insert_with(|| {
            let cols: Vec<Vec<f32>> = (0..nf)
                .map(|f| rows.iter().map(|&i| dec.x[i * nf + f]).collect())
                .collect();
            let bn = Binner::from_columns(&cols);
            let m = order.len();
            let mut rb = vec![0u8; m * STRIDE];
            for (q, &i) in order.iter().enumerate() {
                bn.bin_row(
                    &dec.x[i * nf..i * nf + nf],
                    &mut rb[q * STRIDE..q * STRIDE + nf],
                );
            }
            let mx = Matrix::from_rows(rb, m, nf);
            (bn, mx)
        });
        out.first_a.get_or_insert(fr.a);
        let y = &y_ord[..fr.m];
        let t0 = cpu_s();
        let model = fitter.fit(bn, mx, y, p);
        let s_real = cpu_s() - t0;
        if done == 0 && std::env::var_os("PUMP_GBM_DUMP").is_some() {
            eprintln!("model {k} init {:.8} valid {:?}", model.init, bn.valid);
            for (ti, t) in model.trees.iter().take(3).enumerate() {
                for (ni, nd) in t.nodes.iter().enumerate() {
                    eprintln!(
                        "tree {ti} node {ni} feat {} thr {:e} dl {} l {} r {}",
                        nd.feat,
                        bn.maps[nd.feat as usize].upper[nd.thr as usize],
                        nd.dl,
                        nd.l,
                        nd.r
                    );
                }
                eprintln!("tree {ti} leaves {:?}", t.val);
            }
        }
        let mut s_plac = 0.0;
        let mplac = if placebo {
            let t1 = cpu_s();
            let yp = permuted(y, k, fr.r);
            let mp = fitter.fit(bn, mx, &yp, p);
            s_plac = cpu_s() - t1;
            Some(mp)
        } else {
            None
        };
        let mut row = [0u8; STRIDE];
        for i in fr.a..fr.b {
            bn.bin_row(&dec.x[i * nf..i * nf + nf], &mut row);
            out.pred[i] = model.predict(&row) as f32;
            if let Some(mp) = &mplac {
                out.plac[i] = mp.predict(&row) as f32;
            }
        }
        out.fits.push((*fr, s_real, s_plac));
        done += 1;
    }
    out
}

fn write_prd(path: &Path, p: &[Vec<f32>], n: usize) -> Result<()> {
    let mut b = Vec::with_capacity(20 + 4 * n * p.len());
    b.extend_from_slice(b"PRD1");
    b.extend_from_slice(&(n as u64).to_le_bytes());
    b.extend_from_slice(&(p.len() as u64).to_le_bytes());
    for v in p {
        for x in v {
            b.extend_from_slice(&x.to_le_bytes());
        }
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, b)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

pub struct FitArgs<'a> {
    pub dir: &'a Path,
    pub out: &'a Path,
    pub models: Option<Vec<usize>>,
    pub threads: usize,
    pub trees: usize,
    pub max_fits: usize,
    pub placebo: bool,
}

pub fn fit_cmd(a: &FitArgs) -> Result<()> {
    let t0 = Instant::now();
    let dec = read_dec(a.dir)?;
    let (n, labs) = read_labels(a.dir)?;
    if n != dec.n {
        bail!("labels n {} != decisions n {}", n, dec.n);
    }
    let nm = labs.len();
    let models: Vec<usize> = a.models.clone().unwrap_or_else(|| (0..nm).collect());
    if let Some(&bad) = models.iter().find(|&&k| k >= nm) {
        bail!("model {bad} >= {nm}");
    }
    eprintln!(
        "read {} decisions, {} models of {nm}, {:.1}s",
        n,
        models.len(),
        t0.elapsed().as_secs_f64()
    );
    std::fs::create_dir_all(a.out)?;
    let mut p = Params {
        trees: a.trees,
        ..Params::default()
    };
    if std::env::var_os("PUMP_GBM_NORAND").is_some() {
        p.bag = 1.0;
        p.col = 1.0;
    }
    let res: Mutex<Vec<(usize, ModelOut, u64)>> = Mutex::new(Vec::new());
    let done = std::sync::atomic::AtomicUsize::new(0);
    crate::breakout::par_map(&models, a.threads, |&k| {
        let mut fitter = Fitter::default();
        let o = run_model(k, &dec, &labs[k], &p, a.max_fits, &mut fitter, a.placebo);
        let d = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        let sec: f64 = o.fits.iter().map(|f| f.1 + f.2).sum();
        eprintln!(
            "model {k} fits {} done {d}/{} fit-seconds {sec:.1} wall {:.0}s",
            o.fits.len(),
            models.len(),
            t0.elapsed().as_secs_f64()
        );
        if let Ok(mut g) = res.lock() {
            g.push((k, o, fitter.trees_built));
        }
    });
    let res = res.into_inner().map_err(|_| anyhow::anyhow!("poisoned"))?;
    let mut pm = vec![vec![f32::NAN; n]; nm];
    let mut qm = vec![vec![f32::NAN; n]; nm];
    let mut csv = String::from("model,fit,T_ns,rows,pred_from,pred_to,sec_real,sec_placebo\n");
    let (mut trees, mut secs) = (0u64, 0.0f64);
    let mut res = res;
    res.sort_by_key(|x| x.0);
    for (k, o, tb) in res {
        // completeness: every decision after the first fit has a value from a fit < t
        if let Some(a0) = o.first_a {
            let (mut cnt, mut cq) = (0usize, 0usize);
            for i in a0..n {
                cnt += usize::from(o.pred[i].is_finite());
                cq += usize::from(o.plac[i].is_finite());
            }
            let last_b = o.fits.last().map_or(a0, |f| f.0.b);
            let want = last_b - a0;
            if a.max_fits == usize::MAX {
                assert_eq!(cnt, n - a0, "model {k}: predictions incomplete");
                if a.placebo {
                    assert_eq!(cq, n - a0, "model {k}: placebo predictions incomplete");
                }
            } else {
                assert_eq!(cnt, want, "model {k}: predictions incomplete");
            }
        }
        for (f, sr, sp) in &o.fits {
            csv.push_str(&format!(
                "{k},{},{},{},{},{},{sr:.4},{sp:.4}\n",
                f.r, f.t, f.m, f.a, f.b
            ));
            secs += sr + sp;
        }
        trees += tb;
        pm[k] = o.pred;
        qm[k] = o.plac;
    }
    write_prd(&a.out.join("preds.bin"), &pm, n)?;
    write_prd(&a.out.join("preds_placebo.bin"), &qm, n)?;
    std::fs::write(a.out.join("fits.csv"), csv)?;
    eprintln!(
        "done: {} models, {trees} trees, {secs:.1} thread-s fit, {:.2} us/tree/model, wall {:.1}s",
        models.len(),
        secs * 1e6 / trees.max(1) as f64,
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}
