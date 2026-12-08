//! TK-965 stage 2: an own histogram gradient-boosting regressor that follows LightGBM 4.x (the settings of `tools/pump/tk965_fit.py`):
//! quantile bins with a zero bin and a NaN bin (`BinMapper::FindBin`), leaf-wise growth to `num_leaves`, histogram subtraction
//! (the smaller child is built, the larger is parent − smaller), gain `G²/(H+λ)`, both default directions for a NaN bin,
//! `min_child_samples`, per-tree column sampling and per-iteration row bagging with LightGBM's own random streams (an LCG
//! per 1024-row block / a feature sampler), boost-from-average. One fit = one thread; the caller runs many models side by side.
//!
//! Hessians are all 1 (unit weights, L2), so a histogram cell is `[Σg, count]`.

pub const STRIDE: usize = 48;
const ZT: f64 = 1e-35;
const NO_BIN: u16 = u16::MAX;
const MAX_BIN: usize = 255;
const MIN_DATA_IN_BIN: usize = 3;
/// `min_data_in_leaf` of the Dataset that makes the bins (LightGBM default 20; `feature_pre_filter`).
const FILTER_MIN_DATA: usize = 20;

#[derive(Debug, Clone)]
pub struct Params {
    pub trees: usize,
    pub lr: f64,
    pub leaves: usize,
    pub min_child: usize,
    pub min_hess: f64,
    pub bag: f64,
    pub col: f64,
    pub l2: f64,
    pub seed: u32,
}

impl Default for Params {
    fn default() -> Self {
        Params {
            trees: 150,
            lr: 0.05,
            leaves: 15,
            min_child: 40,
            min_hess: 1e-3,
            bag: 0.8,
            col: 0.8,
            l2: 1.0,
            seed: 965,
        }
    }
}

/// LightGBM's `Random` (LCG).
pub struct Lcg(u32);

impl Lcg {
    pub fn new(seed: u32) -> Self {
        Lcg(seed)
    }
    fn r16(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(214013).wrapping_add(2531011);
        (self.0 >> 16) & 0x7FFF
    }
    fn r32(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(214013).wrapping_add(2531011);
        self.0 & 0x7FFF_FFFF
    }
    pub fn float(&mut self) -> f32 {
        self.r16() as f32 / 32768.0
    }
    fn next_int(&mut self, lo: i32, hi: i32) -> i32 {
        (self.r32() as i32) % (hi - lo) + lo
    }
    /// `Random::Sample(N, K)`: K sorted distinct indices of 0..N.
    pub fn sample(&mut self, n: usize, k: usize) -> Vec<usize> {
        let mut ret = Vec::with_capacity(k);
        if k > n || k == 0 {
            return ret;
        }
        if k == n {
            return (0..n).collect();
        }
        if k > 1 && (k as f64) > (n as f64) / (k as f64).log2() {
            for i in 0..n {
                let prob = (k - ret.len()) as f64 / (n - i) as f64;
                if (self.float() as f64) < prob {
                    ret.push(i);
                }
            }
        } else {
            let mut set = std::collections::BTreeSet::new();
            for r in (n - k)..n {
                let v = self.next_int(0, r as i32 + 1) as usize;
                if !set.insert(v) {
                    set.insert(r);
                }
            }
            ret.extend(set);
        }
        ret
    }
}

/// Bin mapper of one feature: upper bounds of the real bins (the last is +inf) and an optional NaN bin after them.
#[derive(Debug, Clone)]
pub struct Mapper {
    pub upper: Vec<f64>,
    pub nan_bin: Option<u8>,
    pub nbin: usize,
    pub used: bool,
}

impl Mapper {
    fn value_bin(&self, x: f64) -> u8 {
        let (mut l, mut r) = (0usize, self.upper.len() - 1);
        while l < r {
            let m = (l + r) / 2;
            if x <= self.upper[m] {
                r = m;
            } else {
                l = m + 1;
            }
        }
        l as u8
    }
    pub fn bin(&self, v: f32) -> u8 {
        let x = v as f64;
        if x.is_nan() {
            return match self.nan_bin {
                Some(b) => b,
                None => self.value_bin(0.0),
            };
        }
        self.value_bin(x)
    }
}

fn eq_ordered(a: f64, b: f64) -> bool {
    b <= a.next_up()
}

fn greedy_bins(
    dv: &[f64],
    cnt: &[usize],
    max_bin: usize,
    total: usize,
    min_in_bin: usize,
) -> Vec<f64> {
    let nd = dv.len();
    let mut ub: Vec<f64> = Vec::new();
    if nd <= max_bin {
        let mut cur = 0usize;
        for i in 0..nd - 1 {
            cur += cnt[i];
            if cur >= min_in_bin {
                let val = ((dv[i] + dv[i + 1]) / 2.0).next_up();
                if ub.last().is_none_or(|&l| !eq_ordered(l, val)) {
                    ub.push(val);
                    cur = 0;
                }
            }
        }
        ub.push(f64::INFINITY);
        return ub;
    }
    let mut max_bin = max_bin;
    if min_in_bin > 0 {
        max_bin = max_bin.min(total / min_in_bin);
        max_bin = max_bin.max(1);
    }
    let mut mean = total as f64 / max_bin as f64;
    let mut rest_bin = max_bin as i64;
    let mut rest_sample = total as i64;
    let big: Vec<bool> = cnt.iter().map(|&c| c as f64 >= mean).collect();
    for i in 0..nd {
        if big[i] {
            rest_bin -= 1;
            rest_sample -= cnt[i] as i64;
        }
    }
    mean = rest_sample as f64 / rest_bin.max(1) as f64;
    let mut upper = vec![f64::INFINITY; max_bin];
    let mut lower = vec![f64::INFINITY; max_bin];
    let mut bc = 0usize;
    lower[0] = dv[0];
    let mut cur = 0usize;
    for i in 0..nd - 1 {
        if !big[i] {
            rest_sample -= cnt[i] as i64;
        }
        cur += cnt[i];
        if big[i]
            || cur as f64 >= mean
            || (big[i + 1] && cur as f64 >= (mean * 0.5f32 as f64).max(1.0))
        {
            upper[bc] = dv[i];
            bc += 1;
            lower[bc] = dv[i + 1];
            if bc >= max_bin - 1 {
                break;
            }
            cur = 0;
            if !big[i] {
                rest_bin -= 1;
                mean = rest_sample as f64 / rest_bin.max(1) as f64;
            }
        }
    }
    bc += 1;
    for i in 0..bc - 1 {
        let val = ((upper[i] + lower[i + 1]) / 2.0).next_up();
        if ub.last().is_none_or(|&l| !eq_ordered(l, val)) {
            ub.push(val);
        }
    }
    ub.push(f64::INFINITY);
    ub
}

fn zero_bins(
    dv: &[f64],
    cnt: &[usize],
    max_bin: usize,
    total: usize,
    min_in_bin: usize,
) -> Vec<f64> {
    let nd = dv.len();
    let (mut left_data, mut zero, mut right_data) = (0usize, 0usize, 0usize);
    for i in 0..nd {
        if dv[i] <= -ZT {
            left_data += cnt[i];
        } else if dv[i] > ZT {
            right_data += cnt[i];
        } else {
            zero += cnt[i];
        }
    }
    let left_cnt = dv.iter().position(|&v| v > -ZT).unwrap_or(nd);
    let mut ub: Vec<f64> = Vec::new();
    if left_cnt > 0 && max_bin > 1 {
        let lmb = (left_data as f64 / (total - zero) as f64 * (max_bin - 1) as f64) as usize;
        let lmb = lmb.max(1);
        ub = greedy_bins(
            &dv[..left_cnt],
            &cnt[..left_cnt],
            lmb,
            left_data,
            min_in_bin,
        );
        if let Some(l) = ub.last_mut() {
            *l = -ZT;
        }
    }
    let right_start = (left_cnt..nd).find(|&i| dv[i] > ZT);
    if let Some(rs) = right_start {
        let rmb = (max_bin as i64 - 1 - ub.len() as i64).max(1) as usize;
        let rb = greedy_bins(&dv[rs..], &cnt[rs..], rmb, right_data, min_in_bin);
        ub.push(ZT);
        ub.extend(rb);
    } else {
        ub.push(f64::INFINITY);
    }
    ub
}

/// `BinMapper::FindBin` for a numerical feature on the sample `vals` (NaN allowed).
pub fn find_bins(vals: &[f32]) -> Mapper {
    let total = vals.len();
    let mut nz: Vec<f64> = Vec::with_capacity(total);
    let mut na = 0usize;
    for &v in vals {
        let x = v as f64;
        if x.is_nan() {
            na += 1;
        } else if x.abs() > ZT {
            nz.push(x);
        }
    }
    let zero_cnt = total - nz.len() - na;
    nz.sort_by(|a, b| a.partial_cmp(b).expect("no NaN"));
    let mut dv: Vec<f64> = Vec::new();
    let mut cn: Vec<usize> = Vec::new();
    if nz.is_empty() || (nz[0] > 0.0 && zero_cnt > 0) {
        dv.push(0.0);
        cn.push(zero_cnt);
    }
    if !nz.is_empty() {
        dv.push(nz[0]);
        cn.push(1);
    }
    for i in 1..nz.len() {
        if !eq_ordered(nz[i - 1], nz[i]) {
            if nz[i - 1] < 0.0 && nz[i] > 0.0 {
                dv.push(0.0);
                cn.push(zero_cnt);
            }
            dv.push(nz[i]);
            cn.push(1);
        } else {
            *dv.last_mut().expect("nonempty") = nz[i];
            *cn.last_mut().expect("nonempty") += 1;
        }
    }
    if !nz.is_empty() && *nz.last().expect("nonempty") < 0.0 && zero_cnt > 0 {
        dv.push(0.0);
        cn.push(zero_cnt);
    }
    let upper = if na > 0 {
        zero_bins(&dv, &cn, MAX_BIN - 1, total - na, MIN_DATA_IN_BIN)
    } else {
        zero_bins(&dv, &cn, MAX_BIN, total, MIN_DATA_IN_BIN)
    };
    let nreal = upper.len();
    let nbin = nreal + usize::from(na > 0);
    let mut cib = vec![0usize; nbin];
    let mut ib = 0usize;
    for i in 0..dv.len() {
        while dv[i] > upper[ib] && ib < nreal - 1 {
            ib += 1;
        }
        cib[ib] += cn[i];
    }
    if na > 0 {
        cib[nbin - 1] = na;
    }
    // NeedFilter: no split leaves ≥ FILTER_MIN_DATA on both sides
    let mut need_filter = true;
    let mut left = 0usize;
    for c in &cib[..nbin - 1] {
        left += c;
        if left >= FILTER_MIN_DATA && total - left >= FILTER_MIN_DATA {
            need_filter = false;
            break;
        }
    }
    Mapper {
        upper,
        nan_bin: if na > 0 { Some((nbin - 1) as u8) } else { None },
        nbin,
        used: nbin > 1 && !need_filter,
    }
}

/// Bin mappers of all features and the histogram layout.
#[derive(Debug, Clone)]
pub struct Binner {
    pub maps: Vec<Mapper>,
    pub off: Vec<usize>,
    pub total: usize,
    pub valid: Vec<usize>,
}

impl Binner {
    /// `cols[f]` = the sample values of feature f (the first fit set).
    pub fn from_columns(cols: &[Vec<f32>]) -> Binner {
        let maps: Vec<Mapper> = cols.iter().map(|c| find_bins(c)).collect();
        let mut off = Vec::with_capacity(maps.len());
        let mut total = 0;
        for m in &maps {
            off.push(total);
            if m.used {
                total += m.nbin;
            }
        }
        let valid = (0..maps.len()).filter(|&f| maps[f].used).collect();
        Binner {
            maps,
            off,
            total,
            valid,
        }
    }
    pub fn nf(&self) -> usize {
        self.maps.len()
    }
    pub fn bin_row(&self, x: &[f32], out: &mut [u8]) {
        for (f, m) in self.maps.iter().enumerate() {
            out[f] = if m.used { m.bin(x[f]) } else { 0 };
        }
    }
}

/// Binned training rows: row-major (for histograms and traversal) and column-major (for partitions), in fit order.
pub struct Matrix {
    pub m: usize,
    pub rows: Vec<u8>,
    pub cols: Vec<u8>,
}

impl Matrix {
    pub fn from_rows(rows: Vec<u8>, m: usize, nf: usize) -> Matrix {
        let mut cols = vec![0u8; nf * m];
        for p in 0..m {
            let r = &rows[p * STRIDE..p * STRIDE + nf];
            for f in 0..nf {
                cols[f * m + p] = r[f];
            }
        }
        Matrix { m, rows, cols }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Node {
    pub feat: u8,
    pub thr: u8,
    pub dl: bool,
    pub nanb: u16,
    pub l: i32,
    pub r: i32,
}

#[derive(Debug, Clone)]
pub struct Tree {
    pub nodes: Vec<Node>,
    pub val: Vec<f64>,
}

impl Tree {
    #[inline]
    pub fn leaf_of(&self, row: &[u8]) -> usize {
        let mut n = 0usize;
        loop {
            let nd = &self.nodes[n];
            let b = row[nd.feat as usize];
            let left = if b as u16 == nd.nanb {
                nd.dl
            } else {
                b <= nd.thr
            };
            let c = if left { nd.l } else { nd.r };
            if c < 0 {
                return (!c) as usize;
            }
            n = c as usize;
        }
    }
    #[inline]
    pub fn predict(&self, row: &[u8]) -> f64 {
        self.val[self.leaf_of(row)]
    }
}

#[derive(Debug, Clone)]
pub struct Model {
    pub init: f64,
    pub trees: Vec<Tree>,
}

impl Model {
    pub fn predict(&self, row: &[u8]) -> f64 {
        let mut s = self.init;
        for t in &self.trees {
            s += t.predict(row);
        }
        s
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Split {
    pub gain: f64,
    pub feat: usize,
    pub thr: u8,
    pub dl: bool,
    pub lg: f64,
    pub lc: usize,
}

const NO_SPLIT: Split = Split {
    gain: f64::NEG_INFINITY,
    feat: 0,
    thr: 0,
    dl: false,
    lg: 0.0,
    lc: 0,
};

#[derive(Clone, Copy)]
struct Leaf {
    b: usize,
    c: usize,
    g: f64,
    slot: usize,
    sp: Split,
    parent: i32,
    is_left: bool,
}

#[inline]
fn leaf_gain(g: f64, h: f64, l2: f64) -> f64 {
    g * g / (h + l2)
}

/// Best split of a leaf over the features `used` (LightGBM's `FindBestThresholdSequentially`: the reverse scan sends NaN left,
/// the forward scan right; ties keep the earlier candidate).
pub fn best_split(
    hist: &[[f64; 2]],
    bn: &Binner,
    used: &[usize],
    sum_g: f64,
    cnt: usize,
    p: &Params,
) -> Split {
    let n = cnt as f64;
    let shift = leaf_gain(sum_g, n, p.l2);
    let min_c = p.min_child as f64;
    let mut best = NO_SPLIT;
    for &f in used {
        let m = &bn.maps[f];
        let h = &hist[bn.off[f]..bn.off[f] + m.nbin];
        let mut bgain = f64::NEG_INFINITY;
        let mut cand: Option<(u8, bool, f64, usize)> = None;
        // reverse scan
        let (nscan, dl) = match m.nan_bin {
            None => (m.nbin, true),
            Some(_) if m.nbin > 2 => (m.nbin - 1, true),
            Some(_) => (m.nbin, false),
        };
        let (mut rg, mut rc) = (0.0f64, 0.0f64);
        for t in (1..nscan).rev() {
            rg += h[t][0];
            rc += h[t][1];
            if rc < min_c || rc < p.min_hess {
                continue;
            }
            let lc = n - rc;
            if lc < min_c {
                break;
            }
            let lg = sum_g - rg;
            let g = leaf_gain(lg, lc, p.l2) + leaf_gain(rg, rc, p.l2);
            if g <= shift {
                continue;
            }
            if g > bgain {
                bgain = g;
                cand = Some(((t - 1) as u8, dl, lg, lc as usize));
            }
        }
        // forward scan (NaN right)
        if m.nan_bin.is_some() && m.nbin > 2 {
            let (mut lg, mut lc) = (0.0f64, 0.0f64);
            for (t, hc) in h.iter().enumerate().take(m.nbin - 1) {
                lg += hc[0];
                lc += hc[1];
                if lc < min_c || lc < p.min_hess {
                    continue;
                }
                let rc = n - lc;
                if rc < min_c {
                    break;
                }
                let rg = sum_g - lg;
                let g = leaf_gain(lg, lc, p.l2) + leaf_gain(rg, rc, p.l2);
                if g <= shift {
                    continue;
                }
                if g > bgain {
                    bgain = g;
                    cand = Some((t as u8, false, lg, lc as usize));
                }
            }
        }
        if let Some((thr, dl, lg, lc)) = cand {
            let gain = bgain - shift;
            if gain > best.gain {
                best = Split {
                    gain,
                    feat: f,
                    thr,
                    dl,
                    lg,
                    lc,
                };
            }
        }
    }
    best
}

/// Reusable buffers of one fitting thread.
#[derive(Default)]
pub struct Fitter {
    grad: Vec<f32>,
    score: Vec<f64>,
    bag: Vec<u32>,
    tmp: Vec<u32>,
    inbag: Vec<bool>,
    hists: Vec<Vec<[f64; 2]>>,
    pub trees_built: u64,
}

fn build_hist(
    h: &mut [[f64; 2]],
    idx: &[u32],
    grad: &[f32],
    rows: &[u8],
    used: &[usize],
    uoff: &[usize],
    ub: &[usize],
) {
    for (&f, &o) in used.iter().zip(uoff) {
        let _ = f;
        for c in &mut h[o..o + ub[f]] {
            *c = [0.0, 0.0];
        }
    }
    assert!(used.iter().all(|&f| f < STRIDE));
    for &p in idx {
        let g = grad[p as usize] as f64;
        let row = &rows[p as usize * STRIDE..p as usize * STRIDE + STRIDE];
        for (&f, &o) in used.iter().zip(uoff) {
            // SAFETY: f < STRIDE (asserted above); a bin of feature f is < nbin(f) and o = off[f], so o + bin < total = h.len().
            unsafe {
                let b = *row.get_unchecked(f) as usize;
                let c = h.get_unchecked_mut(o + b);
                c[0] += g;
                c[1] += 1.0;
            }
        }
    }
}

impl Fitter {
    /// Fits `p.trees` trees on the first `m` rows of `mx` with labels `y` (len m).
    pub fn fit(&mut self, bn: &Binner, mx: &Matrix, y: &[f32], p: &Params) -> Model {
        let m = y.len();
        assert!(m <= mx.m);
        let nbag_blocks = m.div_ceil(1024);
        let mut bag_rng: Vec<Lcg> = (0..nbag_blocks)
            .map(|i| Lcg::new(p.seed.wrapping_add(i as u32)))
            .collect();
        let mut col_rng = Lcg::new(p.seed);
        // LightGBM draws one column sample before the first tree (measured: tree t uses draw t + 1)
        if p.col < 1.0 {
            col_rng.sample(
                bn.valid.len(),
                ((bn.valid.len() as f64 * p.col + 0.5) as usize).max(2.min(bn.valid.len())),
            );
        }
        let init = y.iter().map(|&v| v as f64).sum::<f64>() / m as f64;
        self.grad.clear();
        self.grad.resize(m, 0.0);
        self.score.clear();
        self.score.resize(m, init);
        self.inbag.clear();
        self.inbag.resize(m, false);
        self.tmp.resize(m, 0);
        let nslots = p.leaves + 1;
        if self.hists.len() < nslots || self.hists[0].len() < bn.total {
            self.hists = (0..nslots).map(|_| vec![[0.0; 2]; bn.total]).collect();
        }
        let ub: Vec<usize> = bn.maps.iter().map(|x| x.nbin).collect();
        let nvalid = bn.valid.len();
        let k = {
            let r = (nvalid as f64 * p.col + 0.5) as usize;
            r.max(2.min(nvalid))
        };
        let mut model = Model {
            init,
            trees: Vec::with_capacity(p.trees),
        };
        let bagf = p.bag;
        for _it in 0..p.trees {
            // bagging
            self.bag.clear();
            if p.bag < 1.0 {
                for q in 0..m {
                    let f = bag_rng[q >> 10].float();
                    let inb = (f as f64) < bagf;
                    self.inbag[q] = inb;
                    if inb {
                        self.bag.push(q as u32);
                    }
                }
            } else {
                self.bag.extend(0..m as u32);
                self.inbag.fill(true);
            }
            // gradients
            for ((g, &sc), &yq) in self.grad.iter_mut().zip(&self.score).zip(y) {
                *g = (sc - yq as f64) as f32;
            }
            // columns of this tree
            let used: Vec<usize> = if p.col < 1.0 {
                col_rng
                    .sample(nvalid, k)
                    .into_iter()
                    .map(|i| bn.valid[i])
                    .collect()
            } else {
                bn.valid.clone()
            };
            let uoff: Vec<usize> = used.iter().map(|&f| bn.off[f]).collect();
            if _it < 3 && std::env::var_os("PUMP_GBM_DUMP").is_some() {
                eprintln!(
                    "it {_it} m {m} bag {} k {k} used {:?}",
                    self.bag.len(),
                    used
                );
            }
            let tree = self.grow(bn, mx, p, &used, &uoff, &ub);
            self.trees_built += 1;
            let Some(tree) = tree else { break };
            model.trees.push(tree);
        }
        model
    }

    fn grow(
        &mut self,
        bn: &Binner,
        mx: &Matrix,
        p: &Params,
        used: &[usize],
        uoff: &[usize],
        ub: &[usize],
    ) -> Option<Tree> {
        let m = self.grad.len();
        let nb = self.bag.len();
        let sum_g: f64 = self.bag.iter().map(|&q| self.grad[q as usize] as f64).sum();
        let mut free: Vec<usize> = (1..p.leaves + 1).rev().collect();
        build_hist(
            &mut self.hists[0],
            &self.bag,
            &self.grad,
            &mx.rows,
            used,
            uoff,
            ub,
        );
        let mut root = Leaf {
            b: 0,
            c: nb,
            g: sum_g,
            slot: 0,
            sp: NO_SPLIT,
            parent: -1,
            is_left: false,
        };
        if nb >= 2 * p.min_child {
            root.sp = best_split(&self.hists[0], bn, used, sum_g, nb, p);
        }
        let mut leaves = vec![root];
        let mut nodes: Vec<Node> = Vec::new();
        while leaves.len() < p.leaves {
            let mut bi = 0usize;
            let mut bg = f64::NEG_INFINITY;
            for (i, l) in leaves.iter().enumerate() {
                if l.sp.gain > bg {
                    bg = l.sp.gain;
                    bi = i;
                }
            }
            if bg <= 0.0 {
                break;
            }
            let lf = leaves[bi];
            let sp = lf.sp;
            // partition rows of the leaf
            let col = &mx.cols[sp.feat * mx.m..sp.feat * mx.m + m];
            let nanb = bn.maps[sp.feat].nan_bin.map_or(NO_BIN, |b| b as u16);
            self.tmp[lf.b..lf.b + lf.c].copy_from_slice(&self.bag[lf.b..lf.b + lf.c]);
            let (mut l, mut r) = (lf.b, lf.b + sp.lc);
            for j in lf.b..lf.b + lf.c {
                let q = self.tmp[j];
                let b = col[q as usize];
                let left = if b as u16 == nanb { sp.dl } else { b <= sp.thr };
                if left {
                    self.bag[l] = q;
                    l += 1;
                } else {
                    self.bag[r] = q;
                    r += 1;
                }
            }
            debug_assert!(l == lf.b + sp.lc && r == lf.b + lf.c);
            let (lc, rc) = (sp.lc, lf.c - sp.lc);
            let (lg, rg) = (sp.lg, lf.g - sp.lg);
            // node
            let nid = nodes.len() as i32;
            let new_leaf = leaves.len() as i32;
            nodes.push(Node {
                feat: sp.feat as u8,
                thr: sp.thr,
                dl: sp.dl,
                nanb,
                l: !(bi as i32),
                r: !new_leaf,
            });
            if lf.parent >= 0 {
                let pn = &mut nodes[lf.parent as usize];
                if lf.is_left {
                    pn.l = nid;
                } else {
                    pn.r = nid;
                }
            }
            // histograms: build the smaller child, subtract for the larger
            let small_left = lc <= rc;
            let fresh = free.pop().expect("slot");
            let (sb, sc) = if small_left {
                (lf.b, lc)
            } else {
                (lf.b + lc, rc)
            };
            {
                let (a, b) = (lf.slot.min(fresh), lf.slot.max(fresh));
                let (lo, hi) = self.hists.split_at_mut(b);
                let (hp, hs) = if lf.slot < fresh {
                    (&mut lo[a], &mut hi[0])
                } else {
                    (&mut hi[0], &mut lo[a])
                };
                // hp = parent slot, hs = fresh slot
                build_hist(
                    hs,
                    &self.bag[sb..sb + sc],
                    &self.grad,
                    &mx.rows,
                    used,
                    uoff,
                    ub,
                );
                for (c, s) in hp.iter_mut().zip(hs.iter()) {
                    c[0] -= s[0];
                    c[1] -= s[1];
                }
            }
            // the parent slot now holds the larger child
            let (lslot, rslot) = if small_left {
                (fresh, lf.slot)
            } else {
                (lf.slot, fresh)
            };
            let left = Leaf {
                b: lf.b,
                c: lc,
                g: lg,
                slot: lslot,
                sp: NO_SPLIT,
                parent: nid,
                is_left: true,
            };
            let right = Leaf {
                b: lf.b + lc,
                c: rc,
                g: rg,
                slot: rslot,
                sp: NO_SPLIT,
                parent: nid,
                is_left: false,
            };
            leaves[bi] = left;
            leaves.push(right);
            for i in [bi, leaves.len() - 1] {
                let l = leaves[i];
                if l.c >= 2 * p.min_child {
                    leaves[i].sp = best_split(&self.hists[l.slot], bn, used, l.g, l.c, p);
                }
            }
        }
        if leaves.len() < 2 {
            return None;
        }
        let val: Vec<f64> = leaves
            .iter()
            .map(|l| -l.g / (l.c as f64 + p.l2) * p.lr)
            .collect();
        // scores: in-bag rows by the partition, the others by traversal
        for (i, l) in leaves.iter().enumerate() {
            for &q in &self.bag[l.b..l.b + l.c] {
                self.score[q as usize] += val[i];
            }
        }
        let tree = Tree { nodes, val };
        for q in 0..m {
            if !self.inbag[q] {
                let row = &mx.rows[q * STRIDE..q * STRIDE + STRIDE];
                self.score[q] += tree.predict(row);
            }
        }
        Some(tree)
    }
}
