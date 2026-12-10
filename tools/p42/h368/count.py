#!/usr/bin/env python3
"""H-368 sizing only (no outcome is read): how many approaches to a local pivot happen on volatile coins, per month.

Event (ceiling; floor mirrored): minute i whose high comes within 10 bps of H = max high of the last W closed minutes, the extreme
is ≥ 5 min old, the previous close was further than 10 bps from H; one event per coin · side · 60 min. Split by the 5-min NATR(14)
(and the owner's NATR(30) on 1-min bars) of the last closed minute.

  count.py <out.json> [coins.csv]
"""
import glob
import json
import os
import sys
from multiprocessing import Pool

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import desc as X  # noqa: E402

D = 1440
D0 = (np.datetime64("2025-06-28") - np.datetime64("1970-01-01")).astype(int) * D
WS = (60, 240, 1440)
N1 = [0.45, 1.0, 2.0]           # the owner's NATR(30) on 1-min bars, %


def one(sym):
    try:
        m0, h, l, c, ok = X.bars(sym)
    except Exception as e:  # noqa: BLE001
        return sym, None, str(e)
    n = len(h)
    hi5, lo5 = X.roll_ext(h, 5, 1.0)[0], X.roll_ext(l, 5, -1.0)[0]
    pc5 = np.r_[np.full(5, np.nan), c[:-5]]
    tr5 = np.maximum(hi5 - lo5, np.maximum(np.abs(hi5 - pc5), np.abs(lo5 - pc5)))
    natr5 = np.full(n, np.nan)
    acc = np.zeros(n)
    for k in range(14):
        acc[70:] += tr5[70 - 5 * k:n - 5 * k]
    natr5[70:] = acc[70:] / 14 / c[70:] * 100
    pc1 = np.r_[np.nan, c[:-1]]
    tr1 = np.maximum(h - l, np.maximum(np.abs(h - pc1), np.abs(l - pc1)))
    cs = np.r_[0, np.cumsum(np.nan_to_num(tr1))]
    natr1 = np.full(n, np.nan)
    natr1[30:] = (cs[31:] - cs[1:-30]) / 30 / c[30:] * 100
    res = {}
    for w in WS:
        for v, sign in ((h, 1.0), (l, -1.0)):
            ext, ai = X.roll_ext(v, w, sign)
            i = np.arange(max(w, D) + 1, n)
            j = i - 1
            near = ext[j] * (1 - sign * 10e-4)
            hit = (v[i] * sign >= near * sign) & (c[j] * sign < near * sign) & (j - ai[j] >= 5) & ok[i] & ok[j] & np.isfinite(natr5[j])
            ev = i[hit & (i + m0 >= D0)]
            keep = []
            last = -10 ** 9
            for e in ev:
                if e - last >= 60:
                    keep.append(e)
                    last = e
            ev = np.array(keep, np.int64)
            if not len(ev):
                continue
            mon = ((ev + m0) * 60).astype("datetime64[s]").astype("datetime64[M]").astype(str)
            b1 = np.digitize(natr1[ev - 1], N1)
            b5 = np.digitize(natr5[ev - 1], [1.0, 2.0])
            for a, x1, x5 in zip(mon, b1, b5):
                key = f"{w}|{a}|{x1}|{x5}"
                res[key] = res.get(key, 0) + 1
    return sym, res, ""


if __name__ == "__main__":
    syms = sorted(os.path.basename(p)[:-4] for p in glob.glob(f"{X.M42}/*.m42"))
    mine = set()
    if len(sys.argv) > 2:
        mine = {ln.split(",")[0] for ln in open(sys.argv[2]).read().split()[1:]}
    tot, sub = {}, {}
    with Pool(3) as P:
        for sym, res, err in P.imap_unordered(one, syms, chunksize=4):
            if res is None:
                print(sym, "FAIL", err, flush=True)
                continue
            for k, v in res.items():
                tot[k] = tot.get(k, 0) + v
                if sym in mine:
                    sub[k] = sub.get(k, 0) + v
    json.dump(dict(coins=len(syms), all=tot, tk956=sub), open(sys.argv[1], "w"))
    for name, T in (("all coins", tot), ("tk956 coins", sub)):
        print(f"\n{name}: approaches to a pivot per month (mean over the full months 2025-07 … 2026-10)")
        for w in WS:
            for col, nbk, lab in ((2, 4, "NATR(30) 1-min < 0,45 / 0,45–1 / 1–2 / > 2 %"), (3, 3, "NATR(14) 5-min < 1 / 1–2 / > 2 %")):
                row = [0.0] * nbk
                for kk, v in T.items():
                    f = kk.split("|")
                    if int(f[0]) == w and "2025-07" <= f[1] <= "2026-10":
                        row[int(f[col])] += v / 16
                print(f"W {w} min · {lab}: " + " / ".join(f"{x:.0f}" for x in row))
