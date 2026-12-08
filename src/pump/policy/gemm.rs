//! f32 matrix kernels of the policy network (TK-965 amendment 8): AVX2 + FMA micro-kernels when the CPU has them, scalar
//! loops otherwise. Every output element is the sequential sum over the reduction index (starting from the value already in
//! C when `acc`), so the result of a row does not depend on which other rows are in the batch or on the tile it lands in:
//! the merged and the unmerged evaluation (exactness gate) produce the same bits.
//!
//! * `gemm_nn`: C[m×n] (+)= A[m×k] · B[k×n] (row-major, leading dimensions `lda`, `ldb`, `ldc`; n multiple of 16).
//! * `gemm_tn`: C[mi×n] (+)= Aᵀ · B with A[rows×mi], B[rows×n] (weight gradients; n multiple of 16).

#![allow(clippy::too_many_arguments, clippy::needless_range_loop)]

use std::sync::OnceLock;

fn fast() -> bool {
    static F: OnceLock<bool> = OnceLock::new();
    *F.get_or_init(|| {
        #[cfg(target_arch = "x86_64")]
        {
            std::arch::is_x86_feature_detected!("avx2")
                && std::arch::is_x86_feature_detected!("fma")
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            false
        }
    })
}

/// 6 × 16 tile with the twelve accumulators in named registers (the generic tile keeps them in an array).
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn nn_tile6(
    k: usize,
    a: *const f32,
    lda: usize,
    b: *const f32,
    ldb: usize,
    c: *mut f32,
    ldc: usize,
    acc: bool,
) {
    use std::arch::x86_64::*;
    let z = _mm256_setzero_ps();
    let (mut c00, mut c01, mut c10, mut c11, mut c20, mut c21) = (z, z, z, z, z, z);
    let (mut c30, mut c31, mut c40, mut c41, mut c50, mut c51) = (z, z, z, z, z, z);
    if acc {
        c00 = _mm256_loadu_ps(c);
        c01 = _mm256_loadu_ps(c.add(8));
        c10 = _mm256_loadu_ps(c.add(ldc));
        c11 = _mm256_loadu_ps(c.add(ldc + 8));
        c20 = _mm256_loadu_ps(c.add(2 * ldc));
        c21 = _mm256_loadu_ps(c.add(2 * ldc + 8));
        c30 = _mm256_loadu_ps(c.add(3 * ldc));
        c31 = _mm256_loadu_ps(c.add(3 * ldc + 8));
        c40 = _mm256_loadu_ps(c.add(4 * ldc));
        c41 = _mm256_loadu_ps(c.add(4 * ldc + 8));
        c50 = _mm256_loadu_ps(c.add(5 * ldc));
        c51 = _mm256_loadu_ps(c.add(5 * ldc + 8));
    }
    let (a0, a1, a2, a3, a4, a5) = (
        a,
        a.add(lda),
        a.add(2 * lda),
        a.add(3 * lda),
        a.add(4 * lda),
        a.add(5 * lda),
    );
    let mut bp = b;
    for kk in 0..k {
        let b0 = _mm256_loadu_ps(bp);
        let b1 = _mm256_loadu_ps(bp.add(8));
        bp = bp.add(ldb);
        let x = _mm256_set1_ps(*a0.add(kk));
        c00 = _mm256_fmadd_ps(x, b0, c00);
        c01 = _mm256_fmadd_ps(x, b1, c01);
        let x = _mm256_set1_ps(*a1.add(kk));
        c10 = _mm256_fmadd_ps(x, b0, c10);
        c11 = _mm256_fmadd_ps(x, b1, c11);
        let x = _mm256_set1_ps(*a2.add(kk));
        c20 = _mm256_fmadd_ps(x, b0, c20);
        c21 = _mm256_fmadd_ps(x, b1, c21);
        let x = _mm256_set1_ps(*a3.add(kk));
        c30 = _mm256_fmadd_ps(x, b0, c30);
        c31 = _mm256_fmadd_ps(x, b1, c31);
        let x = _mm256_set1_ps(*a4.add(kk));
        c40 = _mm256_fmadd_ps(x, b0, c40);
        c41 = _mm256_fmadd_ps(x, b1, c41);
        let x = _mm256_set1_ps(*a5.add(kk));
        c50 = _mm256_fmadd_ps(x, b0, c50);
        c51 = _mm256_fmadd_ps(x, b1, c51);
    }
    _mm256_storeu_ps(c, c00);
    _mm256_storeu_ps(c.add(8), c01);
    _mm256_storeu_ps(c.add(ldc), c10);
    _mm256_storeu_ps(c.add(ldc + 8), c11);
    _mm256_storeu_ps(c.add(2 * ldc), c20);
    _mm256_storeu_ps(c.add(2 * ldc + 8), c21);
    _mm256_storeu_ps(c.add(3 * ldc), c30);
    _mm256_storeu_ps(c.add(3 * ldc + 8), c31);
    _mm256_storeu_ps(c.add(4 * ldc), c40);
    _mm256_storeu_ps(c.add(4 * ldc + 8), c41);
    _mm256_storeu_ps(c.add(5 * ldc), c50);
    _mm256_storeu_ps(c.add(5 * ldc + 8), c51);
}

/// Same for Aᵀ B: the six A values of a row of A are contiguous.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn tn_tile6(
    rows: usize,
    a: *const f32,
    lda: usize,
    b: *const f32,
    ldb: usize,
    c: *mut f32,
    ldc: usize,
    acc: bool,
) {
    use std::arch::x86_64::*;
    let z = _mm256_setzero_ps();
    let (mut c00, mut c01, mut c10, mut c11, mut c20, mut c21) = (z, z, z, z, z, z);
    let (mut c30, mut c31, mut c40, mut c41, mut c50, mut c51) = (z, z, z, z, z, z);
    if acc {
        c00 = _mm256_loadu_ps(c);
        c01 = _mm256_loadu_ps(c.add(8));
        c10 = _mm256_loadu_ps(c.add(ldc));
        c11 = _mm256_loadu_ps(c.add(ldc + 8));
        c20 = _mm256_loadu_ps(c.add(2 * ldc));
        c21 = _mm256_loadu_ps(c.add(2 * ldc + 8));
        c30 = _mm256_loadu_ps(c.add(3 * ldc));
        c31 = _mm256_loadu_ps(c.add(3 * ldc + 8));
        c40 = _mm256_loadu_ps(c.add(4 * ldc));
        c41 = _mm256_loadu_ps(c.add(4 * ldc + 8));
        c50 = _mm256_loadu_ps(c.add(5 * ldc));
        c51 = _mm256_loadu_ps(c.add(5 * ldc + 8));
    }
    let (mut ap, mut bp) = (a, b);
    for _ in 0..rows {
        let b0 = _mm256_loadu_ps(bp);
        let b1 = _mm256_loadu_ps(bp.add(8));
        bp = bp.add(ldb);
        let x = _mm256_set1_ps(*ap);
        c00 = _mm256_fmadd_ps(x, b0, c00);
        c01 = _mm256_fmadd_ps(x, b1, c01);
        let x = _mm256_set1_ps(*ap.add(1));
        c10 = _mm256_fmadd_ps(x, b0, c10);
        c11 = _mm256_fmadd_ps(x, b1, c11);
        let x = _mm256_set1_ps(*ap.add(2));
        c20 = _mm256_fmadd_ps(x, b0, c20);
        c21 = _mm256_fmadd_ps(x, b1, c21);
        let x = _mm256_set1_ps(*ap.add(3));
        c30 = _mm256_fmadd_ps(x, b0, c30);
        c31 = _mm256_fmadd_ps(x, b1, c31);
        let x = _mm256_set1_ps(*ap.add(4));
        c40 = _mm256_fmadd_ps(x, b0, c40);
        c41 = _mm256_fmadd_ps(x, b1, c41);
        let x = _mm256_set1_ps(*ap.add(5));
        c50 = _mm256_fmadd_ps(x, b0, c50);
        c51 = _mm256_fmadd_ps(x, b1, c51);
        ap = ap.add(lda);
    }
    _mm256_storeu_ps(c, c00);
    _mm256_storeu_ps(c.add(8), c01);
    _mm256_storeu_ps(c.add(ldc), c10);
    _mm256_storeu_ps(c.add(ldc + 8), c11);
    _mm256_storeu_ps(c.add(2 * ldc), c20);
    _mm256_storeu_ps(c.add(2 * ldc + 8), c21);
    _mm256_storeu_ps(c.add(3 * ldc), c30);
    _mm256_storeu_ps(c.add(3 * ldc + 8), c31);
    _mm256_storeu_ps(c.add(4 * ldc), c40);
    _mm256_storeu_ps(c.add(4 * ldc + 8), c41);
    _mm256_storeu_ps(c.add(5 * ldc), c50);
    _mm256_storeu_ps(c.add(5 * ldc + 8), c51);
}

/// RL2_GENERIC_KERNEL=1 selects the array-accumulator tiles (kernel comparison in the bench).
fn explicit() -> bool {
    static F: OnceLock<bool> = OnceLock::new();
    *F.get_or_init(|| std::env::var_os("RL2_GENERIC_KERNEL").is_none())
}

/// Rows per micro-tile.
const MR: usize = 6;

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn nn_tile<const R: usize>(
    k: usize,
    a: *const f32,
    lda: usize,
    b: *const f32,
    ldb: usize,
    c: *mut f32,
    ldc: usize,
    acc: bool,
) {
    use std::arch::x86_64::*;
    let mut c0 = [_mm256_setzero_ps(); R];
    let mut c1 = [_mm256_setzero_ps(); R];
    if acc {
        for r in 0..R {
            c0[r] = _mm256_loadu_ps(c.add(r * ldc));
            c1[r] = _mm256_loadu_ps(c.add(r * ldc + 8));
        }
    }
    for kk in 0..k {
        let b0 = _mm256_loadu_ps(b.add(kk * ldb));
        let b1 = _mm256_loadu_ps(b.add(kk * ldb + 8));
        for r in 0..R {
            let av = _mm256_set1_ps(*a.add(r * lda + kk));
            c0[r] = _mm256_fmadd_ps(av, b0, c0[r]);
            c1[r] = _mm256_fmadd_ps(av, b1, c1[r]);
        }
    }
    for r in 0..R {
        _mm256_storeu_ps(c.add(r * ldc), c0[r]);
        _mm256_storeu_ps(c.add(r * ldc + 8), c1[r]);
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn tn_tile<const R: usize>(
    rows: usize,
    a: *const f32,
    lda: usize,
    b: *const f32,
    ldb: usize,
    c: *mut f32,
    ldc: usize,
    acc: bool,
) {
    use std::arch::x86_64::*;
    let mut c0 = [_mm256_setzero_ps(); R];
    let mut c1 = [_mm256_setzero_ps(); R];
    if acc {
        for r in 0..R {
            c0[r] = _mm256_loadu_ps(c.add(r * ldc));
            c1[r] = _mm256_loadu_ps(c.add(r * ldc + 8));
        }
    }
    for rr in 0..rows {
        let b0 = _mm256_loadu_ps(b.add(rr * ldb));
        let b1 = _mm256_loadu_ps(b.add(rr * ldb + 8));
        for r in 0..R {
            let av = _mm256_set1_ps(*a.add(rr * lda + r));
            c0[r] = _mm256_fmadd_ps(av, b0, c0[r]);
            c1[r] = _mm256_fmadd_ps(av, b1, c1[r]);
        }
    }
    for r in 0..R {
        _mm256_storeu_ps(c.add(r * ldc), c0[r]);
        _mm256_storeu_ps(c.add(r * ldc + 8), c1[r]);
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn nn_avx(
    m: usize,
    n: usize,
    k: usize,
    a: &[f32],
    lda: usize,
    b: &[f32],
    ldb: usize,
    c: &mut [f32],
    ldc: usize,
    acc: bool,
) {
    let (ap, bp, cp) = (a.as_ptr(), b.as_ptr(), c.as_mut_ptr());
    let ex = explicit();
    let mut i = 0;
    while i < m {
        let rem = (m - i).min(MR);
        for j in (0..n).step_by(16) {
            let (a_, b_, c_) = (ap.add(i * lda), bp.add(j), cp.add(i * ldc + j));
            match rem {
                6 if ex => nn_tile6(k, a_, lda, b_, ldb, c_, ldc, acc),
                6 => nn_tile::<6>(k, a_, lda, b_, ldb, c_, ldc, acc),
                5 => nn_tile::<5>(k, a_, lda, b_, ldb, c_, ldc, acc),
                4 => nn_tile::<4>(k, a_, lda, b_, ldb, c_, ldc, acc),
                3 => nn_tile::<3>(k, a_, lda, b_, ldb, c_, ldc, acc),
                2 => nn_tile::<2>(k, a_, lda, b_, ldb, c_, ldc, acc),
                _ => nn_tile::<1>(k, a_, lda, b_, ldb, c_, ldc, acc),
            }
        }
        i += rem;
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn tn_avx(
    rows: usize,
    mi: usize,
    n: usize,
    a: &[f32],
    lda: usize,
    b: &[f32],
    ldb: usize,
    c: &mut [f32],
    ldc: usize,
    acc: bool,
) {
    let (ap, bp, cp) = (a.as_ptr(), b.as_ptr(), c.as_mut_ptr());
    let ex = explicit();
    let mut i = 0;
    while i < mi {
        let rem = (mi - i).min(MR);
        for j in (0..n).step_by(16) {
            let (a_, b_, c_) = (ap.add(i), bp.add(j), cp.add(i * ldc + j));
            match rem {
                6 if ex => tn_tile6(rows, a_, lda, b_, ldb, c_, ldc, acc),
                6 => tn_tile::<6>(rows, a_, lda, b_, ldb, c_, ldc, acc),
                5 => tn_tile::<5>(rows, a_, lda, b_, ldb, c_, ldc, acc),
                4 => tn_tile::<4>(rows, a_, lda, b_, ldb, c_, ldc, acc),
                3 => tn_tile::<3>(rows, a_, lda, b_, ldb, c_, ldc, acc),
                2 => tn_tile::<2>(rows, a_, lda, b_, ldb, c_, ldc, acc),
                _ => tn_tile::<1>(rows, a_, lda, b_, ldb, c_, ldc, acc),
            }
        }
        i += rem;
    }
}

/// C[m×n] (+)= A[m×k] · B[k×n].
pub fn gemm_nn(
    m: usize,
    n: usize,
    k: usize,
    a: &[f32],
    lda: usize,
    b: &[f32],
    ldb: usize,
    c: &mut [f32],
    ldc: usize,
    acc: bool,
) {
    assert!(n.is_multiple_of(16));
    if m == 0 || k == 0 {
        if !acc {
            for i in 0..m {
                c[i * ldc..i * ldc + n].fill(0.0);
            }
        }
        return;
    }
    assert!(
        a.len() >= (m - 1) * lda + k
            && b.len() >= (k - 1) * ldb + n
            && c.len() >= (m - 1) * ldc + n
    );
    #[cfg(target_arch = "x86_64")]
    if fast() {
        // SAFETY: the CPU has AVX2 + FMA (checked) and the slices cover every access (asserted above).
        unsafe { nn_avx(m, n, k, a, lda, b, ldb, c, ldc, acc) };
        return;
    }
    for i in 0..m {
        for j in 0..n {
            let mut s = if acc { c[i * ldc + j] } else { 0.0 };
            for kk in 0..k {
                s = a[i * lda + kk].mul_add(b[kk * ldb + j], s);
            }
            c[i * ldc + j] = s;
        }
    }
}

/// C[mi×n] (+)= Aᵀ · B with A[rows×mi] (leading dimension lda), B[rows×n].
pub fn gemm_tn(
    rows: usize,
    mi: usize,
    n: usize,
    a: &[f32],
    lda: usize,
    b: &[f32],
    ldb: usize,
    c: &mut [f32],
    ldc: usize,
    acc: bool,
) {
    assert!(n.is_multiple_of(16));
    if rows == 0 || mi == 0 {
        if !acc {
            for i in 0..mi {
                c[i * ldc..i * ldc + n].fill(0.0);
            }
        }
        return;
    }
    assert!(
        a.len() >= (rows - 1) * lda + mi
            && b.len() >= (rows - 1) * ldb + n
            && c.len() >= (mi - 1) * ldc + n
    );
    #[cfg(target_arch = "x86_64")]
    if fast() {
        // row chunks keep the A / B blocks in the L2 cache while every output tile uses them; each element is still the one
        // sequential fused sum over the rows, so the chunking does not change a bit
        const CH: usize = 256;
        let mut r0 = 0;
        while r0 < rows {
            let m = (rows - r0).min(CH);
            // SAFETY: as in `gemm_nn`.
            unsafe {
                tn_avx(
                    m,
                    mi,
                    n,
                    &a[r0 * lda..],
                    lda,
                    &b[r0 * ldb..],
                    ldb,
                    c,
                    ldc,
                    acc || r0 > 0,
                )
            };
            r0 += m;
        }
        return;
    }
    for i in 0..mi {
        for j in 0..n {
            let mut s = if acc { c[i * ldc + j] } else { 0.0 };
            for r in 0..rows {
                s = a[r * lda + i].mul_add(b[r * ldb + j], s);
            }
            c[i * ldc + j] = s;
        }
    }
}
