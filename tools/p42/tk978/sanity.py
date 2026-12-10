#!/usr/bin/env python3
"""TK-978 label-free feature sanity (critic C2 / C3) on coin-days already run by `flow.py run`:

  python3 sanity.py <store dir> <walls dir> <eps dir> <flow out dir> <out.json> SYM:DAY …

Per feature: nan %, zero %, p1 / p50 / p99. Range checks: cwf30, still30 ∈ [0, 1]; absorb30_P = 0 where ZL < 0,8 · P. The share of frames
with canc10_lvl_P < W canc10_P (gross per-level cancels vs W's net decrease − prints) and the correlation of the kernel 10-s fill $ at Z ÷ P
with W fill10_P. C3: P = ZL ÷ W ZL_P is the wall's running peak only if the kernel ZL equals W's zl — checked as P non-decreasing in τ
within each episode (relative 1e-4) and ZL ≤ P.
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import flow  # noqa: E402
from flow import GFEATS, FILL, load_store, run_kernel, frames_of  # noqa: E402


def fill10(ev_t, ev_s, ev_k, ev_y, ev_u, tau, side, cidx):
    """kernel fill $ at Z (c ± 2) on the wall side in [τ − 10 s, τ) per frame."""
    f = ev_y == FILL
    t, s, k, u = ev_t[f], ev_s[f], ev_k[f], ev_u[f]
    out = np.zeros(len(tau))
    for i in range(len(tau)):
        a, b = np.searchsorted(t, tau[i] - 10_000, "left"), np.searchsorted(t, tau[i], "left")
        es = 1 if side[i] == 0 else 0
        m = (s[a:b] == es) & (np.abs(k[a:b] - cidx[i]) <= 2)
        out[i] = u[a:b][m].sum()
    return out


def one(store, walls, eps, fo, sym, day):
    g = np.load(f"{fo}/feat/{sym}/{day}.npz")
    X, M, E, FI = frames_of(walls, eps, sym, day)
    W = X[g["idx"]]
    G = g["G"].astype(np.float64)
    meta, A, S = load_store(f"{store}/{sym}/{day}.t956")
    z = np.zeros(0, np.int64)
    _, (ev_t, ev_s, ev_k, ev_y, ev_u, *_r) = run_kernel(A, True, z, z, z)
    cidx = (E["c"][g["idx"]] - S["k0"] - S["kmin"]).astype(np.int64)
    side = E["ask"][g["idx"]].astype(np.int64)
    f10 = fill10(ev_t, ev_s, ev_k, ev_y, ev_u, g["tau"], side, cidx)
    P = g["P"]
    zl = g["zl"]
    o = np.lexsort((g["tau"], g["ep"]))
    same = g["ep"][o][1:] == g["ep"][o][:-1]
    dP = P[o][1:] < P[o][:-1] * (1 - 1e-4)
    return dict(G=G, Wc=W[:, FI["canc10_P"]].astype(np.float64), Wf=W[:, FI["fill10_P"]].astype(np.float64), kf=f10 / P, P=P, zl=zl,
                p_drop=int((same & dP).sum()), p_pairs=int(same.sum()), zl_gt_P=int((zl > P * (1 + 1e-4)).sum()))


def main(store, walls, eps, fo, outp, days):
    parts = []
    for a in days:
        sym, day = a.split(":")
        parts.append(one(store, walls, eps, fo, sym, day))
        print(a, "frames", len(parts[-1]["P"]), flush=True)
    cat = {k: np.concatenate([p[k] for p in parts]) if isinstance(parts[0][k], np.ndarray) else sum(p[k] for p in parts) for k in parts[0]}
    G = cat["G"]
    res = dict(frames=int(len(G)), feats={})
    for i, f in enumerate(GFEATS):
        x = G[:, i]
        fin = x[np.isfinite(x)]
        res["feats"][f] = dict(nan_pct=float(100 * np.mean(~np.isfinite(x))), zero_pct=float(100 * np.mean(fin == 0)) if len(fin) else None,
                               p1=float(np.percentile(fin, 1)) if len(fin) else None, p50=float(np.median(fin)) if len(fin) else None,
                               p99=float(np.percentile(fin, 99)) if len(fin) else None)
    gi = {f: i for i, f in enumerate(GFEATS)}
    for f in ("cwf30", "still30"):
        x = G[:, gi[f]]
        res[f"{f}_outside_0_1"] = int(np.sum(np.isfinite(x) & ((x < 0) | (x > 1))))
    ab = G[:, gi["absorb30_P"]]
    low = cat["zl"] < 0.8 * cat["P"]
    res["absorb_nonzero_where_zl_lt_08P"] = int(np.sum(low & (ab != 0)))
    res["absorb_frames_zl_lt_08P"] = int(low.sum())
    c = G[:, gi["canc10_lvl_P"]]
    m = np.isfinite(c) & np.isfinite(cat["Wc"])
    res["canc_lvl_lt_W_canc_share"] = float(np.mean(c[m] < cat["Wc"][m] - 1e-6))
    res["canc_lvl_lt_W_canc_frames"] = [int(np.sum(c[m] < cat["Wc"][m] - 1e-6)), int(m.sum())]
    res["canc_lvl_lt_W_canc_median_gap"] = float(np.median((cat["Wc"][m] - c[m])[c[m] < cat["Wc"][m] - 1e-6])) if np.any(c[m] < cat["Wc"][m] - 1e-6) else None
    m2 = np.isfinite(cat["kf"]) & np.isfinite(cat["Wf"])
    res["fill10_corr_pearson"] = float(np.corrcoef(cat["kf"][m2], cat["Wf"][m2])[0, 1])
    from scipy.stats import spearmanr
    res["fill10_corr_spearman"] = float(spearmanr(cat["kf"][m2], cat["Wf"][m2]).correlation)
    res["fill10_both_zero_pct"] = float(100 * np.mean((cat["kf"][m2] == 0) & (cat["Wf"][m2] == 0)))
    res["fill10_ratio_p50_where_both_pos"] = float(np.median(cat["kf"][m2][(cat["kf"][m2] > 0) & (cat["Wf"][m2] > 0)] /
                                                            cat["Wf"][m2][(cat["kf"][m2] > 0) & (cat["Wf"][m2] > 0)]))
    res["C3"] = dict(P_drop_within_episode=cat["p_drop"], consecutive_pairs=cat["p_pairs"], zl_gt_P=cat["zl_gt_P"])
    json.dump(res, open(outp, "w"), indent=1)
    print(json.dumps(res, indent=1))


if __name__ == "__main__":
    a = sys.argv[1:]
    main(a[0], a[1], a[2], a[3], a[4], a[5:])
    del flow
