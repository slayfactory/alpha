#!/usr/bin/env python3
"""TK-968 speed items 1–3 + the lib968.fit refactor: bit-equality proofs on REAL frames (srv; light: one process, nice 15).

  python3 bitequal.py <feature dir, e.g. /data/tk968/full2>

1. Boot.ci setup-pair matrix: ALL 2 000 draws equal (list == list, no tolerance) to the first version's per-draw loop on real frame-level CIs of the
   eat frames (score −ZL_P: tied at 0 on most walls, a real plateau) — 2026 W, 2025 W+, and the swapped labels (many positives -> the other
   orientation of the matrix); wall times of both paths.
2. q1.single() rank-once: the null counts of one real cell (sig · stop vs rest, 200 draws × 2 years × every column) equal to the per-call auc loop of
   the first version; wall times.
3. lib968.fit: the refactored fit (inner returned, raw / theta options) equals the first version's fit bit for bit (θ, predictions) on a real trade-level
   model; theta=False gives the identical booster (1-thread fits). On the frame-level eat model (4 threads) two successive fits are NOT bit-equal
   (rounding level, measured): the frame-level scores are stored by the fires pass / q2 and loaded, never refitted.
"""
import sys
import time

import numpy as np

import lib968 as L
import q1
from q2 import MAIN_SETS, POST

OK = True


def check(name, cond, detail=""):
    global OK
    OK &= bool(cond)
    print(("PASS " if cond else "FAIL ") + name + (" — " + detail if detail else ""), flush=True)


def fit_old(X, y, order, qs=(2, 5, 10), child_of=None):
    """lib968.fit of the first version, verbatim (2-tuple)."""
    import lightgbm as lgb
    import os
    if os.environ.get("TK968_CHILD_ROWS"):
        child_of = "rows"
    base = int(y.sum()) if (child_of or L.MIN_CHILD_OF) == "pos" else len(y)
    prm = dict(L.PARAMS, min_child_samples=max(15, int(L.MIN_CHILD_FRAC * base)))
    prm["num_threads"] = L.threads(len(y))
    o = np.argsort(order, kind="stable")
    cut = int(len(o) * 0.75)
    inner = lgb.train(prm, lgb.Dataset(X[o[:cut]], y[o[:cut]].astype(float)), num_boost_round=L.TREES)
    ph = inner.predict(X[o[cut:]])
    th = {q: float(np.quantile(ph, 1 - q / 100)) for q in qs}
    th.update({-q: float(np.quantile(ph, q / 100)) for q in qs})
    b = lgb.train(prm, lgb.Dataset(X, y.astype(float)), num_boost_round=L.TREES)
    return b, th


def null_old(A, X, rng, draws):
    """the null loop of q1.single() of the first version, verbatim."""
    nul = []
    for _ in range(draws):
        aa = {}
        for y in ("2025", "2026"):
            m, yy, _ = A[y]
            ys = rng.permutation(yy)
            aa[y] = np.array([L.auc(ys, X[m, c]) for c in range(X.shape[1])])
        nul.append(int(((np.abs(aa["2025"] - 0.5) >= 0.1) & (np.abs(aa["2026"] - 0.5) >= 0.1) & (np.sign(aa["2025"] - 0.5) == np.sign(aa["2026"] - 0.5))).sum()))
    return nul


def main(d):
    t0 = time.time()
    F = L.Frames(d)
    ix, S = F.ix, F.S
    print(f"frames {len(F.tau)} · setups {len(S)} · load {time.time() - t0:.0f} s", flush=True)
    # --- 1. Boot ------------------------------------------------------------------------------------------------------------------
    yr_s = np.array([r["yr"] for r in S])
    t_s = np.array([r["t"] for r in S], np.int64)
    thru = np.array([r["t_thru"] if r.get("t_thru") is not None else 2 ** 62 for r in S], np.int64)
    te_arr = np.array([r["t_eat10"] if r.get("t_eat10") is not None else 2 ** 62 for r in S], np.int64)
    Lp = np.array([float(r["L"]) for r in S])
    tick = np.array([float(r["tick"]) for r in S])
    Nn = np.array([float(r["N"]) for r in S])
    s, tau = F.s, F.tau
    bb = Lp[s] * (1 + F.X[:, ix["bbL_N"]].astype(float) * Nn[s] / 1e4)
    dist = (bb - Lp[s]) / tick[s]
    sel = (~F.bad) & (F.X[:, ix["P_norm"]].astype(float) >= 1) & (tau < te_arr[s]) & (tau < thru[s]) & (dist >= -3 - 1e-6)
    y = (te_arr[s] - tau > 0) & (te_arr[s] - tau <= 2000)
    inW = tau <= t_s[s] + POST
    rows = np.flatnonzero(sel)
    yv, gv, wv, fyv = y[rows], s[rows], inW[rows], yr_s[s][rows]
    score = -np.nan_to_num(F.X[rows, ix["ZL_P"]].astype(float), nan=9e9)
    for name, m, lab in (("2026 W, eat label", wv & (fyv == "2026"), yv), ("2025 W+, eat label", ~wv & (fyv == "2025"), yv),
                         ("2026 W, swapped labels (many positives)", wv & (fyv == "2026"), ~yv)):
        b_ref, b_pair = L.Boot(lab[m], score[m], gv[m]), L.Boot(lab[m], score[m], gv[m])
        t1 = time.time()
        v_ref = b_ref.values("ref")
        t_ref = time.time() - t1
        t1 = time.time()
        v_pair = b_pair.values("pair")
        t_pair = time.time() - t1
        check(f"Boot {name}: all {len(v_ref)} draws bit-equal", v_ref == v_pair and len(v_ref) == 2000,
              f"frames {int(m.sum())}, positives {int(lab[m].sum())}, setups {b_ref.ng}; ref {t_ref:.1f} s, pair {t_pair:.1f} s; ci "
              f"{(float(np.percentile(v_ref, 2.5)), float(np.percentile(v_ref, 97.5)))} == {(float(np.percentile(v_pair, 2.5)), float(np.percentile(v_pair, 97.5)))}; "
              f"auto choice: {'pair' if b_ref._pair_cheaper() else 'ref'}")
    # --- 2. single() null -----------------------------------------------------------------------------------------------------------
    T = [j for j, r in enumerate(S) if r["ev"] == "trade" and r["src"] == "engine"]
    M = q1.moments(F, T)
    out = np.array([S[j]["out"] for j in T])
    yr = np.array([S[j]["yr"] for j in T])
    X = M["sig"]
    A = {}
    for yy in ("2025", "2026"):
        m = (yr == yy) & np.isfinite(X).any(1)
        A[yy] = (m, np.array([o == "stop" for o in out[m]]), None)
    t1 = time.time()
    new = q1.null_counts(A, X, np.random.default_rng(968), draws=200)
    t_new = time.time() - t1
    t1 = time.time()
    old = null_old(A, X, np.random.default_rng(968), 200)
    t_old = time.time() - t1
    check("single(): null counts of one real cell (sig · stop vs rest, 200 draws × 2 years × all columns) bit-equal", new == old,
          f"trades {len(T)}, columns {X.shape[1]}, mean {np.mean(old):.2f}, p95 {np.percentile(old, 95):.0f}; per-call auc loop {t_old:.0f} s, rank-once {t_new:.1f} s")
    # --- 3. fit ---------------------------------------------------------------------------------------------------------------------
    tt = np.array([S[j]["t"] for j in T], np.int64)
    nF = F.X.shape[1]
    Xs = np.hstack([M["sig"], M["pre"]])
    c = F.cols("N")
    Xs = Xs[:, c + [nF + i for i in c]]
    have = np.isfinite(Xs).any(1)
    ys = out == "stop"
    tr = have & (yr == "2025")
    b0, th0 = fit_old(Xs[tr], ys[tr], tt[tr], qs=(5, 10, 20))
    b1, th1, inner = L.fit(Xs[tr], ys[tr], tt[tr], qs=(5, 10, 20))
    b2, th2, in2 = L.fit(Xs[tr], ys[tr], tt[tr], qs=(5, 10, 20), theta=False)
    te = have & (yr == "2026")
    check("fit (trade level, set N, stop): first version == refactored: θ and predictions bit-equal", th0 == th1 and np.array_equal(b0.predict(Xs[te]), b1.predict(Xs[te])))
    check("fit theta=False: identical booster, no inner", in2 is None and np.array_equal(b1.predict(Xs[te]), b2.predict(Xs[te])))
    ho = L.holdout_idx(tt[tr])
    check("fit: the inner model is the one that gave θ (probability space)", float(np.quantile(inner.predict(Xs[tr][ho]), 0.95)) == th1[5])
    cT = F.cols("T")
    tr_f = np.flatnonzero(fyv == "2025")
    t1 = time.time()
    fa, tha, _ = L.fit(F.X[rows[tr_f]][:, cT], yv[tr_f], tau[rows[tr_f]], qs=(2,), child_of="pos", raw=True)
    t_fit = time.time() - t1
    fb, thb, _ = L.fit(F.X[rows[tr_f]][:, cT], yv[tr_f], tau[rows[tr_f]], qs=(2,), child_of="pos", raw=True, theta=False)
    te_f = np.flatnonzero(fyv == "2026")
    pa, pb = fa.predict(F.X[rows[te_f]][:, cT], raw_score=True), fb.predict(F.X[rows[te_f]][:, cT], raw_score=True)
    fc, _, _ = L.fit(F.X[rows[tr_f]][:, cT], yv[tr_f], tau[rows[tr_f]], qs=(2,), child_of="pos", raw=True)
    pc = fc.predict(F.X[rows[te_f]][:, cT], raw_score=True)
    d_ac, d_ab = np.abs(pa - pc).max(), np.abs(pa - pb).max()
    # A frame-level (≥ 200k rows) multi-thread fit is NOT bit-reproducible (float summation order; detcheck.py: 5e-14 on 57 % of the frames). That is why the
    # fires pass stores its frame scores (q1-scores.npz) and q2 stores its (q2-scores.npz): the later passes LOAD them and never refit. Checked here: the
    # run-to-run difference stays at rounding level (it cannot move a threshold-free AUC or a fire by more than the 1e-9 tolerance), the dtype is float64.
    check("frame-level eat model (set T, 2025 -> 2026, raw margin, 4 threads): refits differ only at rounding level (so the scores are stored, never refit)",
          pa.dtype == np.float64 and d_ac < 1e-9 and d_ab < 1e-9,
          f"bit-equal across fits: {np.array_equal(pa, pc)} / theta=False {np.array_equal(pa, pb)}; max |Δ| {d_ac:.1e} / {d_ab:.1e}; "
          f"{len(tr_f)} train frames, {len(te_f)} test frames, fit {t_fit:.0f} s, "
          f"θ q2 (raw) {tha[2]:.3f}, max raw {pa.max():.2f}, float32 saturation (> 16.6) {100 * np.mean(pa > 16.6):.1f} % of the 2026 frames")
    print("ALL PASS" if OK else "SOME FAIL")
    return OK


if __name__ == "__main__":
    sys.exit(0 if main(sys.argv[1]) else 1)
