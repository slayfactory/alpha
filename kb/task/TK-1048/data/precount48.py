#!/usr/bin/env python3
"""TK-1048 pre-run counts (stored rows only, no engine run, no coin ranking built here): the keep-list family on the base `x_e25_cn`
(K0N + e, 615 first-come trades, 2025-08-01 .. 2026-11-13). Sources: kb/task/TK-1003/data/rows.csv (trades, listing age at entry),
kb/task/TK-1040/data/report40.md (quintile table printed by TK-1040: V30 = median daily range of 30 d, the closest printed cousin of NATR),
kb/task/TK-1040/data/trades40.csv (C skip rows = the C-riskiest fifth).
P&L is printed only for groups TK-1040 already printed; the unseen cells (age 30 / 90, unions) get COUNTS only.
  PYTHONUTF8=1 python kb/task/TK-1048/data/precount48.py > kb/task/TK-1048/data/precount48.md
"""
import collections
import csv
import re

import numpy as np

D = "kb/task/"
LAST, M = "2026-11-13", 16.0
rows = [r for r in csv.DictReader(open(D + "TK-1003/data/rows.csv", encoding="utf-8")) if r["cell"] == "K0N" and r["fc"] == "1" and r["day"] <= LAST]
for r in rows:
    r["p"], r["age"], r["stop"] = float(r["pct"]), float(r["age"]), r["kind"] == "stop"
    r["y"], r["mo"], r["lw"] = r["day"][:4], r["day"][:7], r["kind"] == "trail"
N, TOT = len(rows), sum(r["p"] for r in rows)
NST = sum(r["stop"] for r in rows)
by_y = lambda y: sum(r["p"] for r in rows if r["y"] == y)
print(f"# TK-1048 pre-run counts (stored rows, no run): base {N} trades, {NST} stops, Σ {TOT:+.2f} % = {TOT / M:+.2f} pp a month; "
      f"2025 {sum(r['y'] == '2025' for r in rows)} trades Σ {by_y('2025'):+.1f} % / 2026 {sum(r['y'] == '2026' for r in rows)} trades Σ {by_y('2026'):+.1f} %; "
      f"coins traded {len({r['sym'] for r in rows})}\n")


def grp(sel, money):
    s = (f"{len(sel)} trades ({100 * len(sel) / N:.0f} %) · stops {sum(r['stop'] for r in sel)} · long wins {sum(r['lw'] for r in sel)}"
         f" · coins {len({r['sym'] for r in sel})}")
    if money:
        s += f" · Σ {sum(r['p'] for r in sel):+.1f} % (2025 {sum(r['p'] for r in sel if r['y'] == '2025'):+.1f} / 2026 {sum(r['p'] for r in sel if r['y'] == '2026'):+.1f})"
    return s


print("## A. Listing age at the signal (rows.csv `age` = days since the coin's first minute bar; Σ printed only for < 60 d, the group TK-1040 printed as +22.2 % by MONTH-START age)\n")
for a in (30, 60, 90):
    k = [r for r in rows if r["age"] < a]
    print(f"- Y{a} kept: {grp(k, a == 60)}; cut: {N - len(k)} trades, stops {NST - sum(r['stop'] for r in k)}")
mos = sorted({r["mo"] for r in rows})
print("- age < 60 trades / all trades by entry month: " + " ".join(f"{m[2:]}:{sum(1 for r in rows if r['mo'] == m and r['age'] < 60)}/{sum(1 for r in rows if r['mo'] == m)}" for m in mos))
print(f"- age < 60: 2025 {sum(1 for r in rows if r['age'] < 60 and r['y'] == '2025')} of {sum(r['y'] == '2025' for r in rows)} trades, 2026 {sum(1 for r in rows if r['age'] < 60 and r['y'] == '2026')} of {sum(r['y'] == '2026' for r in rows)}; "
      f"last 6 entry months (2026-06..11): {sum(1 for r in rows if r['age'] < 60 and r['mo'] >= '2026-06')} of {sum(1 for r in rows if r['mo'] >= '2026-06')}")
print(f"- age_floor = 1 (censored at the store start 12.12.2024) among age < 90: {sum(1 for r in rows if r['age'] < 90 and r['age_floor'] == '1')} (must be 0)\n")

# C-riskiest fifth (TK-1040 C skip rows, list by signal month): match to base rows by (coin, entry day), nearest base P&L (the csv rounds to 4 digits)
q5 = collections.defaultdict(list)
n_listed = 0
for r in csv.DictReader(open(D + "TK-1040/data/trades40.csv", encoding="utf-8")):
    if r["cell"] == "C skip" and r["knock_on"] == "0":
        q5[(r["sym"], r["entry_day"])].append(float(r["base_pnl_pct"]))
        n_listed += 1
for r in rows:
    c = q5.get((r["sym"], r["day"]), [])
    j = min(range(len(c)), key=lambda i: abs(c[i] - r["p"])) if c else None
    r["q5"] = j is not None and abs(c[j] - r["p"]) < 0.002
    if r["q5"]:
        c.pop(j)
print("## B. Comparison row, exact on stored rows: the TK-1040 composite C list (riskiest fifth, refit on the 1st) and its union with age < 60 d\n")
print(f"- matched C-T20 base trades: {sum(r['q5'] for r in rows)} of {n_listed} listed rows (TK-1040: 231 cut by signal month, 230 in its table by entry month)")
print(f"- C20 only: {grp([r for r in rows if r['q5']], True)}")
u = [r for r in rows if r["q5"] or r["age"] < 60]
print(f"- C20 ∪ Y60: {grp(u, False)}; cut: {N - len(u)} trades, stops {NST - sum(r['stop'] for r in u)}")
print(f"- young (< 60 d) trades outside C20: {sum(1 for r in rows if r['age'] < 60 and not r['q5'])}; C20 trades older than 60 d: {sum(1 for r in rows if r['q5'] and r['age'] >= 60)}\n")

# TK-1040 quintile table (L1), scores V30 and C
txt = open(D + "TK-1040/data/report40.md", encoding="utf-8").read().split("**Line L1**")[1].split("**Line A8**")[0]
tab = collections.defaultdict(dict)
for ln in txt.splitlines():
    c = [x.strip() for x in ln.strip("|").split("|")]
    if len(c) == 9 and c[0] in ("V30", "C"):
        tab[c[0]][c[1]] = dict(n=int(c[2]), st=int(c[3]), s=float(c[6]), y25=float(c[7]), y26=float(c[8]))
print("## C. Proxy of the plain-market keep-list on the TK-1040 quintile print (L1; V30 = median daily range of 30 d, ρ 0.72 month to month; the NATR30h / BIG60 lists are NOT built here)\n")
print("| score · keep rule (5 = riskiest fifth; n/a = no valid score, the new listings) | kept trades | kept stops | kept Σ % | cut trades | cut stops | cut Σ % (2025 / 2026) | Δ pp a month before knock-on (2025 / 2026) |\n|---|---|---|---|---|---|---|---|")
PROXY = {}
for sc in ("V30", "C"):
    t = tab[sc]
    for name, keep in (("Q5", ("5",)), ("Q4-5", ("5", "4")), ("Q3-5", ("5", "4", "3")), ("Q5 + n/a", ("5", "n/a")), ("Q4-5 + n/a", ("5", "4", "n/a")), ("Q3-5 + n/a", ("5", "4", "3", "n/a"))):
        cut = [k for k in t if k not in keep]
        f = lambda ks, key: sum(t[k][key] for k in ks)
        PROXY[(sc, name)] = (f(keep, "n"), -f(cut, "s") / M)
        print(f"| {sc} · {name} | {f(keep, 'n')} | {f(keep, 'st')} | {f(keep, 's'):+.1f} | {f(cut, 'n')} | {f(cut, 'st')} | {f(cut, 's'):+.1f} ({f(cut, 'y25'):+.1f} / {f(cut, 'y26'):+.1f}) | {-f(cut, 's') / M:+.2f} ({-f(cut, 'y25') / 5:+.2f} / {-f(cut, 'y26') / 11:+.2f}) |")
print()

# D. the bar: random persistent coin lists (T-match from the keep side), 2000 draws, seed 1048; rho = 1; stored rows, knock-on ignored (<= 11 non-first-come rows exist)
rng = np.random.default_rng(1048)
coins = sorted({r["sym"] for r in rows})
ci = {c: i for i, c in enumerate(coins)}
cid = np.array([ci[r["sym"]] for r in rows])
p = np.array([r["p"] for r in rows])
st = np.array([r["stop"] for r in rows])
y25 = np.array([r["y"] == "2025" for r in rows])
per_coin = np.bincount(cid, minlength=len(coins))
print("## D. The bar: random persistent coin lists (one random coin order kept in all 16 months; coins added until the kept trades reach the target); 2000 draws, seed 1048; Δ pp a month = (kept Σ − base Σ) / months\n")
print("| kept trades target (cell it matches) | Δ pooled p5 / p50 / p95 | Δ 2025 p5 / p50 / p95 | Δ 2026 p5 / p50 / p95 | stops kept p5 / p50 / p95 (of 42) | stops cut by a random cut of the same size p5 / p50 / p95 | stored proxy Δ · share of random lists at or below it |\n|---|---|---|---|---|---|---|")
for tgt, nm, px in ((164, "Y60 alone", (164, (sum(r["p"] for r in rows if r["age"] < 60) - TOT) / M)), (231, "C20 alone", PROXY[("C", "Q5")]), (278, "N20 alone (V30 proxy)", PROXY[("V30", "Q5")]),
                    (379, "C20 + unscored (the TK-1040 keep-list)", PROXY[("C", "Q5 + n/a")]), (390, "N20 + unscored (V30 proxy)", PROXY[("V30", "Q5 + n/a")]),
                    (497, "N40 + unscored (V30 proxy)", PROXY[("V30", "Q4-5 + n/a")])):
    res = []
    for _ in range(2000):
        order = rng.permutation(len(coins))
        k = np.searchsorted(np.cumsum(per_coin[order]), tgt) + 1
        keepc = np.zeros(len(coins), bool)
        keepc[order[:k]] = True
        m = keepc[cid]
        res.append(((p[m].sum() - p.sum()) / M, (p[m & y25].sum() - p[y25].sum()) / 5, (p[m & ~y25].sum() - p[~y25].sum()) / 11, st[m].sum()))
    a = np.array(res)
    q = lambda col: " / ".join(f"{np.percentile(a[:, col], x):+.2f}" for x in (5, 50, 95))
    h = rng.hypergeometric(NST, N - NST, N - tgt, 4000)
    cell = f"{px[1]:+.2f} · {100 * np.mean(a[:, 0] <= px[1]):.0f} %" if px else "—"
    print(f"| {tgt} ({nm}) | {q(0)} | {q(1)} | {q(2)} | {' / '.join(str(int(np.percentile(a[:, 3], x))) for x in (5, 50, 95))} | "
          f"{' / '.join(str(int(np.percentile(h, x))) for x in (5, 50, 95))} | {cell} |")
print("\nReading: the random-list median Δ is about −(1 − kept share) × the base pp a month; a keep-list is read against it, per year (the per-year band is wider than the pooled one).")
