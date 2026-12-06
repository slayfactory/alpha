#!/usr/bin/env python3
"""TK-905 step 1: dissection of the K5N trades (TK-903 fixed data) by premium / funding at the signal — NO cell, NO lever: buckets × wins / non-stop losses / stops.

  python3 desc.py <gate root> <feat.csv> [<cell>=c5n]        (srv, venv python with numpy; TK-903 loaders)

Buckets: quintiles of each feature over the A1 trades of the cell only (edges fixed on A1, applied to A2); plus the natural sign split (< 0 / ≥ 0).
Short trades: a low premium (contract below its index) and a negative funding (shorts pay) = the crowded short side.
Per bucket and half: n, wins n · Σ $, non-stop losses n · Σ $, stops n · Σ $, Σ $, stop share; the crowded-side test = stops in Q1 vs Q2–Q5 (one-sided hypergeometric P, both tails).
Money = engine net × 5 (500 $ margin, lev 5), simple P&L.
"""
import csv
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk903"))
ARGV = sys.argv[:]
sys.argv = [ARGV[0]]
import matrix as M  # noqa: E402

sys.argv = ARGV
FEATS = [("p0", "premium, last closed minute, bp"), ("p15", "premium, 15-min mean, bp"), ("p60", "premium, 60-min mean, bp"), ("f8", "last funding, bp per 8 h")]


def num(x):
    return float(x) if x not in ("", None) else float("nan")


def load(root, cell, fp):
    feat = {(r["sym"], int(r["entry_ms"])): r for r in csv.DictReader(open(fp))}
    rows = M.load(root, cell)
    miss = 0
    for r in rows:
        f = feat.get((r["sym"], r["ent"]))
        miss += f is None
        for k, _ in FEATS:
            r[k] = num(f[k]) if f else float("nan")
    return rows, miss


def edges(rows, k):
    x = np.array([r[k] for r in rows if r["h2"] == "A1" and r[k] == r[k]])
    return list(np.quantile(x, [0.2, 0.4, 0.6, 0.8]))


def bucket(v, e):
    if v != v:
        return "n/a"
    return f"Q{1 + sum(v >= x for x in e)}"


def hyper_p(k, n, K, N):
    """P(X ≥ k) and P(X ≤ k), X ~ Hypergeom(N total, K stops, n drawn)."""
    pmf = [math.comb(K, i) * math.comb(N - K, n - i) / math.comb(N, n) for i in range(0, min(K, n) + 1)]
    return sum(pmf[k:]), sum(pmf[: k + 1])


def cellstr(rs):
    w = [r["pnl"] for r in rs if r["pnl"] > 0]
    l_ = [r["pnl"] for r in rs if r["pnl"] <= 0 and r["kind"] != "stop"]
    s = [r["pnl"] for r in rs if r["kind"] == "stop"]
    return f"{len(rs)} | {len(w)} · {sum(w):+.1f} | {len(l_)} · {sum(l_):+.1f} | {len(s)} · {sum(s):+.1f} | {sum(r['pnl'] for r in rs):+.1f} | {len(s) / len(rs) * 100 if rs else 0:.1f} %"


def table(rows, k, lab, e, split):
    o = [f"\n### {lab} (`{k}`), split: {split}\n", "| bucket | half | n | wins n · Σ $ | non-stop losses n · Σ $ | stops n · Σ $ | Σ $ | stop share |", "|---|---|---|---|---|---|---|---|"]
    names = sorted({bucket(r[k], e) for r in rows}, key=lambda b: (b == "n/a", b))
    for b in names:
        rng = ""
        if b.startswith("Q"):
            i = int(b[1:]) - 1
            lo = "−∞" if i == 0 else f"{e[i - 1]:+.2f}"
            hi = "+∞" if i == len(e) else f"{e[i]:+.2f}"
            rng = f" [{lo}; {hi})"
        for h in ("A1", "A2", "ALL"):
            rs = [r for r in rows if bucket(r[k], e) == b and (h == "ALL" or r["h2"] == h)]
            o.append(f"| {b}{rng} | {h} | {cellstr(rs)} |")
    return o


def crowd(rows, k, e, lo_tail=True):
    """stops in Q1 (lo_tail) or Q5 vs the rest, per half."""
    o = []
    for h in ("A1", "A2", "ALL"):
        rs = [r for r in rows if r[k] == r[k] and (h == "ALL" or r["h2"] == h)]
        sel = [r for r in rs if (r[k] < e[0] if lo_tail else r[k] >= e[-1])]
        N, n = len(rs), len(sel)
        K = sum(r["kind"] == "stop" for r in rs)
        kk = sum(r["kind"] == "stop" for r in sel)
        pu, pl = hyper_p(kk, n, K, N)
        o.append(f"{h}: {kk} of {K} stops in {n} of {N} trades ({kk / max(K, 1) * 100:.0f} % of stops vs {n / max(N, 1) * 100:.0f} % of trades), P(≥) {pu:.3f}, P(≤) {pl:.3f}, "
                 f"non-stop Σ {sum(r['pnl'] for r in sel if r['kind'] != 'stop'):+.1f} $, all Σ {sum(r['pnl'] for r in sel):+.1f} $")
    return o


def main():
    root, fp = ARGV[1], ARGV[2]
    cell = ARGV[3] if len(ARGV) > 3 else "c5n"
    rows, miss = load(root, cell, fp)
    n1 = sum(r["h2"] == "A1" for r in rows)
    o = [f"# TK-905 dissection — {cell}: {len(rows)} trades (A1 {n1}, A2 {len(rows) - n1}), Σ {sum(r['pnl'] for r in rows):+.1f} $, "
         f"stops {sum(r['kind'] == 'stop' for r in rows)}; trades without a feature row {miss}\n",
         "Defined: " + ", ".join(f"{k} {sum(r[k] == r[k] for r in rows)}" for k, _ in FEATS) + ".\n",
         "Distribution (all trades): " + "; ".join(f"{k} p5 {np.nanpercentile([r[k] for r in rows], 5):+.2f} · p50 {np.nanpercentile([r[k] for r in rows], 50):+.2f} · "
                                                   f"p95 {np.nanpercentile([r[k] for r in rows], 95):+.2f} · share < 0 {np.mean([r[k] < 0 for r in rows if r[k] == r[k]]) * 100:.0f} %" for k, _ in FEATS) + "\n"]
    for k, lab in FEATS:
        e = edges(rows, k)
        o += table(rows, k, lab, e, "quintiles on A1 (" + ", ".join(f"{x:+.2f}" for x in e) + ")")
        o.append("\nCrowded short side (Q1, the lowest): " + " · ".join(crowd(rows, k, e, True)))
        o.append("\nOpposite tail (Q5, the highest): " + " · ".join(crowd(rows, k, e, False)))
        o += table(rows, k, lab, [0.0], "sign (< 0 = Q1 / ≥ 0 = Q2)")
    print("\n".join(o))


if __name__ == "__main__":
    main()
