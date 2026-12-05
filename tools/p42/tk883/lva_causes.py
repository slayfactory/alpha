#!/usr/bin/env python3
"""TK-883: where the collector's missing rows (archive minus websocket stream) of one day are: gap-length bins (a gap = missing rows closer than 2 s to each other), hour-of-day histogram, how much the REST backfill file closes.
  python3 lva_causes.py <work dir> <archive tree aggtrades/> <day> <out.json>
"""
import datetime
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lva_compare import arch_day, bf_day, col_day, dms  # noqa: E402


def main(work, tree, day, out):
    syms = sorted(f[:-4] for f in os.listdir(os.path.join(work, day)) if f.endswith(".npy") and not f.endswith(".bf.npy"))
    bins = [0, 2_000, 10_000, 60_000, 300_000, 3_600_000, 10**12]
    names = ["<2s", "2-10s", "10-60s", "1-5min", "5-60min", ">60min"]
    tot = {"missing": 0, "after_bf": 0, "bins_rows": [0] * 6, "bins_gaps": [0] * 6, "bins_rows_after_bf": [0] * 6}
    hours = np.zeros(24, dtype=np.int64)
    hours_bf = np.zeros(24, dtype=np.int64)
    per_coin = {}
    for s in syms:
        A, C, B = arch_day(tree, s, day), col_day(work, s, day), bf_day(work, s, day)
        if A is None or C is None:
            continue
        ua, ca = np.unique(A, return_counts=True)
        uc, cc = np.unique(C, return_counts=True)
        ub, cb = np.unique(B, return_counts=True)
        u = np.union1d(np.union1d(ua, uc), ub)
        xa, xc, xb = (np.zeros(len(u), dtype=np.int64) for _ in range(3))
        xa[np.searchsorted(u, ua)], xc[np.searchsorted(u, uc)], xb[np.searchsorted(u, ub)] = ca, cc, cb
        dm = np.maximum(xa - xc, 0)
        left = dm - np.minimum(dm, xb)
        d0 = dms(day)
        for tag, arr in (("all", dm), ("bf", left)):
            m = np.repeat(u, arr)
            if len(m) == 0:
                continue
            cut = np.nonzero(np.diff(m) > 2000)[0] + 1
            for g in np.split(m, cut):
                L = int(g[-1] - g[0])
                b = int(np.searchsorted(bins, L, "right") - 1)
                if tag == "all":
                    tot["bins_rows"][b] += len(g)
                    tot["bins_gaps"][b] += 1
                else:
                    tot["bins_rows_after_bf"][b] += len(g)
            h = np.bincount(((m - d0) // 3_600_000).astype(np.int64), minlength=24)[:24]
            if tag == "all":
                hours += h
            else:
                hours_bf += h
        tot["missing"] += int(dm.sum())
        tot["after_bf"] += int(left.sum())
        per_coin[s] = (int(dm.sum()), int(left.sum()), int(len(A)))
    top = sorted(per_coin.items(), key=lambda kv: -kv[1][0])[:10]
    res = {"day": day, "bins": names, **tot, "hour_missing": hours.tolist(), "hour_missing_after_bf": hours_bf.tolist(),
           "top_coins": {k: {"missing": v[0], "after_bf": v[1], "arch_rows": v[2]} for k, v in top},
           "coins_missing_share_ge_1pct": sum(1 for v in per_coin.values() if v[2] and v[0] / v[2] >= 0.01), "coins": len(per_coin)}
    json.dump(res, open(out, "w"), indent=1)
    print(json.dumps(res, indent=1))


if __name__ == "__main__":
    main(*sys.argv[1:5])
