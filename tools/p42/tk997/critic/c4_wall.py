#!/usr/bin/env python3
"""TK-997 critic: count 4 (bid wall under the level at our own fill) re-read from the executor's stored rows `/data/tk997/p4.json`. No replay.

  python c4_wall.py /data/tk997/p4.json        (srv, /data/tk943/venv/bin/python: scipy)

Money: the stored `pnl` is in $ on a 2 500 $ position (`ev_cf.recon_error`: stored pnl = 5 x book pnl + funding) -> % of the deposit = pnl / 25 (the executor's `p4_wall.py` divides by 5).
Three lines by wall / no wall, wins and small minuses tested as well as stops (Fisher exact), the same by the size of the wall (cuts looked at: 12 500, 20 000, 25 000, median, 40 000, 60 000 $ - post hoc).
"""
import collections
import json
import sys

import numpy as np
from scipy.stats import fisher_exact

MO = {"all": 470 / 30.44, "2025": 153 / 30.44, "2026": 317 / 30.44}
CLS = ("stop", "small", "win")


def yr(r):
    return "2025" if r["day"] < "2026" else "2026"


def lines(G):
    o = {c: (sum(r["cl"] == c for r in G), round(sum(r["pnl"] for r in G if r["cl"] == c) / 25, 2)) for c in CLS}
    o["n"], o["net"] = len(G), round(sum(r["pnl"] for r in G) / 25, 2)
    return o


def p_of(a, b, c):
    return round(fisher_exact([[a[c][0], a["n"] - a[c][0]], [b[c][0], b["n"] - b[c][0]]])[1], 4)


def main(p):
    R = json.load(open(p))
    C = [r for r in R if r["cov"] == "ok"]
    print("covered", len(C), "of", len(R), "| net % of the deposit: all", round(sum(r["pnl"] for r in R) / 25, 2), "covered", round(sum(r["pnl"] for r in C) / 25, 2))
    med = float(np.median([r["wall_usd"] for r in C if r["wall"]]))
    for cut in (12_500, 20_000, 25_000, med, 40_000, 60_000):
        for y in ("all", "2025", "2026"):
            S = [r for r in C if y == "all" or yr(r) == y]
            W = [r for r in S if r["wall"] and r["wall_usd"] >= cut]
            N = [r for r in S if not (r["wall"] and r["wall_usd"] >= cut)]
            a, b = lines(W), lines(N)
            print(f"wall >= {cut:.0f} $ {y}: WALL {a} | REST {b} | p wins {p_of(a, b, 'win')} small {p_of(a, b, 'small')} stops {p_of(a, b, 'stop')} | skip {-a['net'] / MO[y]:+.2f} pp a month")
    rng = np.random.default_rng(5)
    pn = np.array([r["pnl"] / 25 for r in C])
    for cut in (20_000, med):
        W = [r for r in C if r["wall"] and r["wall_usd"] >= cut]
        real = sum(r["pnl"] for r in W) / 25
        tw = np.array([pn[rng.choice(len(pn), len(W), replace=False)].sum() for _ in range(20000)])
        pw = np.array([r["pnl"] / 25 for r in C if r["wall"]])
        tw2 = np.array([pw[rng.choice(len(pw), len(W), replace=False)].sum() for _ in range(20000)])
        print(f"twin, wall >= {cut:.0f} $: net {real:+.2f} % on {len(W)} trades | random {len(W)} of the covered: share <= real {np.mean(tw <= real):.4f} | random {len(W)} of the wall trades: {np.mean(tw2 <= real):.4f}")
    bm = collections.defaultdict(lambda: [0, 0.0])
    for r in C:
        if r["wall"] and r["wall_usd"] >= 20_000:
            bm[r["day"][:7]][0] += 1
            bm[r["day"][:7]][1] += r["pnl"] / 25
    print("wall >= 20 000 $ by month (n, net %):", {m: (v[0], round(v[1], 2)) for m, v in sorted(bm.items())}, "| months net < 0:", sum(1 for v in bm.values() if v[1] < 0), "of", len(bm))
    print("coins of the wall >= 20 000 $ trades:", len({r["id"].rsplit("-", 1)[0] for r in C if r["wall"] and r["wall_usd"] >= 20_000}))


if __name__ == "__main__":
    main(sys.argv[1])
