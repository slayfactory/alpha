#!/usr/bin/env python3
"""TK-1125 Bybit tape pass, supplement: are the Binance and Bybit fills the SAME events? (L = 0 events of `bybit_pass.py`, seen data, descriptive)

Per (k, side): a Binance fill is matched to the nearest Bybit fill of the same coin-day within 1 s (and the other way round); among matched pairs the outcome class (return / time-out) and the net per fill on each tape;
and how fast the returns come on each tape. Fees as bybit_pass.py (env FEE_MK / FEE_TK).   python bybit_pairs.py <events.npz> <report.md>
"""
import os
import sys

import numpy as np

MK, TK = float(os.environ.get("FEE_MK", "1.4")), float(os.environ.get("FEE_TK", "3.5"))
E = np.load(sys.argv[1])["E"]
E = E[E[:, 2] == 0]
side, k, ti, PL, cls, exit_p, exit_dt, cd, ven = E[:, 0], E[:, 1], E[:, 3], E[:, 4], E[:, 7], E[:, 8], E[:, 9], E[:, 13].astype(int), E[:, 14]
net = side * (exit_p - PL) / PL * 1e4 - np.where(cls == 1, 2 * MK, MK + TK)
f = open(sys.argv[2], "w", encoding="utf-8")
f.write(f"# TK-1125 Bybit tape pass, supplement: the same events on the two tapes? (measured, L = 0, seen data; fees maker {MK:g} / taker {TK:g})\n\n"
        "A Binance fill and a Bybit fill of the same coin-day, k and side are a pair when their fill times are within 1 s (nearest). The levels come from each tape's own centre, so a pair is the same wick, not the same order.\n\n"
        "| k · side | Binance fills | Bybit fills | Binance matched | Bybit matched | pairs: same outcome | pairs: net Binance / Bybit | pairs: sign of net equal |\n|" + "---|" * 8 + "\n")
for kk in (4.0, 8.0, 16.0):
    for sd, nm in ((1, "buy under"), (-1, "sell over")):
        m = (k == kk) & (side == sd)
        nb = ny = mb = my = same = sg = 0
        nets = [[], []]
        for c in np.unique(cd[m]):
            a = np.where(m & (cd == c) & (ven == 0))[0]
            b = np.where(m & (cd == c) & (ven == 1))[0]
            nb += len(a)
            ny += len(b)
            if len(a) == 0 or len(b) == 0:
                continue
            tb = ti[b]
            o = np.argsort(tb)
            tbs = tb[o]
            ix = np.clip(np.searchsorted(tbs, ti[a]), 1, len(tbs) - 1) if len(tbs) > 1 else np.zeros(len(a), int)
            cand = np.stack([ix - 1, ix], 1) if len(tbs) > 1 else ix[:, None]
            best = cand[np.arange(len(a)), np.argmin(np.abs(tbs[cand] - ti[a][:, None]), 1)]
            ok = np.abs(tbs[best] - ti[a]) <= 1000
            mb += int(ok.sum())
            pa, pb = a[ok], b[o[best[ok]]]
            my += len(set(pb.tolist()))
            same += int((cls[pa] == cls[pb]).sum())
            sg += int((np.sign(net[pa]) == np.sign(net[pb])).sum())
            nets[0] += net[pa].tolist()
            nets[1] += net[pb].tolist()
        f.write(f"| k {kk:g} · {nm} | {nb} | {ny} | {mb} ({mb / max(nb, 1):.2f}) | {my} ({my / max(ny, 1):.2f}) | {same} of {mb} ({same / max(mb, 1):.2f}) | "
                f"{np.mean(nets[0]) if nets[0] else float('nan'):+.1f} / {np.mean(nets[1]) if nets[1] else float('nan'):+.1f} | {sg} of {mb} ({sg / max(mb, 1):.2f}) |\n")
f.write("\n## How fast the returns come (L = 0): share of returns resolved within\n\n| k · tape | returns | ≤ 4 ms | ≤ 100 ms | ≤ 1 s | ≤ 10 s | ≤ 60 s | median s |\n|" + "---|" * 8 + "\n")
for kk in (4.0, 8.0, 16.0):
    for v, nm in ((0, "Binance"), (1, "Bybit")):
        m = (k == kk) & (ven == v) & (cls == 1)
        if m.any():
            f.write(f"| k {kk:g} · {nm} | {int(m.sum())} | " + " | ".join(f"{(exit_dt[m] <= x).mean():.3f}" for x in (4, 100, 1000, 10000, 60000)) + f" | {np.median(exit_dt[m]) / 1000:.1f} |\n")
f.close()
