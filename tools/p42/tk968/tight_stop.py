#!/usr/bin/env python3
"""TK-968 P-3 (amendment 11c, Fable T2): the TIGHTER stop after a stop-coming fire — a POST-HOC table from the frames, no engine run («post-hoc, не движок»). For the 12 fire cells of the stop-be
family (q1 `stopfires`, label stop, range W / W ∪ W+ × set N / A × q 2 / 5 / 10 %, cells 301…312), per cell and year, over the fired base trades (lot-1 price, no slot knock-ons, fees not re-priced):
  · the stop at entry + X bps above the base entry price (X = 100 / 150; the base stop is 250 bps) from the fire frame on: hit = the frame price reaches it at or after the fire (before the
    exit), per base class (stop / small / win) n and the estimated Δ $ per $1 500 position: for a hit trade  −X bps − (the base gross P&L)  (the stop saves the rest of the loss on a base stop,
    costs the gain on a base win);
  · the exit at the entry price when the price RETURNS after the fire (the frame price ≤ the entry price before the exit): n returned per class and the estimated Δ $ = −(base gross P&L) of them.
It goes to the engine (with its own amendment) only if the table is positive in both years.

  python3 tight_stop.py <feature dir> <q dir with q1-fires.pkl> <out md>      (srv; PYTHONPATH = /data/tk968/code/tk955)
"""
import collections
import csv
import os
import pickle
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib968 as L  # noqa: E402
from cells import W25, W26, T0, ms  # noqa: E402

XS = (100, 150)  # bps above the entry price
MULT, POS = 5.0, 1500.0  # money = engine units × 5; the P-42 position $1 500
SETS2, QS = ("N", "A"), (2, 5, 10)


def base_money(ref="/data/tk951"):
    """(sym, signal epoch ms) -> dict(px, gross $, net $, kind) of the gate reference c5n."""
    out = {}
    for w in W25 + W26:
        b = ms(T0[w])
        for r in csv.DictReader(open(f"{ref}/{'y25' if w in W25 else 'y26'}/{w}/c5n/short-trades.csv")):
            out[(r["sym"], b + int(r["sig_ms"]))] = dict(px=int(r["entry_px_e8"]) / 1e8, gross=float(r["gross"]) * MULT, net=float(r["net"]) * MULT, kind=r["kind"])
    return out


def cls(b):
    return "stop" if b["kind"] == "stop" else ("win" if b["net"] > 0 else "small")


def main(d, qd, outd):
    F = L.Frames(d)
    S, ix = F.S, F.ix
    T = [j for j, r in enumerate(S) if r["ev"] == "trade" and r["src"] == "engine"]
    q1 = pickle.load(open(f"{qd}/q1-fires.pkl", "rb"))
    assert q1["T"] == T
    Bm = base_money()
    Nn = np.array([float(r["N"]) for r in S])
    Lp = np.array([float(r["L"]) for r in S])
    price = Lp[F.s] * (1 + F.X[:, ix["bbL_N"]].astype(float) * Nn[F.s] / 1e4) * (1 + F.X[:, ix["spread_bps"]].astype(float) / 2e4)
    W = ["# TK-968 P-3 — the tighter stop after a stop-coming fire (post-hoc from the frames, **не движок**; amendment 11c, Fable T2)\n",
         "Fired base trades of the 12 stop-be fire cells, lot-1 entry price, no slot knock-ons, fees not re-priced. Hit = the frame price reaches entry + X bps at or after the fire frame "
         "(before the exit; a position already beyond it at the fire counts as hit). Δ $ per $1 500 position, estimated: a hit trade −X bps − the base gross P&L (positive when the base "
         "loss is cut, negative when a base win is cut). Return = the frame price ≤ the entry price after the fire, the exit at the entry (≈ 0 gross) − the base gross P&L.\n",
         "| cell | year | fired | " + " | ".join(f"X {x}: hit stop / small / win · Δ $" for x in XS) + " | return: stop / small / win · Δ $ |\n|---|---|---|" + "---|" * (len(XS) + 1)]
    tot = {}
    for ri, rng in enumerate(("W", "WW")):
        for si, st in enumerate(SETS2):
            for qi, q in enumerate(QS):
                c = 301 + ri * 6 + si * 3 + qi
                for yy in ("2025", "2026"):
                    f = q1["stopfires"][("stop", rng, st, q, yy)]
                    hit = {x: collections.Counter() for x in XS}
                    dh = {x: 0.0 for x in XS}
                    ret, dr, n = collections.Counter(), 0.0, 0
                    for a, tau in f.items():
                        j = T[a]
                        b = Bm.get((S[j]["sym"], S[j]["t"]))
                        if b is None:
                            continue
                        rr = F.rows(j)
                        rr = rr[(F.tau[rr] >= tau) & (F.tau[rr] + 4 < (S[j]["exit"] or 0)) & ~F.bad[rr]]
                        p = price[rr]
                        p = p[np.isfinite(p)]
                        if not len(p):
                            continue
                        n += 1
                        k = cls(b)
                        up, lo = 1e4 * (p.max() / b["px"] - 1), 1e4 * (p.min() / b["px"] - 1)
                        for x in XS:
                            if up >= x:
                                hit[x][k] += 1
                                dh[x] += -x / 1e4 * POS - b["gross"]
                        if lo <= 0:
                            ret[k] += 1
                            dr += -b["gross"]
                    cells = " | ".join(f"{hit[x]['stop']} / {hit[x]['small']} / {hit[x]['win']} · {dh[x]:+.0f}" for x in XS)
                    W.append(f"| {c} {rng} {st} q{q} | {yy} | {n} | {cells} | {ret['stop']} / {ret['small']} / {ret['win']} · {dr:+.0f} |")
                    for x in XS:
                        tot[(x, yy)] = tot.get((x, yy), 0.0) + dh[x]
    W.append("\nΣ of the estimated Δ $ over the 12 cells (a cell counts once per year; the cells overlap, so this is a sign check, not a money line): " + " · ".join(
        f"X {x} {yy} {tot[(x, yy)]:+.0f}" for x in XS for yy in ("2025", "2026")) + "\n")
    open(outd, "w").write("\n".join(W) + "\n")
    print("\n".join(W[:3] + W[-2:]))


if __name__ == "__main__":
    main(*sys.argv[1:4])
