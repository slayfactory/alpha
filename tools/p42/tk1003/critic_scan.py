#!/usr/bin/env python3
"""TK-1003 critic, scan (seen data, NOT pre-registered): every feature known at the entry — coin stats, the setup's own stats, the clock — as a kind;
three lines per kind and year; the skip pool of each kind against trading everything (K0N, K5N; first-come re-run); how many kinds chance gives.

  python -I tools/p42/tk1003/critic_scan.py kb/task/TK-1003/data/rows.csv docs/research/reviews/tk1003-critic-2026-12-11/critic_setup.csv > docs/research/reviews/tk1003-critic-2026-12-11/critic_scan.md
Edges of the terciles = the 33 / 67 % points of the K0N 2025 first-come trades (the walk-forward direction 2025 -> 2026)."""
import os
import sys

import numpy as np

sys.path.insert(1, os.path.dirname(os.path.abspath(__file__)))
from critic_lib import *  # noqa: E402,F401,F403
from rules import apply_pool  # noqa: E402

D, miss = load_all(sys.argv[1], sys.argv[2])
rows0, fc0 = D["K0N"]
fc25 = inp(fc0, *Y[0][1:])
E = {k: tercile_edges(fc25, k) for k in NUM}
FE = NUM + CAT
print(f"# TK-1003 critic scan — seen data, not pre-registered. Rows without setup stats: {miss}. Tercile edges from K0N 2025 ({len(fc25)} trades).")
print()
print("Edges: " + "; ".join(f"{k} {E[k][0]:.4g} / {E[k][1]:.4g}" for k in NUM if E[k]))
print()
base = {c: {y: lines(inp(D[c][1], lo, hi)) for y, lo, hi in Y} for c in CELLS}
print("## 1. Kinds — three lines by year (K0N first-come); per trade and stop share against the year's base")
print()
print("| feature | bin | 2025 n | stops | small | wins | net | /trade | stop % | 2026 n | stops | small | wins | net | /trade | stop % | K5N net 2025 · 2026 |")
print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
CELLSET = []
for k in FE:
    bs = sorted({lab(r, k, E) for r in fc0})
    for b in bs:
        cs = []
        okn = True
        for y, lo, hi in Y:
            g = [r for r in inp(fc0, lo, hi) if lab(r, k, E) == b]
            x, s = three(g)
            okn &= x["n"] >= 20
            cs.append(f"{s} | {fc(x['net'] / x['n'], 3) if x['n'] else '—'} | {fc(x['stop'][0] / x['n'] * 100, 1, False) if x['n'] else '—'}")
        k5 = [sum(r["pct"] for r in inp(D["K5N"][1], lo, hi) if lab(r, k, E) == b) for _, lo, hi in Y]
        print(f"| {k} | {b} | {cs[0]} | {cs[1]} | {fc(k5[0])} · {fc(k5[1])} |")
        if okn and b != "n/a":
            CELLSET.append((k, b))
print()
print(f"Kinds with ≥ 20 trades in both years: {len(CELLSET)} (of {len(FE)} features).")
print()

# skip pools
print("## 2. Skip pool of every kind — Δ pp a month against trading everything (first-come re-run), stops cut % / trades cut %")
print()
print("| feature | bin | K0N Δ 2025 | K0N Δ 2026 | K5N Δ 2025 | K5N Δ 2026 | K0N stops cut / trades cut 2025 · 2026 | skipped /trade 2025 · 2026 (base +0,062 · +0,076) |")
print("|---|---|---|---|---|---|---|---|")
RES = []
for k, b in CELLSET:
    ex = lambda r, k=k, b=b: lab(r, k, E) == b
    d = {}
    for c in CELLS:
        kept, _ = apply_pool(D[c][0], ex)
        for y, lo, hi in Y:
            d[(c, y)] = pp_month(lines(inp(kept, lo, hi))["net"] - base[c][y]["net"], lo, hi, c)
    enr, pt = [], []
    for y, lo, hi in Y:
        g = inp(fc0, lo, hi)
        e = [r for r in g if ex(r)]
        enr.append((sum(r["cl"] == "stop" for r in e) / base["K0N"][y]["stop"][0] * 100, len(e) / len(g) * 100))
        pt.append(sum(r["pct"] for r in e) / len(e))
    RES.append((k, b, d, enr, pt))
for k, b, d, enr, pt in sorted(RES, key=lambda x: -min(x[2].values())):
    print(f"| {k} | {b} | {fc(d[('K0N', '2025')])} | {fc(d[('K0N', '2026')])} | {fc(d[('K5N', '2025')])} | {fc(d[('K5N', '2026')])} | {enr[0][0]:.0f} / {enr[0][1]:.0f} · {enr[1][0]:.0f} / {enr[1][1]:.0f} | {fc(pt[0], 3)} · {fc(pt[1], 3)} |")
print()
allpos = [(k, b) for k, b, d, _, _ in RES if all(v > 0 for v in d.values())]
k0pos = [(k, b) for k, b, d, _, _ in RES if d[("K0N", "2025")] > 0 and d[("K0N", "2026")] > 0]
enr2 = [(k, b) for k, b, d, enr, _ in RES if all(e[0] > e[1] for e in enr)]
low2 = [(k, b) for k, b, d, enr, pt in RES if pt[0] < base["K0N"]["2025"]["net"] / base["K0N"]["2025"]["n"] and pt[1] < base["K0N"]["2026"]["net"] / base["K0N"]["2026"]["n"]]
print(f"Skip pools with Δ > 0 in all four (K0N, K5N × 2025, 2026): {len(allpos)} — {allpos}.")
print(f"Δ > 0 on K0N in both years: {len(k0pos)} — {k0pos}.")
print(f"Stops cut % above trades cut % in both years (K0N): {len(enr2)} of {len(RES)}.")
print(f"Skipped per trade below the year's base in both years (K0N): {len(low2)} of {len(RES)}.")
print()

# chance: shuffle the results inside each year, count kinds negative in both years / enriched in both / below base in both
rng = np.random.default_rng(100301)
g25, g26 = inp(fc0, *Y[0][1:]), inp(fc0, *Y[1][1:])
M25 = np.array([[lab(r, k, E) == b for r in g25] for k, b in CELLSET])
M26 = np.array([[lab(r, k, E) == b for r in g26] for k, b in CELLSET])
v25, v26 = np.array([r["pct"] for r in g25]), np.array([r["pct"] for r in g26])
s25, s26 = np.array([r["cl"] == "stop" for r in g25], float), np.array([r["cl"] == "stop" for r in g26], float)
obs_neg = int(((M25 @ v25 < 0) & (M26 @ v26 < 0)).sum())
obs_low = int(((M25 @ v25 / M25.sum(1) < v25.mean()) & (M26 @ v26 / M26.sum(1) < v26.mean())).sum())
obs_enr = int(((M25 @ s25 / M25.sum(1) > s25.mean()) & (M26 @ s26 / M26.sum(1) > s26.mean())).sum())
sn, sl, se = [], [], []
for _ in range(2000):
    p25, p26 = rng.permutation(len(v25)), rng.permutation(len(v26))
    a, b = v25[p25], v26[p26]
    sn.append(int(((M25 @ a < 0) & (M26 @ b < 0)).sum()))
    sl.append(int(((M25 @ a / M25.sum(1) < a.mean()) & (M26 @ b / M26.sum(1) < b.mean())).sum()))
    c, d = s25[p25], s26[p26]
    se.append(int(((M25 @ c / M25.sum(1) > c.mean()) & (M26 @ d / M26.sum(1) > d.mean())).sum()))
print(f"Chance (2 000 shuffles of the results inside each year, kinds kept): kinds with Σ < 0 in both years — observed {obs_neg}, chance {np.mean(sn):.1f} [{int(np.percentile(sn, 5))}; {int(np.percentile(sn, 95))}]; "
      f"kinds below the year's per-trade base in both years — observed {obs_low}, chance {np.mean(sl):.1f} [{int(np.percentile(sl, 5))}; {int(np.percentile(sl, 95))}]; "
      f"kinds with a stop share above the base in both years — observed {obs_enr}, chance {np.mean(se):.1f} [{int(np.percentile(se, 5))}; {int(np.percentile(se, 95))}].")
print()

# pick on one year, read on the other
print("## 3. Pick on one year, read on the other (K0N; the six kinds with the lowest Σ % of the pick year)")
print()
SUMS = {}
for k, b in CELLSET:
    SUMS[(k, b)] = [(len(g), sum(r["pct"] for r in g)) for g in ([r for r in inp(fc0, lo, hi) if lab(r, k, E) == b] for _, lo, hi in Y)]
for a, o in ((0, 1), (1, 0)):
    top = sorted(SUMS, key=lambda c: SUMS[c][a][1])[:6]
    print(f"- picked on {Y[a][0]} → read on {Y[o][0]} (base per trade {fc(base['K0N'][Y[o][0]]['net'] / base['K0N'][Y[o][0]]['n'], 3)}): "
          + "; ".join(f"{k} {b} {fc(SUMS[(k, b)][a][1])} → {fc(SUMS[(k, b)][o][1])} ({fc(SUMS[(k, b)][o][1] / SUMS[(k, b)][o][0], 3)} a trade)" for k, b in top) + ".")
print()

# selection-adjusted: is the best kind of the scan better than the best kind of a scan of shuffled results?
print("## 4. The best kind of the scan against the best kind of a shuffled scan (1 000 shuffles of the results inside each year; z = per-trade difference kind − rest over its standard error; kinds with ≥ 20 trades on both sides in both years)")
print()


def zstat(m, x):
    a, b = x[m], x[~m]
    return (a.mean() - b.mean()) / np.sqrt(a.var(ddof=1) / len(a) + b.var(ddof=1) / len(b))


for c in CELLS:
    g = [inp(D[c][1], lo, hi) for _, lo, hi in Y]
    KS = []
    for k, b in CELLSET:
        m = [np.array([lab(r, k, E) == b for r in gg]) for gg in g]
        if min(m[0].sum(), m[1].sum(), (~m[0]).sum(), (~m[1]).sum()) >= 20:
            KS.append((k, b, m))
    v = [np.array([r["pct"] for r in gg]) for gg in g]

    def both(v):
        zz = np.array([[zstat(m[j], v[j]) for j in (0, 1)] for _, _, m in KS])
        pooled = np.array([zstat(np.concatenate(m), np.concatenate(v)) for _, _, m in KS])
        return zz, pooled

    zz, pooled = both(v)
    rg = np.random.default_rng(100303)
    mn, mx, cn, cp = [], [], [], []
    for _ in range(1000):
        a, p = both([rg.permutation(x) for x in v])
        mn.append(p.min())
        mx.append(p.max())
        cn.append(a.max(1).min())
        cp.append(a.min(1).max())
    mn, mx, cn, cp = map(np.array, (mn, mx, cn, cp))
    nm = [f"{k} {b}" for k, b, _ in KS]
    print(f"- {c}, {len(KS)} kinds: " + "; ".join(
        f"{n}: z whole window {fc(float(pooled[i]))}, by year {fc(float(zz[i][0]))} / {fc(float(zz[i][1]))} — a shuffled scan has a kind at least as extreme over the whole window in "
        f"{((mn <= pooled[i]).mean() if pooled[i] < 0 else (mx >= pooled[i]).mean()) * 100:.0f} of 100, at least as extreme in BOTH years in {((cn <= zz[i].max()).mean() if pooled[i] < 0 else (cp >= zz[i].min()).mean()) * 100:.0f} of 100"
        for n in ("next 1+", "other 1-2", "pre1 T1", "rng24 T3") for i in [nm.index(n)]) + ".")
