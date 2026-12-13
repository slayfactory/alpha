// TK-1050 one-off microbench (not in the repo): engine indicator loops copied by logic, candidates beside them.
use std::hint::black_box;
use std::time::Instant;
const N_MIN: usize = 80 * 1440;
const SCALE: i64 = 100_000_000;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn f(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
    fn n(&mut self) -> f64 { let (a, b) = (self.f().max(1e-12), self.f()); (-2.0 * a.ln()).sqrt() * (6.283185307 * b).cos() }
}
struct Cols { o: Vec<i64>, h: Vec<i64>, l: Vec<i64>, c: Vec<i64>, qv: Vec<i64> }
fn gen(seed: u64, p0: f64, tick: i64, vol: f64) -> Cols {
    let mut r = Rng(seed | 1);
    let mut cols = Cols { o: vec![0; N_MIN], h: vec![0; N_MIN], l: vec![0; N_MIN], c: vec![0; N_MIN], qv: vec![0; N_MIN] };
    let mut p = (p0 * 1e8) as i64 / tick * tick;
    let mut vs = vol;
    for t in 0..N_MIN {
        if r.f() < 0.02 { continue; }
        vs = (vs * (1.0 + 0.05 * r.n())).clamp(vol * 0.2, vol * 8.0);
        let o = p;
        let ret = vs * r.n() * if r.f() < 0.02 { 6.0 } else { 1.0 };
        let c = ((o as f64 * (1.0 + ret)) as i64 / tick * tick).max(tick);
        let wick = (o as f64 * vs * r.f().powi(2) * 2.0) as i64 / tick * tick;
        cols.o[t] = o; cols.c[t] = c;
        cols.h[t] = o.max(c) + wick; cols.l[t] = (o.min(c) - wick).max(tick);
        cols.qv[t] = (1e5 * 1e3 * (1.0 + r.f() * 50.0) * vs * 1e4) as i64;
        p = c;
    }
    cols
}
fn mul_div(a: i64, b: i64, d: i64) -> i128 {
    if let Some(q) = a.checked_mul(b).and_then(|x| x.checked_div(d)) { return i128::from(q); }
    i128::from(a) * i128::from(b) / i128::from(d)
}
fn tr_prefix(co: &[i64], ch: &[i64], cl: &[i64], cc: &[i64]) -> (Vec<i64>, Vec<u32>) {
    let n = N_MIN;
    let mut trp = vec![0i64; n + 1]; let mut cnt = vec![0u32; n + 1]; let mut prevc = 0i64;
    for t in 0..n {
        let (mut tr, mut c) = (0, 0);
        if co[t] != 0 {
            tr = ch[t] - cl[t];
            if prevc != 0 { tr = tr.max((ch[t] - prevc).abs()).max((cl[t] - prevc).abs()); }
            prevc = cc[t]; c = 1;
        }
        trp[t + 1] = trp[t] + tr; cnt[t + 1] = cnt[t] + c;
    }
    (trp, cnt)
}
fn natr_win(co: &[i64], cc: &[i64], trp: &[i64], cnt: &[u32], p: usize) -> Vec<i32> {
    let n = N_MIN; let mut out = vec![-1i32; n];
    for t in p - 1..n {
        if co[t] == 0 { continue; }
        let k = cnt[t + 1] - cnt[t + 1 - p];
        if (k as usize) * 2 < p { continue; }
        let sum = trp[t + 1] - trp[t + 1 - p];
        let v = match i64::from(k).checked_mul(cc[t]) {
            Some(d) => mul_div(sum, SCALE, d),
            None => i128::from(sum) * i128::from(SCALE) / (i128::from(k) * i128::from(cc[t])),
        };
        out[t] = v.min(i128::from(i32::MAX)) as i32;
    }
    out
}
fn natr_of(co: &[i64], ch: &[i64], cl: &[i64], cc: &[i64], p: usize) -> Vec<i32> {
    let (trp, cnt) = tr_prefix(co, ch, cl, cc);
    natr_win(co, cc, &trp, &cnt, p)
}
fn rv_of(co: &[i64], cc: &[i64], p: usize) -> Vec<i32> {
    let n = N_MIN; let mut sq = vec![0u128; n + 1]; let mut cnt = vec![0u32; n + 1];
    for t in 0..n {
        let (mut r2, mut c) = (0u128, 0);
        if t > 0 && co[t] != 0 && co[t - 1] != 0 {
            let r = i128::from(cc[t] - cc[t - 1]) * i128::from(SCALE) / i128::from(cc[t - 1]);
            r2 = (r * r) as u128; c = 1;
        }
        sq[t + 1] = sq[t] + r2; cnt[t + 1] = cnt[t] + c;
    }
    let mut out = vec![-1i32; n];
    for t in p..n {
        if co[t] == 0 { continue; }
        let k = cnt[t + 1] - cnt[t + 1 - p];
        if (k as usize) * 2 < p { continue; }
        out[t] = (sq[t + 1] - sq[t + 1 - p]).isqrt().min(i32::MAX as u128) as i32;
    }
    out
}
// candidate: one pass for all RV periods, u64 prefix (wrapping), i64 mul-div fast path
fn rv_set_new(co: &[i64], cc: &[i64], ps: &[usize]) -> Vec<Vec<i32>> {
    let n = N_MIN; let mut sq = vec![0u64; n + 1]; let mut cnt = vec![0u32; n + 1];
    for t in 0..n {
        let (mut r2, mut c) = (0u64, 0);
        if t > 0 && co[t] != 0 && co[t - 1] != 0 {
            let d = cc[t] - cc[t - 1];
            let r = match d.checked_mul(SCALE) { Some(x) => i128::from(x / cc[t - 1]), None => i128::from(d) * i128::from(SCALE) / i128::from(cc[t - 1]) };
            r2 = (r * r) as u64; c = 1;
        }
        sq[t + 1] = sq[t].wrapping_add(r2); cnt[t + 1] = cnt[t] + c;
    }
    ps.iter().map(|&p| {
        let mut out = vec![-1i32; n];
        for t in p..n {
            if co[t] == 0 { continue; }
            let k = cnt[t + 1] - cnt[t + 1 - p];
            if (k as usize) * 2 < p { continue; }
            out[t] = sq[t + 1].wrapping_sub(sq[t + 1 - p]).isqrt().min(i32::MAX as u64) as i32;
        }
        out }).collect()
}
fn gcd(mut a: i64, mut b: i64) -> i64 { while b != 0 { (a, b) = (b, a % b); } a }
fn tick_cur(o: &[i64], h: &[i64], l: &[i64], c: &[i64]) -> i64 {
    let mut g = 0i64;
    for col in [o, h, l, c] { for (&v, &oo) in col.iter().zip(o) { if oo != 0 && v > 0 && (g == 0 || v % g != 0) { g = gcd(g, v); } } }
    g
}
struct Dv { tz: u32, inv: u64, lim: u64 }
fn mk(g: u64) -> Dv {
    let tz = g.trailing_zeros(); let odd = g >> tz; let mut inv = odd;
    for _ in 0..6 { inv = inv.wrapping_mul(2u64.wrapping_sub(odd.wrapping_mul(inv))); }
    Dv { tz, inv, lim: u64::MAX / odd }
}
#[inline(always)]
fn divis(d: &Dv, v: u64) -> bool { v.trailing_zeros() >= d.tz && (v >> d.tz).wrapping_mul(d.inv) <= d.lim }
fn tick_new(o: &[i64], h: &[i64], l: &[i64], c: &[i64]) -> i64 {
    let mut g = 0i64; let mut dv: Option<Dv> = None;
    for col in [o, h, l, c] {
        for (&v, &oo) in col.iter().zip(o) {
            if oo != 0 && v > 0 {
                let need = match &dv { None => true, Some(d) => !divis(d, v as u64) };
                if need { g = gcd(g, v); dv = Some(mk(g as u64)); if g == 1 { return 1; } }
            }
        }
    }
    g
}
// decode: unshuffle of 5 planes x 8 bytes x 1440
const DAY: usize = 1440;
fn unshuf_cur(raw: &[u8], d: &mut [u64; 5 * DAY]) {
    for k in 0..5 { for i in 0..DAY { let mut u = 0u64; for b in 0..8 { u |= u64::from(raw[k * 8 * DAY + b * DAY + i]) << (8 * b); } d[k * DAY + i] = u; } }
}
fn unshuf_new(raw: &[u8], d: &mut [u64; 5 * DAY]) {
    d.fill(0);
    for k in 0..5 { for b in 0..8 {
        let pl = &raw[k * 8 * DAY + b * DAY..k * 8 * DAY + (b + 1) * DAY];
        if pl.iter().all(|&x| x == 0) { continue; }
        let dst = &mut d[k * DAY..(k + 1) * DAY];
        for (x, &y) in dst.iter_mut().zip(pl) { *x |= u64::from(y) << (8 * b); }
    } }
}
// rolling median of |r| by log-linear histogram (8 bits: exact < 256, 128 sub-buckets per octave)
const NB: usize = 3200;
#[inline(always)]
fn bidx(v: u32) -> usize {
    if v < 256 { v as usize } else { let msb = 31 - v.leading_zeros(); let sh = msb - 7; 256 + ((sh - 1) as usize) * 128 + ((v >> sh) as usize - 128) }
}
fn blo(i: usize) -> u32 { if i < 256 { i as u32 } else { let j = i - 256; let sh = (j / 128 + 1) as u32; (128 + (j % 128) as u32) << sh } }
struct RollMed { h: Vec<u32>, ptr: usize, below: u32, n: u32, steps: u64 }
impl RollMed {
    fn new() -> Self { RollMed { h: vec![0; NB], ptr: 0, below: 0, n: 0, steps: 0 } }
    #[inline(always)] fn add(&mut self, b: usize) { self.h[b] += 1; self.n += 1; if b < self.ptr { self.below += 1; } }
    #[inline(always)] fn rem(&mut self, b: usize) { self.h[b] -= 1; self.n -= 1; if b < self.ptr { self.below -= 1; } }
    #[inline(always)] fn fix(&mut self) {
        let k = (self.n + 1) / 2;
        while self.below + self.h[self.ptr] < k { self.below += self.h[self.ptr]; self.ptr += 1; self.steps += 1; }
        while self.below >= k && self.ptr > 0 { self.ptr -= 1; self.below -= self.h[self.ptr]; self.steps += 1; }
    }
}
fn abs_ret(co: &[i64], cc: &[i64], t: usize) -> Option<u32> {
    if t > 0 && co[t] != 0 && co[t - 1] != 0 { Some(((i128::from(cc[t] - cc[t - 1]) * i128::from(SCALE) / i128::from(cc[t - 1])).unsigned_abs().min(i32::MAX as u128)) as u32) } else { None }
}
fn mad_roll(co: &[i64], cc: &[i64], w: usize, out: &mut [i32], st: &mut (u64, u64)) {
    let mut m = RollMed::new();
    let mut valid = vec![u16::MAX; N_MIN];
    for t in 0..N_MIN {
        if let Some(a) = abs_ret(co, cc, t) { let b = bidx(a); valid[t] = b as u16; m.add(b); }
        if t >= w && valid[t - w] != u16::MAX { m.rem(valid[t - w] as usize); }
        if m.n > 0 { m.fix(); }
        out[t] = if co[t] != 0 && (m.n as usize) * 2 >= w { blo(m.ptr) as i32 } else { -1 };
    }
    *st = (m.steps, N_MIN as u64);
}
fn best<F: FnMut()>(reps: usize, mut f: F) -> f64 {
    let mut b = f64::MAX;
    for _ in 0..reps { let t = Instant::now(); f(); b = b.min(t.elapsed().as_secs_f64()); }
    b * 1e3
}
fn main() {
    let coins = [("cheap 0.5$ tick1e-5", gen(11, 0.5, 1_000, 6e-4)), ("mid 100$ tick1e-3", gen(22, 100.0, 100_000, 4e-4)), ("BTC-like 1e5$ tick0.1", gen(33, 1e5, 10_000_000, 3e-4))];
    for (name, c) in &coins {
        println!("== {name}");
        let (o, h, l, cc) = (&c.o, &c.h, &c.l, &c.c);
        // current: natr 5/15/30/60 (each tr_prefix) ; +1 tr_prefix for squeeze
        let cur = best(9, || { for p in [5usize, 15, 30, 60] { black_box(natr_of(o, h, l, cc, p)); } black_box(tr_prefix(o, h, l, cc)); });
        let new = best(9, || { let (a, b) = tr_prefix(o, h, l, cc); for p in [5usize, 15, 30, 60] { black_box(natr_win(o, cc, &a, &b, p)); } });
        println!("natr set (4 periods + squeeze prefix): cur {cur:.2} ms  shared-prefix {new:.2} ms");
        let one = best(9, || { black_box(natr_of(o, h, l, cc, 30)); });
        let tp = best(9, || { black_box(tr_prefix(o, h, l, cc)); });
        println!("  one natr_of {one:.2} ms, one tr_prefix {tp:.2} ms");
        for p in [5usize, 15, 30, 60] { assert_eq!(natr_of(o, h, l, cc, p), { let (a, b) = tr_prefix(o, h, l, cc); natr_win(o, cc, &a, &b, p) }); }
        let rc = best(9, || { for p in [5usize, 15, 30, 60] { black_box(rv_of(o, cc, p)); } });
        let rn = best(9, || { black_box(rv_set_new(o, cc, &[5, 15, 30, 60])); });
        let a: Vec<Vec<i32>> = [5usize, 15, 30, 60].iter().map(|&p| rv_of(o, cc, p)).collect();
        assert_eq!(a, rv_set_new(o, cc, &[5, 15, 30, 60]));
        println!("rv set (4 periods): cur {rc:.2} ms  one-pass u64 {rn:.2} ms  (equal)");
        let tc = best(9, || { black_box(tick_cur(o, h, l, cc)); });
        let tn = best(9, || { black_box(tick_new(o, h, l, cc)); });
        assert_eq!(tick_cur(o, h, l, cc), tick_new(o, h, l, cc));
        println!("tick(): cur {tc:.2} ms  divisibility-test {tn:.2} ms  (equal, g={})", tick_cur(o, h, l, cc));
        // rolling MAD0
        let mut out = vec![0i32; N_MIN]; let mut st = (0, 0);
        for w in [60usize, 1440, 43200] {
            let t = best(5, || { mad_roll(o, cc, w, &mut out, &mut st); black_box(&out); });
            // verify vs brute force at sampled minutes
            let mut bad = 0; let mut checked = 0;
            for t0 in (w.max(1500)..N_MIN).step_by(997) {
                let mut v: Vec<u32> = (t0 + 1 - w..=t0).filter_map(|t| abs_ret(o, cc, t)).collect();
                if v.is_empty() || v.len() * 2 < w || o[t0] == 0 { continue; }
                v.sort_unstable(); let k = (v.len() + 1) / 2; let ex = v[k - 1];
                checked += 1; if out[t0] != blo(bidx(ex)) as i32 { bad += 1; }
            }
            println!("rolling MAD0 W={w}: {t:.2} ms per coin = {:.1} ns/min, pointer steps/min {:.2}, bucket-match {}/{} ", t * 1e6 / N_MIN as f64, st.0 as f64 / st.1 as f64, checked - bad, checked);
        }
        // quickselect on the window per minute (W=1440), 400 samples
        let mut buf: Vec<u32> = Vec::with_capacity(1440); let mut acc = 0u64;
        let tq = best(5, || { for t0 in (2000..N_MIN).step_by(250) { buf.clear(); buf.extend((t0 + 1 - 1440..=t0).filter_map(|t| abs_ret(o, cc, t))); let k = buf.len() / 2; let (_, m, _) = buf.select_nth_unstable(k); acc += u64::from(*m); } black_box(acc); });
        let ns = (N_MIN - 2000) / 250 + 1;
        println!("window quickselect W=1440: {:.1} us per call ({} calls {:.2} ms)", tq * 1e3 / ns as f64, ns, tq);
        // offline month: 43200 returns
        let rs: Vec<u32> = (1..43201).filter_map(|t| abs_ret(o, cc, t)).collect();
        let t1 = best(9, || { let mut v = rs.clone(); let k = v.len() / 2; black_box(*v.select_nth_unstable(k).1); });
        let t2 = best(9, || { let mut v = rs.clone(); v.sort_unstable(); black_box(v[v.len() / 2]); });
        let t3 = best(9, || { let mut hh = vec![0u32; NB]; for &a in &rs { hh[bidx(a)] += 1; } let mut s = 0; let k = (rs.len() as u32 + 1) / 2; let mut i = 0; while s + hh[i] < k { s += hh[i]; i += 1; } black_box(i); });
        println!("offline month n={}: select_nth {t1:.3} ms, sort {t2:.3} ms, histogram {t3:.3} ms", rs.len());
        // unshuffle
        let mut raw = vec![0u8; 5 * 8 * DAY];
        let mut r = Rng(5);
        for k in 0..5 { let nb = [4usize, 3, 3, 3, 5][k]; for b in 0..nb { for i in 0..DAY { raw[k * 8 * DAY + b * DAY + i] = (r.next() >> 3) as u8; } } }
        let (mut d1, mut d2) = (Box::new([0u64; 5 * DAY]), Box::new([0u64; 5 * DAY]));
        unshuf_cur(&raw, &mut d1); unshuf_new(&raw, &mut d2); assert!(d1[..] == d2[..]);
        let uc = best(99, || { unshuf_cur(black_box(&raw), &mut d1); black_box(&d1); });
        let un = best(99, || { unshuf_new(black_box(&raw), &mut d2); black_box(&d2); });
        println!("unshuffle one day (3.4 of 8 planes non-zero): cur {:.1} us, plane-skip {:.1} us", uc * 1e3, un * 1e3);
    }
}
