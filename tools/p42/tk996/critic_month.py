#!/usr/bin/env python3
"""TK-996 critic: the month line of the 616 stored trades with and without the exit «S60 + a flow flag» (rows.json of `critic_count.py` + the stored trade metas), and the exact tests of the split.

  python3 critic_month.py /data/tk991/tape75/meta.jsonl <rows.json>        (srv, seconds)
Month % of the deposit = Σ engine net / 25 of the trades of the calendar month (16 months, Aug 2025 – Nov 2026); with the rule = base + Σ Δ of the firing trades.
"""
import collections
import json
import sys
from math import comb

import numpy as np


def stat(v) -> str:
    v = np.array(v)
    eq = np.cumsum(v)
    pk = np.maximum.accumulate(eq)
    run = mx = 0
    for i in range(len(v)):
        if eq[i] < pk[i] - 1e-9:
            run += 1
            mx = max(mx, run)
        else:
            run = 0
    return (f"mean {v.mean():+.2f} sd {v.std(ddof=1):.2f} Sharpe(mo) {v.mean() / v.std(ddof=1):.2f} min {v.min():+.2f} minus months {int((v < 0).sum())} "
            f"max dd {(pk - eq).max():.2f} months under high {mx}")


def hyp(K, N, n, k):
    """P(X >= k): k or more of the K stops among n firing of N."""
    return sum(comb(K, i) * comb(N - K, n - i) for i in range(k, min(K, n) + 1)) / comb(N, n)


def main(metap: str, rowsp: str):
    M = [json.loads(ln) for ln in open(metap, encoding="utf-8")]
    M = [m for m in M if m.get("n", 0) > 0 and not m.get("iso")]
    S60 = json.load(open(rowsp))["S60"]
    base = collections.defaultdict(float)
    nst = collections.Counter()
    for m in M:
        base[m["mo"]] += m["pnl"] / 25.0
        nst[m["mo"]] += m["cl"] == "stop"
    mos = sorted(base)
    print("months", len(mos), "base", stat([base[m] for m in mos]))
    for flag in ("SELL", "BUY", "ALL"):
        for key in ("no", "ride", "sec"):
            d = collections.defaultdict(float)
            cut = collections.Counter()
            for r in S60:
                if r[flag]:
                    d[r["mo"]] += r[key]
                    cut[r["mo"]] += r["cl"] == "stop"
            print(flag, key, stat([base[m] + d[m] for m in mos]), "| big stops left", sum(nst.values()) - sum(cut.values()), "max a month", max(nst[m] - cut[m] for m in mos), "base max a month", max(nst.values()))
    d = collections.defaultdict(float)
    cut = collections.Counter()
    for r in S60:
        if r["SELL"]:
            d[r["mo"]] += r["no"]
            cut[r["mo"]] += r["cl"] == "stop"
    print("mo | base % | with S60+SELL exit (no re-entry) | big stops base -> left")
    for m in mos:
        print(m, f"{base[m]:+.2f} {base[m] + d[m]:+.2f} {nst[m]} -> {nst[m] - cut[m]}")
    ids = {r["id"] for r in S60}
    print("stops outside S60 (id, life s):", [(m["id"], round((m["ext"] - m["ent"]) / 1000)) for m in M if m["cl"] == "stop" and m["id"] not in ids])
    print("S60 SELL all: p(>=34 stops among 127 of 182 with 38)", hyp(38, 182, 127, 34))
    print("2025 p", hyp(18, 79, 52, 16), "2026 p", hyp(20, 103, 75, 18))
    print("BUY: p(38 of 38 in 161 of 182)", hyp(38, 182, 161, 38))
    print("within BUY-true: SELL 34 of 124 vs 4 of 37 ->", hyp(38, 161, 124, 34))


if __name__ == "__main__":
    main(*sys.argv[1:3])
