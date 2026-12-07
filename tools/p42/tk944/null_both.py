#!/usr/bin/env python3
"""TK-944 (PS-1216 b, post-hoc): how many rank cells look good in BOTH years by chance — real count vs 200 within-year shuffles of (kind, pnl).

  TK944_RANK=1 python3 null_both.py <features.csv> [nshuf=200]

Statistic per cell and year: z = (V − E[V]) / SD[V] under random skip of the same count (normal approx.) or random permutation of the size vector.
Count of cells with z > 0,67 (≈ 75th pct) in both years, per base and for both bases at once (K0 and K5N share trades, so the joint shuffle
permutes outcomes by signal key across both bases). Also: rank correlations between the leading measures.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cells as C  # noqa: E402


def zs(M, Z, p):
    n = len(p)
    mu, var = p.mean(), p.var()
    k = M.sum(1)
    E = -k * mu
    SD = np.sqrt(np.maximum(k * var * (1 - k / n) * n / max(n - 1, 1), 1e-9))
    zk = (-(M * p).sum(1) - E) / SD
    d = Z - 1
    Vz = (d * p).sum(1)
    SDz = np.sqrt(np.maximum((d ** 2).sum(1) * var * n / (n - 1), 1e-9))
    return np.concatenate([zk, Vz / SDz])


def main():
    fp = sys.argv[1]
    nshuf = int(sys.argv[2]) if len(sys.argv) > 2 else 200
    D = C.load(fp)
    defs = C.cell_defs(D[("K0", "2025")]["X"])
    names = [x[0] for x in defs if x[2] in ("top", "bot")] + [x[0] for x in defs if x[2] not in ("top", "bot")]
    MZ = {k: C.apply(defs, d["X"]) for k, d in D.items()}
    rng = np.random.default_rng(9442)
    # joint shuffle key: (year, sym, sig) → same permuted outcome in both bases
    def stat(perm):
        Zc = {}
        for (b, y), d in D.items():
            p = d["pnl"] if perm is None else perm[(b, y)]
            M, Z = MZ[(b, y)]
            Zc[(b, y)] = zs(M, Z, p)
        out = {}
        for b in C.BASES:
            out[b] = (Zc[(b, "2025")] > 0.67) & (Zc[(b, "2026")] > 0.67)
        out["both"] = out["K5N"] & out["K0"]
        return out, Zc
    real, Zr = stat(None)
    null = {k: [] for k in real}
    for _ in range(nshuf):
        perm = {}
        for y in C.YEARS:
            keys = sorted({(e["sym"], e["sig"]) for b in C.BASES for e in D[(b, y)]["tr"]})
            sh = rng.permutation(len(keys))
            # outcome of a key = the K0 trade (or K5N if absent) at the permuted key; pnl differs by base only by trade presence
            src = {}
            for b in ("K5N", "K0"):
                for e in D[(b, y)]["tr"]:
                    src[(b, (e["sym"], e["sig"]))] = e["pnl"]
            mp = {keys[i]: keys[sh[i]] for i in range(len(keys))}
            for b in C.BASES:
                pool = [v for (bb, k), v in src.items() if bb == b]
                arr = []
                for e in D[(b, y)]["tr"]:
                    k2 = mp[(e["sym"], e["sig"])]
                    arr.append(src.get((b, k2), src.get(("K0", k2), src.get(("K5N", k2)))))
                perm[(b, y)] = np.array(arr)
        s, _ = stat(perm)
        for k in s:
            null[k].append(int(s[k].sum()))
    for k in real:
        a = np.array(null[k])
        print(f"{k}: real {int(real[k].sum())} of {len(names)} cells; null mean {a.mean():.1f}, 95th {np.quantile(a, 0.95):.0f}, P(null ≥ real) {np.mean(a >= real[k].sum()):.3f}")
    print("cells good in both years on both bases:", [names[i] for i in np.flatnonzero(real["both"])])
    # correlations among leading measures (pooled, K0 rows)
    cols = ["vov_30", "tick_7", "tick_30", "natr_1", "natr_30", "cs_1", "pb_take_7", "fb15_30", "fb60_30", "npierce_7", "rep_30"]
    X = np.vstack([D[("K0", y)]["X"] for y in C.YEARS])
    J = [C.COLS.index(c) for c in cols]
    S = X[:, J]
    ok = np.all(np.isfinite(S), axis=1)
    from scipy.stats import spearmanr
    r = spearmanr(S[ok]).correlation
    print("spearman (K0 ranks, n =", ok.sum(), ")")
    print("          " + " ".join(f"{c[:8]:>8}" for c in cols))
    for i, c in enumerate(cols):
        print(f"{c[:9]:>9} " + " ".join(f"{r[i, j]:8.2f}" for j in range(len(cols))))


if __name__ == "__main__":
    main()
