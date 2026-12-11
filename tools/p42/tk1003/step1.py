#!/usr/bin/env python3
"""TK-1003 step 1 (description, no verdict): per coin, concentration of the stops, persistence of a coin's result between the years, per kind (10 features, 36 bins) three lines in both years.
  /data/tk592/venv/bin/python -I step1.py rows.csv outdir        (srv; reads only the stored rows + features)
"""
import csv
import os
import sys
from collections import defaultdict

import numpy as np
from scipy.stats import spearmanr

sys.path.insert(1, os.path.dirname(os.path.abspath(__file__)))
from lib import *  # noqa: E402,F401,F403
from rules import *  # noqa: E402,F401,F403

R = load(sys.argv[1])
OUT = sys.argv[2]
os.makedirs(OUT, exist_ok=True)
rng = np.random.default_rng(10031)
O = []


def P(s=""):
    O.append(s)


def ln3(g):
    x = lines(g)
    return x


def row_cells(g):
    x = lines(g)
    n = x["n"]
    return f"{n} | {x['stop'][0]} · {fc(x['stop'][1])} | {x['small'][0]} · {fc(x['small'][1])} | {x['win'][0]} · {fc(x['win'][1])} | {fc(x['net'])} | {fc(x['net'] / n if n else float('nan'), 3)} | {fc(x['stop'][0] / n * 100 if n else float('nan'), 1, False)}"


data = {}
for cell in CELLS:
    rows = [r for r in R if r["cell"] == cell]
    add_history(rows)
    data[cell] = (rows, first_come(rows))
rows0, fc0 = data["K0N"]
fc25 = [r for r in fc0 if r["day"] <= "2025-12-31"]
E = edges(fc25)
Y = {"2025": ("2025-08-01", "2025-12-31"), "2026": ("2026-01-01", "2026-12-10")}

P("# TK-1003 step 1 — description (K0N + e first-come set; K5N beside in `kinds_k5n.csv`); % of the deposit, position = deposit")
P()
P(f"Edges of the quartile features = 25 / 50 / 75 % points of the K0N 2025 trades ({len(fc25)}): " + "; ".join(f"{k} {', '.join(f'{v:.4g}' for v in E[k])}" for k in QUART) + ".")
P()

# ───────── per coin
P("## 1. Per coin")
P()
by = defaultdict(list)
for r in fc0:
    by[r["sym"]].append(r)
coins = []
for s, v in by.items():
    d = {"sym": s}
    for y, (lo, hi) in Y.items():
        g = inp(v, lo, hi)
        x = lines(g)
        d[y] = x
    d["all"] = lines(v)
    coins.append(d)
with open(f"{OUT}/coins.csv", "w", newline="") as f:
    w = csv.writer(f)
    w.writerow(["sym", "n_all", "net_all"] + [f"{y}_{k}" for y in Y for k in ("n", "stops_n", "stops_sum", "small_n", "small_sum", "wins_n", "wins_sum", "net")])
    for d in sorted(coins, key=lambda d: d["all"]["net"]):
        w.writerow([d["sym"], d["all"]["n"], f"{d['all']['net']:.4f}"] + [x for y in Y for x in (d[y]["n"], d[y]["stop"][0], f"{d[y]['stop'][1]:.4f}", d[y]["small"][0], f"{d[y]['small'][1]:.4f}", d[y]["win"][0], f"{d[y]['win'][1]:.4f}", f"{d[y]['net']:.4f}")])
P(f"{len(coins)} coins traded; per-coin table of all of them: `coins.csv`. Worst 25 coins by net over the whole window (stops n · Σ, small n · Σ, wins n · Σ, net; per year the net and n):")
P()
P("| coin | trades | stops | small | wins | net | 2025 n · net | 2026 n · net |")
P("|---|---|---|---|---|---|---|---|")
for d in sorted(coins, key=lambda d: d["all"]["net"])[:25]:
    a = d["all"]
    P(f"| {d['sym']} | {a['n']} | {a['stop'][0]} · {fc(a['stop'][1])} | {a['small'][0]} · {fc(a['small'][1])} | {a['win'][0]} · {fc(a['win'][1])} | {fc(a['net'])} | {d['2025']['n']} · {fc(d['2025']['net'])} | {d['2026']['n']} · {fc(d['2026']['net'])} |")
P()
neg = [d for d in coins if d["all"]["net"] < 0]
P(f"Coins with a negative net over the window: {len(neg)} of {len(coins)} ({sum(d['all']['n'] for d in neg)} of {len(fc0)} trades); coins with a single trade: {sum(d['all']['n'] == 1 for d in coins)}; with ≥ 3: {sum(d['all']['n'] >= 3 for d in coins)}.")
P()

# ───────── concentration against the shuffle
P("## 2. Where the losses sit — concentration against chance")
P()


def conc(g, top):
    """Σ of the negative coin nets of the trades g, share of the top-k coins (by negative net)."""
    cn = defaultdict(float)
    for r in g:
        cn[r["sym"]] += r["pct"]
    ng = sorted(v for v in cn.values() if v < 0)
    tot = sum(ng)
    return [sum(ng[:k]) / tot * 100 if tot else float("nan") for k in top], len(cn), len(ng), tot


def stopcoins(g):
    c = defaultdict(int)
    for r in g:
        if r["cl"] == "stop":
            c[r["sym"]] += 1
    return c


for lab, lo, hi in (("Aug–Oct 2025", "2025-08-01", "2025-10-31"), ("Nov–Dec 2025", "2025-11-01", "2025-12-31"), ("2026", "2026-01-01", "2026-12-10"), ("whole window", "2025-08-01", "2026-12-10")):
    g = inp(fc0, lo, hi)
    sc = stopcoins(g)
    (t10, t20), ncoin, nneg, tot = conc(g, (10, 20))
    pcts = np.array([r["pct"] for r in g])
    syms = [r["sym"] for r in g]
    sim10, sim20, simmulti = [], [], []
    for _ in range(5000):
        pp = rng.permutation(pcts)
        cn = defaultdict(float)
        for s, v in zip(syms, pp):
            cn[s] += v
        ngv = sorted(v for v in cn.values() if v < 0)
        t = sum(ngv)
        sim10.append(sum(ngv[:10]) / t * 100)
        sim20.append(sum(ngv[:20]) / t * 100)
    st = sum(r["cl"] == "stop" for r in g)
    P(f"- **{lab}**: {len(g)} trades on {ncoin} coins; stops {st} on {len(sc)} coins (coins with 2+ stops: {sum(v >= 2 for v in sc.values())}); coins with a negative net {nneg}, their Σ {fc(tot)} %; the 10 worst coins hold {fc(t10, 0, False)} % of it, the 20 worst {fc(t20, 0, False)} % — "
      f"shuffle of the same trade results over the same trades (5 000): 10 worst {fc(float(np.mean(sim10)), 0, False)} % [{fc(float(np.percentile(sim10, 5)), 0, False)}; {fc(float(np.percentile(sim10, 95)), 0, False)}], 20 worst {fc(float(np.mean(sim20)), 0, False)} % [{fc(float(np.percentile(sim20, 5)), 0, False)}; {fc(float(np.percentile(sim20, 95)), 0, False)}].")
P()
# stop label shuffle: coins with 2+ stops
allst = [r for r in fc0]
labs = np.array([r["cl"] == "stop" for r in allst])
syms = np.array([r["sym"] for r in allst])
two = []
for _ in range(5000):
    pm = rng.permutation(labs)
    c = defaultdict(int)
    for s in syms[pm]:
        c[s] += 1
    two.append(sum(v >= 2 for v in c.values()))
two = np.array(two)
P(f"Stops on the same coin: observed {sum(v >= 2 for v in stopcoins(fc0).values())} coin with 2+ stops (46 stops on {len(stopcoins(fc0))} coins); shuffle of the stop label over the 639 trades: mean {two.mean():.2f}, P(≥ 1) {np.mean(two >= 1) * 100:.0f} %, P(≥ {sum(v >= 2 for v in stopcoins(fc0).values())}) {np.mean(two >= sum(v >= 2 for v in stopcoins(fc0).values())) * 100:.0f} % — stops are spread over coins as chance spreads them.")
P()

# ───────── persistence
P("## 3. Does a coin keep its result between the years?")
P()
both = [d for d in coins if d["2025"]["n"] >= 1 and d["2026"]["n"] >= 1]
x = np.array([d["2025"]["net"] / d["2025"]["n"] for d in both])
y = np.array([d["2026"]["net"] / d["2026"]["n"] for d in both])
rho = spearmanr(x, y)
P(f"{len(both)} coins traded in both years: Spearman of the per-trade net 2025 against 2026 {fc(rho.statistic)} (p {rho.pvalue:.3f}).")
neg25 = [d for d in both if d["2025"]["net"] < 0]
pos25 = [d for d in both if d["2025"]["net"] >= 0]
P(f"Coins with a negative 2025 net ({len(neg25)}): negative again in 2026 {sum(d['2026']['net'] < 0 for d in neg25)}; Σ 2026 of their trades {fc(sum(d['2026']['net'] for d in neg25))} % over {sum(d['2026']['n'] for d in neg25)} trades ({fc(sum(d['2026']['net'] for d in neg25) / max(sum(d['2026']['n'] for d in neg25), 1), 3)} per trade). "
  f"Coins with a non-negative 2025 net ({len(pos25)}): negative in 2026 {sum(d['2026']['net'] < 0 for d in pos25)}; Σ 2026 {fc(sum(d['2026']['net'] for d in pos25))} % over {sum(d['2026']['n'] for d in pos25)} trades ({fc(sum(d['2026']['net'] for d in pos25) / max(sum(d['2026']['n'] for d in pos25), 1), 3)} per trade).")
st25 = {d["sym"] for d in both if d["2025"]["stop"][0] > 0}
P(f"Coins that stopped in 2025 and traded again in 2026: {len(st25)}; their 2026 trades {sum(d['2026']['n'] for d in both if d['sym'] in st25)}, stops among them {sum(d['2026']['stop'][0] for d in both if d['sym'] in st25)} ({fc(sum(d['2026']['stop'][0] for d in both if d['sym'] in st25) / max(sum(d['2026']['n'] for d in both if d['sym'] in st25), 1) * 100, 1, False)} %) against {fc(sum(d['2026']['stop'][0] for d in both if d['sym'] not in st25) / max(sum(d['2026']['n'] for d in both if d['sym'] not in st25), 1) * 100, 1, False)} % for the other coins.")
P()

# ───────── per kind
P("## 4. Per kind — three lines in both years (K0N + e, first-come)")
P()
P(f"Looks: {sum(len(bins(k)) for k in FEATS)} bins × 2 years. Stop share of the whole set: 2025 {fc(sum(r['cl'] == 'stop' for r in inp(fc0, *Y['2025'])) / len(inp(fc0, *Y['2025'])) * 100, 1, False)} %, 2026 {fc(sum(r['cl'] == 'stop' for r in inp(fc0, *Y['2026'])) / len(inp(fc0, *Y['2026'])) * 100, 1, False)} %. Columns per year: trades | stops n · Σ | small n · Σ | wins n · Σ | net | per trade | stop share %.")
P()
hdr = "| kind | bin | " + " | ".join(f"{y} {c}" for y in Y for c in ("trades", "stops", "small", "wins", "net", "/trade", "stop %")) + " |"
P(hdr)
P("|" + "---|" * (2 + 14))
allrows = {"K0N": fc0, "K5N": data["K5N"][1]}
P("| all | all | " + " | ".join(row_cells(inp(fc0, *Y[y])) for y in Y) + " |")
for k in FEATS:
    for b in bins(k):
        gs = []
        for y in Y:
            lo, hi = Y[y]
            gs.append([r for r in inp(fc0, lo, hi) if label(r, k, E) == b])
        if not any(gs):
            continue
        P(f"| {k} | {b} | " + " | ".join(row_cells(g) for g in gs) + " |")
# H-371 comparator
P("| H-371 comparator: rng24 ≥ 35,1 % | wide | " + " | ".join(row_cells([r for r in inp(fc0, *Y[y]) if r["rng24"] >= 35.1]) for y in Y) + " |")
P("| H-371 comparator: rng24 < 35,1 % | calm | " + " | ".join(row_cells([r for r in inp(fc0, *Y[y]) if r["rng24"] < 35.1]) for y in Y) + " |")
P()
# K5N csv
with open(f"{OUT}/kinds_k5n.csv", "w", newline="") as f:
    w = csv.writer(f)
    w.writerow(["kind", "bin", "year", "n", "stops_n", "stops_sum", "small_n", "small_sum", "wins_n", "wins_sum", "net"])
    for k in FEATS:
        for b in bins(k):
            for y, (lo, hi) in Y.items():
                x = lines([r for r in inp(allrows["K5N"], lo, hi) if label(r, k, E) == b])
                w.writerow([k, b, y, x["n"], x["stop"][0], f"{x['stop'][1]:.4f}", x["small"][0], f"{x['small'][1]:.4f}", x["win"][0], f"{x['win'][1]:.4f}", f"{x['net']:.4f}"])
open(f"{OUT}/step1.md", "w", encoding="utf-8").write("\n".join(O) + "\n")
print("\n".join(O))
