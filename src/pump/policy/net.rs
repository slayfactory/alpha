//! Branching dueling Q network (TK-965 amendment 8 §3): inputs → 128 → 128 (ReLU) → one advantage head per action
//! dimension + a state value V; Q(s, a) = V(s) + Σ_dims (A_dim(s, a_dim) − mean_k A_dim(s, k)). Batched forward / backward on
//! the GEMM kernels, Adam. The output row is [advantages of dim 0 | dim 1 | … | V | padding to a multiple of 16].

#![allow(clippy::needless_range_loop, clippy::too_many_arguments)]

use super::gemm::{gemm_nn, gemm_tn};
use super::{DIMS, HID, N_ADV, N_DIM, N_IN, N_MKT, N_OUT_PAD, N_OWN};
use crate::pump::runs::Rng;

pub const OFF_W1: usize = 0;
pub const OFF_B1: usize = OFF_W1 + N_IN * HID;
pub const OFF_W2: usize = OFF_B1 + HID;
pub const OFF_B2: usize = OFF_W2 + HID * HID;
pub const OFF_WO: usize = OFF_B2 + HID;
pub const OFF_BO: usize = OFF_WO + HID * N_OUT_PAD;
pub const N_PARAM: usize = OFF_BO + N_OUT_PAD;
/// Column of V in the output row.
pub const COL_V: usize = N_ADV;

/// Start column of each action dimension's advantages.
pub const fn head_off() -> [usize; N_DIM] {
    let mut o = [0usize; N_DIM];
    let mut d = 1;
    while d < N_DIM {
        o[d] = o[d - 1] + DIMS[d - 1];
        d += 1;
    }
    o
}
pub const HEAD_OFF: [usize; N_DIM] = head_off();

#[derive(Clone)]
pub struct Net {
    pub p: Vec<f32>,
}

impl Net {
    pub fn new(rng: &mut Rng) -> Self {
        let mut p = vec![0f32; N_PARAM];
        let mut fill = |off: usize, len: usize, lim: f64| {
            for v in &mut p[off..off + len] {
                *v = ((rng.unif() * 2.0 - 1.0) * lim) as f32;
            }
        };
        fill(OFF_W1, N_IN * HID, (6.0 / N_IN as f64).sqrt());
        fill(OFF_W2, HID * HID, (6.0 / HID as f64).sqrt());
        // heads start small: the initial Q is near zero (the policy is flat before the first round anyway)
        for r in 0..HID {
            fill(
                OFF_WO + r * N_OUT_PAD,
                N_ADV + 1,
                0.1 * (6.0 / HID as f64).sqrt(),
            );
        }
        Net { p }
    }
}

/// Activations of a batch (kept for the backward pass).
#[derive(Default)]
pub struct Work {
    pub h1: Vec<f32>,
    pub h2: Vec<f32>,
    pub o: Vec<f32>,
}

impl Work {
    pub fn ensure(&mut self, m: usize) {
        if self.h1.len() < m * HID {
            self.h1.resize(m * HID, 0.0);
            self.h2.resize(m * HID, 0.0);
            self.o.resize(m * N_OUT_PAD, 0.0);
        }
    }
}

fn relu(v: &mut [f32]) {
    for x in v.iter_mut() {
        *x = x.max(0.0);
    }
}

/// Forward of `m` rows `x[m × N_IN]`; the output rows are `w.o[i * N_OUT_PAD..]`.
pub fn forward(p: &[f32], x: &[f32], m: usize, w: &mut Work) {
    w.ensure(m);
    for i in 0..m {
        w.h1[i * HID..(i + 1) * HID].copy_from_slice(&p[OFF_B1..OFF_B1 + HID]);
    }
    gemm_nn(
        m,
        HID,
        N_IN,
        x,
        N_IN,
        &p[OFF_W1..],
        HID,
        &mut w.h1,
        HID,
        true,
    );
    forward_tail(p, m, w);
}

/// Forward of `m` rows that share their market part `mkt` (the first N_MKT inputs): only the own part (columns N_MKT.. of
/// the rows of `x`, row stride N_IN) is read per row. The market part is summed once; the per-row accumulation continues
/// on the same accumulator, so the result equals `forward` on the full rows bit for bit.
pub fn forward_shared(p: &[f32], mkt: &[f32], x: &[f32], m: usize, w: &mut Work) {
    w.ensure(m);
    let mut base = [0f32; HID];
    base.copy_from_slice(&p[OFF_B1..OFF_B1 + HID]);
    gemm_nn(
        1,
        HID,
        N_MKT,
        mkt,
        N_MKT,
        &p[OFF_W1..],
        HID,
        &mut base,
        HID,
        true,
    );
    for i in 0..m {
        w.h1[i * HID..(i + 1) * HID].copy_from_slice(&base);
    }
    gemm_nn(
        m,
        HID,
        N_OWN,
        &x[N_MKT..],
        N_IN,
        &p[OFF_W1 + N_MKT * HID..],
        HID,
        &mut w.h1,
        HID,
        true,
    );
    forward_tail(p, m, w);
}

fn forward_tail(p: &[f32], m: usize, w: &mut Work) {
    relu(&mut w.h1[..m * HID]);
    for i in 0..m {
        w.h2[i * HID..(i + 1) * HID].copy_from_slice(&p[OFF_B2..OFF_B2 + HID]);
    }
    gemm_nn(
        m,
        HID,
        HID,
        &w.h1,
        HID,
        &p[OFF_W2..],
        HID,
        &mut w.h2,
        HID,
        true,
    );
    relu(&mut w.h2[..m * HID]);
    for i in 0..m {
        w.o[i * N_OUT_PAD..(i + 1) * N_OUT_PAD].copy_from_slice(&p[OFF_BO..OFF_BO + N_OUT_PAD]);
    }
    gemm_nn(
        m,
        N_OUT_PAD,
        HID,
        &w.h2,
        HID,
        &p[OFF_WO..],
        N_OUT_PAD,
        &mut w.o,
        N_OUT_PAD,
        true,
    );
}

/// Forward of the trunk only (h1, h2 of `w`): for the rows whose heads are not needed in full.
pub fn trunk(p: &[f32], x: &[f32], m: usize, w: &mut Work) {
    w.ensure(m);
    for i in 0..m {
        w.h1[i * HID..(i + 1) * HID].copy_from_slice(&p[OFF_B1..OFF_B1 + HID]);
    }
    gemm_nn(
        m,
        HID,
        N_IN,
        x,
        N_IN,
        &p[OFF_W1..],
        HID,
        &mut w.h1,
        HID,
        true,
    );
    relu(&mut w.h1[..m * HID]);
    for i in 0..m {
        w.h2[i * HID..(i + 1) * HID].copy_from_slice(&p[OFF_B2..OFF_B2 + HID]);
    }
    gemm_nn(
        m,
        HID,
        HID,
        &w.h1,
        HID,
        &p[OFF_W2..],
        HID,
        &mut w.h2,
        HID,
        true,
    );
    relu(&mut w.h2[..m * HID]);
}

/// The output layer re-expressed for chosen actions (BDQ). Q_d(s, a_d) = V + A_d(s, a_d) − mean_k A_d(s, k) equals
/// h2 · (w_V + t_{d,a_d}) plus the bias term b_V + tb_{d,a_d}, where t holds w_{d,k} − mean_k w_{d,k} per advantage column
/// (N_ADV × HID, one column per row of t) and tb the same for the biases. The value of a chosen action then costs 128
/// products per dimension instead of the whole 93-column head.
pub struct HeadTab {
    pub t: Vec<f32>,
    pub tb: Vec<f32>,
    pub col_v: Vec<f32>,
    pub b_v: f32,
}

fn dot128(a: &[f32], b: &[f32]) -> f32 {
    let mut acc = [0f32; 8];
    for k in 0..HID / 8 {
        for j in 0..8 {
            acc[j] += a[k * 8 + j] * b[k * 8 + j];
        }
    }
    acc.iter().sum::<f32>()
}

impl HeadTab {
    pub fn new(p: &[f32]) -> Self {
        let wo = &p[OFF_WO..OFF_WO + HID * N_OUT_PAD];
        let bo = &p[OFF_BO..OFF_BO + N_OUT_PAD];
        let mut t = vec![0f32; N_ADV * HID];
        let mut tb = vec![0f32; N_ADV];
        for d in 0..N_DIM {
            let (n, o) = (DIMS[d], HEAD_OFF[d]);
            let mut mean = [0f32; HID];
            let mut mb = 0f32;
            for k in 0..n {
                for i in 0..HID {
                    mean[i] += wo[i * N_OUT_PAD + o + k];
                }
                mb += bo[o + k];
            }
            for i in 0..HID {
                mean[i] /= n as f32;
            }
            mb /= n as f32;
            for k in 0..n {
                for i in 0..HID {
                    t[(o + k) * HID + i] = wo[i * N_OUT_PAD + o + k] - mean[i];
                }
                tb[o + k] = bo[o + k] - mb;
            }
        }
        HeadTab {
            t,
            tb,
            col_v: (0..HID).map(|i| wo[i * N_OUT_PAD + COL_V]).collect(),
            b_v: bo[COL_V],
        }
    }

    /// For the target: u = w_V + mean_d t_{d,a_d} and c, so that mean_d Q_d(s, a_d) = h2 · u + c.
    pub fn gather_mean(&self, acts: &[[u8; N_DIM]], m: usize, u: &mut Vec<f32>, c: &mut Vec<f32>) {
        u.resize(m * HID, 0.0);
        c.resize(m, 0.0);
        let inv = 1.0 / N_DIM as f32;
        for r in 0..m {
            let ur = &mut u[r * HID..(r + 1) * HID];
            ur.fill(0.0);
            let mut cr = 0f32;
            for d in 0..N_DIM {
                let k = HEAD_OFF[d] + acts[r][d] as usize;
                let tr = &self.t[k * HID..(k + 1) * HID];
                for i in 0..HID {
                    ur[i] += tr[i];
                }
                cr += self.tb[k];
            }
            for i in 0..HID {
                ur[i] = self.col_v[i] + ur[i] * inv;
            }
            c[r] = self.b_v + cr * inv;
        }
    }

    /// Q_d(s_r, a_r,d) of every row and dimension after `trunk` (h2 of `w`).
    pub fn q_dims(&self, w: &Work, acts: &[[u8; N_DIM]], m: usize, out: &mut Vec<[f32; N_DIM]>) {
        out.resize(m, [0.0; N_DIM]);
        for r in 0..m {
            let h = &w.h2[r * HID..(r + 1) * HID];
            let base = dot128(h, &self.col_v) + self.b_v;
            for d in 0..N_DIM {
                let k = HEAD_OFF[d] + acts[r][d] as usize;
                out[r][d] = base + dot128(h, &self.t[k * HID..(k + 1) * HID]) + self.tb[k];
            }
        }
    }
}

/// mean_d Q_d = h2 · u + c after `trunk` and `HeadTab::gather_mean` (the target of the Double DQN).
pub fn q_gather(w: &Work, u: &[f32], c: &[f32], m: usize, q: &mut [f32]) {
    for r in 0..m {
        q[r] = dot128(&w.h2[r * HID..(r + 1) * HID], &u[r * HID..(r + 1) * HID]) + c[r];
    }
}

/// Gradient of Σ_rows Σ_dims dq[r][d] · Q_d(s_r, a_r,d) through the gather form: the heads need no GEMM (a scatter of dq · h2
/// into the chosen columns, the mean term shared by each dimension, V takes the sum over the dimensions).
pub fn backward_gather(
    p: &[f32],
    x: &[f32],
    m: usize,
    w: &Work,
    tab: &HeadTab,
    dq: &[[f32; N_DIM]],
    acts: &[[u8; N_DIM]],
    g: &mut [f32],
    s: &mut Bw,
) {
    s.d_h2.resize(m * HID, 0.0);
    s.d_h1.resize(m * HID, 0.0);
    // d_h2 = Σ_d dq_d · (w_V + t_{d,a_d}), masked by the ReLU
    for r in 0..m {
        let h = &w.h2[r * HID..(r + 1) * HID];
        let d2 = &mut s.d_h2[r * HID..(r + 1) * HID];
        let sum_dq: f32 = dq[r].iter().sum();
        for i in 0..HID {
            d2[i] = sum_dq * tab.col_v[i];
        }
        for d in 0..N_DIM {
            let k = HEAD_OFF[d] + acts[r][d] as usize;
            let tr = &tab.t[k * HID..(k + 1) * HID];
            let q = dq[r][d];
            for i in 0..HID {
                d2[i] += q * tr[i];
            }
        }
        for i in 0..HID {
            if h[i] <= 0.0 {
                d2[i] = 0.0;
            }
        }
    }
    // output layer: gt[column][HID] (transposed gradient), gb[column]
    s.gt.clear();
    s.gt.resize(N_OUT_PAD * HID, 0.0);
    let mut sv = [[0f32; HID]; N_DIM];
    let mut sdq = [0f32; N_DIM];
    let mut gb = [0f32; N_OUT_PAD];
    for r in 0..m {
        let h = &w.h2[r * HID..(r + 1) * HID];
        for d in 0..N_DIM {
            let q = dq[r][d];
            let k = HEAD_OFF[d] + acts[r][d] as usize;
            let row = &mut s.gt[k * HID..(k + 1) * HID];
            let svd = &mut sv[d];
            for i in 0..HID {
                row[i] += q * h[i];
                svd[i] += q * h[i];
            }
            gb[k] += q;
            sdq[d] += q;
        }
    }
    let mut sv_tot = [0f32; HID];
    let mut sdq_tot = 0f32;
    for d in 0..N_DIM {
        let inv = 1.0 / DIMS[d] as f32;
        for k in 0..DIMS[d] {
            let col = HEAD_OFF[d] + k;
            let row = &mut s.gt[col * HID..(col + 1) * HID];
            for i in 0..HID {
                row[i] -= sv[d][i] * inv;
            }
            gb[col] -= sdq[d] * inv;
        }
        for i in 0..HID {
            sv_tot[i] += sv[d][i];
        }
        sdq_tot += sdq[d];
    }
    let row = &mut s.gt[COL_V * HID..(COL_V + 1) * HID];
    for i in 0..HID {
        row[i] += sv_tot[i];
    }
    gb[COL_V] += sdq_tot;
    for j in 0..N_OUT_PAD {
        for i in 0..HID {
            g[OFF_WO + i * N_OUT_PAD + j] += s.gt[j * HID + i];
        }
        g[OFF_BO + j] += gb[j];
    }
    backward_trunk(p, x, m, w, s, g);
}

/// The trunk part of the backward pass: `s.d_h2` holds the (ReLU-masked) gradient at the second hidden layer.
fn backward_trunk(p: &[f32], x: &[f32], m: usize, w: &Work, s: &mut Bw, g: &mut [f32]) {
    gemm_tn(
        m,
        HID,
        HID,
        &w.h1,
        HID,
        &s.d_h2,
        HID,
        &mut g[OFF_W2..],
        HID,
        true,
    );
    colsum(&s.d_h2, m, HID, &mut g[OFF_B2..OFF_B2 + HID]);
    s.w2t.resize(HID * HID, 0.0);
    transpose(&p[OFF_W2..OFF_W2 + HID * HID], HID, HID, &mut s.w2t);
    gemm_nn(
        m,
        HID,
        HID,
        &s.d_h2,
        HID,
        &s.w2t,
        HID,
        &mut s.d_h1,
        HID,
        false,
    );
    for (d, &h) in s.d_h1[..m * HID].iter_mut().zip(&w.h1[..m * HID]) {
        if h <= 0.0 {
            *d = 0.0;
        }
    }
    gemm_tn(
        m,
        N_IN,
        HID,
        x,
        N_IN,
        &s.d_h1,
        HID,
        &mut g[OFF_W1..],
        HID,
        true,
    );
    colsum(&s.d_h1, m, HID, &mut g[OFF_B1..OFF_B1 + HID]);
}

/// Greedy action of one output row: the arg-max of every dimension (first on ties). BDQ: Q_d = V + A_d − mean A_d, so the
/// per-dimension arg-max of Q_d is the arg-max of A_d.
pub fn greedy(o: &[f32]) -> [u8; N_DIM] {
    let mut a = [0u8; N_DIM];
    for d in 0..N_DIM {
        let s = &o[HEAD_OFF[d]..HEAD_OFF[d] + DIMS[d]];
        let mut b = 0;
        for k in 1..s.len() {
            if s[k] > s[b] {
                b = k;
            }
        }
        a[d] = b as u8;
    }
    a
}

/// Q_d(s, a_d) of one output row for every dimension.
pub fn q_dims_row(o: &[f32], a: &[u8; N_DIM]) -> [f32; N_DIM] {
    let mut q = [0f32; N_DIM];
    for d in 0..N_DIM {
        let s = &o[HEAD_OFF[d]..HEAD_OFF[d] + DIMS[d]];
        let mean = s.iter().sum::<f32>() / s.len() as f32;
        q[d] = o[COL_V] + s[a[d] as usize] - mean;
    }
    q
}

/// The value the policy attaches to an action: the mean over the dimensions of Q_d.
pub fn q_mean_row(o: &[f32], a: &[u8; N_DIM]) -> f32 {
    q_dims_row(o, a).iter().sum::<f32>() / N_DIM as f32
}

/// Gradient scratch buffers.
#[derive(Default)]
pub struct Bw {
    d_h2: Vec<f32>,
    d_h1: Vec<f32>,
    w2t: Vec<f32>,
    gt: Vec<f32>,
}

fn colsum(a: &[f32], m: usize, n: usize, out: &mut [f32]) {
    for i in 0..m {
        for j in 0..n {
            out[j] += a[i * n + j];
        }
    }
}

fn transpose(a: &[f32], r: usize, c: usize, out: &mut [f32]) {
    for i in 0..r {
        for j in 0..c {
            out[j * r + i] = a[i * c + j];
        }
    }
}

/// Adam (lr 1e-3, β 0.9 / 0.999, ε 1e-8) on the flat parameter vector.
pub struct Adam {
    pub m: Vec<f32>,
    pub v: Vec<f32>,
    pub t: i32,
}

impl Adam {
    pub fn new() -> Self {
        Adam {
            m: vec![0.0; N_PARAM],
            v: vec![0.0; N_PARAM],
            t: 0,
        }
    }

    pub fn step(&mut self, p: &mut [f32], g: &[f32], lr: f32) {
        self.t += 1;
        let (b1, b2, eps) = (0.9f32, 0.999f32, 1e-8f32);
        let c1 = 1.0 - b1.powi(self.t);
        let c2 = 1.0 - b2.powi(self.t);
        for k in 0..p.len() {
            self.m[k] = b1 * self.m[k] + (1.0 - b1) * g[k];
            self.v[k] = b2 * self.v[k] + (1.0 - b2) * g[k] * g[k];
            p[k] -= lr * (self.m[k] / c1) / ((self.v[k] / c2).sqrt() + eps);
        }
    }
}

impl Default for Adam {
    fn default() -> Self {
        Self::new()
    }
}
