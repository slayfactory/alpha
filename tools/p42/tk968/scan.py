#!/usr/bin/env python3
"""TK-968 critic FIX 2 / 3 scan over all TK-955 setups (one process):
  k      the effective book grid as a multiple of the TK-955 tick g (gcd of the replayed prices): the largest k in KS with ≥ 99,9 % of the
         book rows in [t − 4 min, max(t + 3 min, exit)] on the k·g grid (≥ 500 rows; else 1);
  norm5  check of the rebinning approximation on k = 1 setups: norm5[d] vs Σ norm1[d − 2 … d + 2] (d = 2, the L normal of TK-950);
  no-normal rows: the coverage record of setups without normals (FIX 3).
Out: <out>/scan.tsv.   python3 scan.py <tk955 win root> <out dir>   (PYTHONPATH = tk955 code)"""
import json
import os
import sys

import numpy as np
from window import Window

KS = (100, 50, 25, 20, 10, 5, 4, 3, 2)
root, out = sys.argv[1], sys.argv[2]


def eff_k(bp, g):
    if len(bp) < 500:
        return 1, 1.0
    for k in KS:
        sh = float((bp % (k * g) == 0).mean())
        if sh >= 0.999:
            return k, sh
    return 1, 1.0


with open(f"{out}/scan.tsv", "w") as fo:
    fo.write("i\tday\tsym\tev\tout\ttick\tk\tshare\tnrows\tn_norm\tnorm_file\tn5_ratio\tstatus\treplay_start_rel_w0_min\tunverified_s\tob_missing\tverified_note\n")
    for i, l in enumerate(open(f"{root}/meta.jsonl")):
        m = json.loads(l)
        t = int(m["t"]); ex = int(m["exit"]) if m.get("exit") else 0
        lo, hi = t - 240_000, max(t + 180_000, ex)
        nf = f"{root}/n/{m['sym']}-{m['anchor']}.npz"
        k, sh, nr, r5 = 1, 1.0, 0, ""
        try:
            w = Window(root, dict(m, w0=min(int(m["w0"]), lo)))
            g = int(round(float(m["tick"]) * w.px)) if m.get("tick") else 0
            sel = (w.bt >= lo) & (w.bt <= hi) & (w.bk != 2)
            bp = w.bp[sel].astype(np.int64)
            nr = int(len(bp))
            if g > 0:
                k, sh = eff_k(bp, g)
        except Exception as e:  # noqa: BLE001
            k, sh = -1, 0.0
            print(i, repr(e)[:200], flush=True)
        if os.path.exists(nf):
            z = np.load(nf)
            n1, n5 = z["norm1"], z["norm5"]
            if k == 1 and n1.shape[1] > 5 and n5[0, 2] > 0:
                r5 = f"{float(n1[0, 0:5].sum() / n5[0, 2]):.4f}"
        cov = m.get("cov") or {}
        fo.write("\t".join(str(x) for x in (i, m["day"], m["sym"], m["ev"], m.get("out"), m.get("tick"), k, f"{sh:.6f}", nr, m.get("n_norm"),
                                            int(os.path.exists(nf)), r5, m.get("status"), round((cov.get("replay_start_rel_w0") or 0) / 60000, 1),
                                            cov.get("unverified_s"), len(cov.get("ob_missing") or []), cov.get("tk952_month", ""))) + "\n")
        if i % 200 == 0:
            print(i, flush=True)
