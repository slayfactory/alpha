#!/usr/bin/env python3
"""TK-1003 step 2: the five pre-registered pools (A1, A2 from 2025 kinds; R1, R2, R3 rolling) against trading everything; K0N + e and K5N + e; the complement; the random-cut null.
  /data/tk592/venv/bin/python -I step2.py rows.csv outdir        (srv; stored rows only; PS-1370 is the pre-registration)
"""
import csv
import os
import sys

import numpy as np

sys.path.insert(1, os.path.dirname(os.path.abspath(__file__)))
from lib import *  # noqa: E402,F401,F403
from rules import *  # noqa: E402,F401,F403

R = load(sys.argv[1])
OUT = sys.argv[2]
os.makedirs(OUT, exist_ok=True)
O = []
DRAWS, SEED = 2000, 10031
PER = (("2025", "2025-08-01", "2025-12-31"), ("2026", "2026-01-01", "2026-12-10"), ("14.11-10.12", "2026-11-14", "2026-12-10"))
WHOLE = ("2025-08-01", "2026-12-10")


def P(s=""):
    O.append(s)


data = {}
for cell in CELLS:
    rows = [r for r in R if r["cell"] == cell]
    add_history(rows)
    rows.sort(key=lambda r: (r["ent"], r["sym"]))
    data[cell] = (rows, first_come(rows))
rows0, fc0 = data["K0N"]
fc25 = [r for r in fc0 if r["day"] <= "2025-12-31"]
E = edges(fc25)
cells, A1, A2 = pick_cells(fc25, E)
P("# TK-1003 step 2 — pools against trading everything (position = deposit; % of the deposit)")
P()
P(f"## 0. The 2a choice (K0N 2025 only: {len(fc25)} trades; {len(cells)} cells with ≥ 20 trades; qualifying = Σ % < 0)")
P()
P("| feature | bin | 2025 trades | 2025 Σ % | qualifies |")
P("|---|---|---|---|---|")
for k, b, n, s in cells:
    P(f"| {k} | {b} | {n} | {fc(s)} | {'yes' if s < 0 else ''} |")
P()
P("A1 = " + (", ".join(f"{k} {b} (2025: {n} trades, Σ {fc(s)})" for k, b, n, s in A1) or "no kind qualifies") + ".")
P("A2 = " + (" + ".join(f"{k} {b} ({n} trades, Σ {fc(s)})" for k, b, n, s in A2) or "no kind qualifies") + ".")
P()
POOLS = {}
if A1:
    POOLS["A1"] = ("kind: " + ", ".join(f"{k} {b}" for k, b, *_ in A1), make_pool(A1, E))
if A2:
    POOLS["A2"] = ("kinds: " + " + ".join(f"{k} {b}" for k, b, *_ in A2), make_pool(A2, E))
for k, (t, f) in ROLL.items():
    POOLS[k] = (t, f)


def stats_row(g, lo, hi, cell, base_pp=None):
    x = lines(g)
    pp = pp_month(x["net"], lo, hi, cell)
    d = f" | {fc(pp - base_pp)}" if base_pp is not None else " | "
    return x, pp, f"{x['n']} | {x['stop'][0]} · {fc(x['stop'][1])} | {x['small'][0]} · {fc(x['small'][1])} | {x['win'][0]} · {fc(x['win'][1])} | {fc(x['net'])} | {fc(pp)}{d}"


def null_draws(rows, k, cell, base_pps, seed):
    """DRAWS random subsets of k rows dropped, first-come re-applied: Δ pp a month per period."""
    rng = np.random.default_rng(seed)
    ent = [r["ent"] for r in rows]
    ext = [r["ext"] for r in rows]
    pct = [r["pct"] for r in rows]
    pid = []
    for r in rows:
        pid.append([1 if lo <= r["day"] <= hi else 0 for _, lo, hi in PER])
    div = [ndays(lo, hi, cell) / DAY for _, lo, hi in PER]
    N = len(rows)
    out = np.zeros((DRAWS, len(PER)))
    for d in range(DRAWS):
        drop = set(rng.choice(N, k, replace=False).tolist()) if k else set()
        busy, tot = -1, [0.0] * len(PER)
        for i in range(N):
            if i in drop or ent[i] < busy:
                continue
            busy = ext[i]
            for j in range(len(PER)):
                if pid[i][j]:
                    tot[j] += pct[i]
        out[d] = [tot[j] / div[j] - base_pps[j] for j in range(len(PER))]
    return out


RES = {}
MONTHS = {}
for pk, (txt, excl) in POOLS.items():
    P(f"## Pool {pk} — {txt}")
    P()
    RES[pk] = {}
    for cell in CELLS:
        rows, base = data[cell]
        kept, drop = apply_pool(rows, excl)
        exr = [r for r in rows if excl(r)]
        base_pps = [pp_month(lines(inp(base, lo, hi))["net"], lo, hi, cell) for _, lo, hi in PER]
        nl = null_draws(rows, len(exr), cell, base_pps, SEED + (0 if cell == "K0N" else 1))
        P(f"### {cell} — {len(rows)} rows, base {len(base)} trades; the pool drops {len(exr)} rows ({len(exr) / len(rows) * 100:.1f} %), keeps {len(kept)} trades (base {len(base)}); the complement alone {len(drop)} trades")
        P()
        P("| period | set | trades | stops n · Σ | small n · Σ | wins n · Σ | net % | pp a month | Δ pp a month |")
        P("|---|---|---|---|---|---|---|---|---|")
        RES[pk][cell] = {}
        for j, (lab, lo, hi) in enumerate(PER):
            b = inp(base, lo, hi)
            xb, ppb, sb = stats_row(b, lo, hi, cell)
            xk, ppk, sk = stats_row(inp(kept, lo, hi), lo, hi, cell, ppb)
            xd, ppd, sd = stats_row(inp(drop, lo, hi), lo, hi, cell, ppb)
            P(f"| {lab} | everything | {sb} | |")
            P(f"| {lab} | pool kept | {sk} |")
            P(f"| {lab} | only the excluded (opposite) | {sd} |")
            ex = [r for r in b if excl(r)]
            exs = [r for r in ex if r["cl"] == "stop"]
            rc = len(ex) / len(b) * 100 if b else float("nan")
            sc = len(exs) / xb["stop"][0] * 100 if xb["stop"][0] else float("nan")
            nonstop = sum(r["pct"] for r in ex if r["cl"] != "stop")
            pv = (np.sum(nl[:, j] >= ppk - ppb) + 1) / (DRAWS + 1)
            freed = xk["net"] - (xb["net"] - sum(r["pct"] for r in ex))
            RES[pk][cell][lab] = dict(delta=ppk - ppb, rows_cut=rc, stops_cut=sc, nonstop=nonstop, p=pv, kept=xk, base=xb, opp=xd, opp_delta=ppd - ppb, freed=freed, ex_n=len(ex), ex_stops=(len(exs), sum(r["pct"] for r in exs)), ex_all=lines(ex))
            P(f"| {lab} | cut among base trades | {len(ex)} of {len(b)} = {fc(rc, 1, False)} % of trades; stops {len(exs)} of {xb['stop'][0]} = {fc(sc, 1, False)} % (enrichment {fc(sc / rc if rc else float('nan'), 2, False)}); removed non-stop Σ {fc(nonstop)} %; freed-slot Σ {fc(freed)} %; random cut of the same {len(exr)} rows: Δ ≥ pool in {fc(pv * 100, 0, False)} % of {DRAWS} (random mean {fc(float(nl[:, j].mean()))}, 5–95 % [{fc(float(np.percentile(nl[:, j], 5)))}; {fc(float(np.percentile(nl[:, j], 95)))}]) | | | | | |")
        P()
        # key metrics, whole window
        P(f"Key metrics {cell}, whole window {WHOLE[0]} … {min(WHOLE[1], LAST[cell])}:")
        P()
        P("| set | trades | win rate % | stops a month | worst month % | months ≥ 3 % | перехай, days | pp a month |")
        P("|---|---|---|---|---|---|---|---|")
        for nm, g in (("everything", base), ("pool kept", kept), ("only the excluded (opposite)", drop)):
            m = key_metrics(g, WHOLE[0], WHOLE[1], cell)
            P(f"| {nm} | {m['n']} | {fc(m['win_rate'], 1, False)} | {fc(m['stops_mo'], 2, False)} | {fc(m['worst'])} | {m['ge3']} of {len(m['months'])} | {m['rehigh']} | {fc(m['pp'])} |")
            if cell == "K0N":
                MONTHS[(pk, nm)] = m["months"]
        P()
    P()

# months table K0N
ms = list(MONTHS[(next(iter(POOLS)), "everything")].keys())
with open(f"{OUT}/months_k0n.csv", "w", newline="") as f:
    w = csv.writer(f)
    w.writerow(["month", "everything"] + [f"{pk}_{s}" for pk in POOLS for s in ("kept", "opposite")])
    for m in ms:
        w.writerow([m, f"{MONTHS[(next(iter(POOLS)), 'everything')][m]:.3f}"] + [f"{MONTHS[(pk, s)][m]:.3f}" for pk in POOLS for s in ("pool kept", "only the excluded (opposite)")])

# verdict table
P("## Verdicts by the rule of PS-1370")
P()
P("| pool | Δ K0N 2025 | Δ K0N 2026 | Δ K5N 2025 | Δ K5N 2026 | Δ K0N 14.11–10.12 | random p K0N 2025 / 2026 | enrichment K0N 2025 / 2026 | verdict |")
P("|---|---|---|---|---|---|---|---|---|")
VER = {}
for pk in POOLS:
    a, b, c, d, e = (RES[pk]["K0N"]["2025"], RES[pk]["K0N"]["2026"], RES[pk]["K5N"]["2025"], RES[pk]["K5N"]["2026"], RES[pk]["K0N"]["14.11-10.12"])
    enr = [x["stops_cut"] / x["rows_cut"] if x["rows_cut"] and x["rows_cut"] == x["rows_cut"] else float("nan") for x in (a, b)]
    enr_ok = all(v == v and v > 1 for v in enr)
    insample = pk in ("A1", "A2")
    signs = (b["delta"] > 0 and d["delta"] > 0) if insample else all(x["delta"] > 0 for x in (a, b, c, d))
    pr_ok = b["p"] <= 0.10 and (insample or a["p"] <= 0.10)
    if signs and pr_ok and enr_ok:
        v = "works"
    elif signs and enr_ok:
        v = "a plus not separable from a random cut"
    elif signs:
        v = "signs hold; no stop enrichment; not separable"
    else:
        v = "does not work"
    VER[pk] = v
    P(f"| {pk} | {fc(a['delta'])} | {fc(b['delta'])} | {fc(c['delta'])} | {fc(d['delta'])} | {fc(e['delta'])} | {fc(a['p'], 2, False)} / {fc(b['p'], 2, False)} | {fc(enr[0], 2, False)} / {fc(enr[1], 2, False)} | {v}{' (2025 in-sample)' if insample else ''} |")
P()

# compact tables for the finding
S2 = []
S2.append("| pool | rule | K0N kept trades (of 639) | K0N Δ pp a month 2025 · 2026 · 14.11–10.12 | K5N Δ 2025 · 2026 | stops cut % / trades cut %, K0N 2025 · 2026 | non-stop Σ % removed, K0N 2025 · 2026 | opposite (only the excluded) Δ K0N 2025 · 2026 | verdict |")
S2.append("|---|---|---|---|---|---|---|---|---|")
for pk, (txt, excl) in POOLS.items():
    a, b, c, d, e = (RES[pk]["K0N"]["2025"], RES[pk]["K0N"]["2026"], RES[pk]["K5N"]["2025"], RES[pk]["K5N"]["2026"], RES[pk]["K0N"]["14.11-10.12"])
    S2.append(f"| {pk} | {txt} | {a['kept']['n'] + b['kept']['n']} | {fc(a['delta'])} · {fc(b['delta'])} · {fc(e['delta'])} | {fc(c['delta'])} · {fc(d['delta'])} | {fc(a['stops_cut'], 0, False)} / {fc(a['rows_cut'], 0, False)} · {fc(b['stops_cut'], 0, False)} / {fc(b['rows_cut'], 0, False)} | {fc(a['nonstop'])} · {fc(b['nonstop'])} | {fc(a['opp_delta'])} · {fc(b['opp_delta'])} | {VER[pk]} |")
S2.append("")
S2.append("Three lines of the KEPT set (stops n · Σ % | small n · Σ % | wins n · Σ % | net %), K0N and K5N, by year; the first row of each block is everything:")
S2.append("")
S2.append("| cell | period | set | trades | stops | small | wins | net % | pp a month |")
S2.append("|---|---|---|---|---|---|---|---|---|")
for cell in CELLS:
    rows, base = data[cell]
    for lab, lo, hi in PER[:2]:
        xb = lines(inp(base, lo, hi))
        S2.append(f"| {cell} | {lab} | everything | {xb['n']} | {xb['stop'][0]} · {fc(xb['stop'][1])} | {xb['small'][0]} · {fc(xb['small'][1])} | {xb['win'][0]} · {fc(xb['win'][1])} | {fc(xb['net'])} | {fc(pp_month(xb['net'], lo, hi, cell))} |")
        for pk in POOLS:
            xk = RES[pk][cell][lab]["kept"]
            S2.append(f"| {cell} | {lab} | {pk} kept | {xk['n']} | {xk['stop'][0]} · {fc(xk['stop'][1])} | {xk['small'][0]} · {fc(xk['small'][1])} | {xk['win'][0]} · {fc(xk['win'][1])} | {fc(xk['net'])} | {fc(pp_month(xk['net'], lo, hi, cell))} |")
S2.append("")
S2.append("Key metrics, whole window, K0N / K5N (win rate % · stops a month · worst month % · months ≥ 3 % · перехай days · pp a month):")
S2.append("")
S2.append("| set | K0N | K5N |")
S2.append("|---|---|---|")
for nm in ["everything"] + [f"{pk} {s}" for pk in POOLS for s in ("kept", "only excluded")]:
    cs = []
    for cell in CELLS:
        rows, base = data[cell]
        if nm == "everything":
            g = base
        else:
            pk, s = nm.split(" ", 1)
            kept, drop = apply_pool(rows, POOLS[pk][1])
            g = kept if s == "kept" else drop
        m = key_metrics(g, WHOLE[0], WHOLE[1], cell)
        cs.append(f"{m['n']} trades · {fc(m['win_rate'], 1, False)} · {fc(m['stops_mo'], 2, False)} · {fc(m['worst'])} · {m['ge3']}/{len(m['months'])} · {m['rehigh']} · {fc(m['pp'])}")
    S2.append(f"| {nm} | {cs[0]} | {cs[1]} |")
open(f"{OUT}/summary.md", "w", encoding="utf-8").write("\n".join(S2) + "\n")

open(f"{OUT}/step2.md", "w", encoding="utf-8").write("\n".join(O) + "\n")
print("\n".join(O))
