#!/usr/bin/env python3
"""TK-1003 after the fact (labelled; NOT pre-registered; every number here was looked at after step 2): do the kinds carry the SAME sign in both years?
  /data/tk592/venv/bin/python -I after.py rows.csv outdir
(1) the 35 cells: Σ % in 2025 and 2026 (K0N, K5N), cells negative in both; (2) Spearman across cells of per-trade net 2025 vs 2026, against a shuffle of the results over the trades of each year;
(3) the hindsight best cell of each year (never-errs pick of ONE kind); (4) the 16 stops of Aug–Oct 2025 by kind."""
import os
import sys

import numpy as np
from scipy.stats import spearmanr

sys.path.insert(1, os.path.dirname(os.path.abspath(__file__)))
from lib import *  # noqa: E402,F401,F403
from rules import *  # noqa: E402,F401,F403

R = load(sys.argv[1])
OUT = sys.argv[2]
O = []


def P(s=""):
    O.append(s)


data = {}
for cell in CELLS:
    rows = [r for r in R if r["cell"] == cell]
    add_history(rows)
    data[cell] = first_come(rows)
fc0 = data["K0N"]
E = edges([r for r in fc0 if r["day"] <= "2025-12-31"])
CELL = [(k, b) for k in FEATS for b in bins(k) if b != "n/a"]
rng = np.random.default_rng(10032)
Y = (("2025", "2025-08-01", "2025-12-31"), ("2026", "2026-01-01", "2026-12-10"))


def masks(rows):
    return {y: [np.array([label(r, k, E) == b for r in inp(rows, lo, hi)]) for k, b in CELL] for y, lo, hi in Y}, {y: np.array([r["pct"] for r in inp(rows, lo, hi)]) for y, lo, hi in Y}, {y: np.array([r["cl"] == "stop" for r in inp(rows, lo, hi)]) for y, lo, hi in Y}


P("# TK-1003 after the fact — do the kinds keep their sign between 2025 and 2026? (K0N + e first-come; NOT pre-registered)")
P()
M, V, S = masks(fc0)
M5, V5, S5 = masks(data["K5N"])
n25 = np.array([m.sum() for m in M["2025"]])
n26 = np.array([m.sum() for m in M["2026"]])
s25 = np.array([V["2025"][m].sum() for m in M["2025"]])
s26 = np.array([V["2026"][m].sum() for m in M["2026"]])
t25 = np.array([V5["2025"][m].sum() for m in M5["2025"]])
t26 = np.array([V5["2026"][m].sum() for m in M5["2026"]])
ok = (n25 >= 20) & (n26 >= 20)
P(f"{len(CELL)} cells; {int(ok.sum())} have ≥ 20 trades in both years. Cells with Σ % < 0 in BOTH years (K0N): "
  + (", ".join(f"{k} {b} ({n25[i]}/{n26[i]} trades, Σ {fc(s25[i])} / {fc(s26[i])}; K5N {fc(t25[i])} / {fc(t26[i])})" for i, (k, b) in enumerate(CELL) if ok[i] and s25[i] < 0 and s26[i] < 0) or "none") + ".")
P(f"Cells with Σ % < 0 in 2025 (K0N, n ≥ 20): {', '.join(f'{k} {b} ({fc(s25[i])})' for i, (k, b) in enumerate(CELL) if n25[i] >= 20 and s25[i] < 0)} — their 2026 Σ: {', '.join(fc(s26[i]) for i, (k, b) in enumerate(CELL) if n25[i] >= 20 and s25[i] < 0)}.")
P(f"Cells with Σ % < 0 in 2026 (K0N, n ≥ 20): {', '.join(f'{k} {b} ({fc(s26[i])}, {n26[i]} trades)' for i, (k, b) in enumerate(CELL) if n26[i] >= 20 and s26[i] < 0)} — their 2025 Σ: {', '.join(fc(s25[i]) for i, (k, b) in enumerate(CELL) if n26[i] >= 20 and s26[i] < 0)}.")
p25 = s25[ok] / n25[ok]
p26 = s26[ok] / n26[ok]
rho = spearmanr(p25, p26).statistic
st25 = np.array([S["2025"][m].mean() for m in M["2025"]])[ok]
st26 = np.array([S["2026"][m].mean() for m in M["2026"]])[ok]
rho_s = spearmanr(st25, st26).statistic
both_neg = int(((s25 < 0) & (s26 < 0) & ok).sum())
sim_r, sim_s, sim_b = [], [], []
for _ in range(2000):
    v25 = rng.permutation(V["2025"])
    v26 = rng.permutation(V["2026"])
    q25 = np.array([v25[m].sum() for m in M["2025"]])
    q26 = np.array([v26[m].sum() for m in M["2026"]])
    sim_r.append(spearmanr(q25[ok] / n25[ok], q26[ok] / n26[ok]).statistic)
    sim_b.append(int(((q25 < 0) & (q26 < 0) & ok).sum()))
    z25 = rng.permutation(S["2025"])
    z26 = rng.permutation(S["2026"])
    sim_s.append(spearmanr(np.array([z25[m].mean() for m in M["2025"]])[ok], np.array([z26[m].mean() for m in M["2026"]])[ok]).statistic)
P()
P(f"Across the {int(ok.sum())} cells: Spearman of the per-trade net 2025 against 2026 {fc(rho)} (shuffle of the results over the trades of each year: mean {fc(float(np.mean(sim_r)))}, 5–95 % [{fc(float(np.percentile(sim_r, 5)))}; {fc(float(np.percentile(sim_r, 95)))}]); "
  f"of the stop share {fc(rho_s)} (shuffle [{fc(float(np.percentile(sim_s, 5)))}; {fc(float(np.percentile(sim_s, 95)))}]); cells negative in both years: observed {both_neg}, shuffle mean {np.mean(sim_b):.1f} [{int(np.percentile(sim_b, 5))}; {int(np.percentile(sim_b, 95))}].")
P()
P("Hindsight (one kind, picked on the year it is judged on = the never-errs pick; a ceiling, not a rule):")
P()
P("| year | best cell (lowest Σ %, n ≥ 20) | trades | Σ % | pp a month if dropped (no slot reuse) | stops in it |")
P("|---|---|---|---|---|---|")
for y, lo, hi in Y:
    sv, nn = (s25, n25) if y == "2025" else (s26, n26)
    cand = [i for i in range(len(CELL)) if nn[i] >= 20]
    i = min(cand, key=lambda i: sv[i])
    stops = int(S[y][M[y][i]].sum())
    P(f"| {y} | {CELL[i][0]} {CELL[i][1]} | {nn[i]} | {fc(sv[i])} | {fc(-sv[i] / (ndays(lo, hi) / DAY))} | {stops} |")
P()
P("The 16 stops of Aug–Oct 2025 by kind (147 trades; base stop share 10,9 % in the stretch): bin with the most stops per feature.")
P()
P("| feature | bin | trades | stops | expected at 10,9 % | Σ % |")
P("|---|---|---|---|---|---|")
g = inp(fc0, "2025-08-01", "2025-10-31")
for k in FEATS:
    best = None
    for b in bins(k):
        if b == "n/a":
            continue
        h = [r for r in g if label(r, k, E) == b]
        if len(h) >= 10:
            st = sum(r["cl"] == "stop" for r in h)
            if best is None or st - 0.109 * len(h) > best[0]:
                best = (st - 0.109 * len(h), b, len(h), st, sum(r["pct"] for r in h))
    if best:
        P(f"| {k} | {best[1]} | {best[2]} | {best[3]} | {0.109 * best[2]:.1f} | {fc(best[4])} |")
open(f"{OUT}/after.md", "w", encoding="utf-8").write("\n".join(O) + "\n")
print("\n".join(O))
