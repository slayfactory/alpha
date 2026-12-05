#!/usr/bin/env python3
"""TK-896 step 1 (PS-1177 §3): which signs enter the score — A1 ONLY (entry days 01.01-30.06), K5N P&L at x1. A2 / F are not printed here.
Entry rule: flagged set n >= 15 AND mean $/trade of the set vs the rest in the stated direction (good: set > rest; warning: set < rest); tie / wrong direction = out.
Writes the selected sign names to <out>/selected.txt."""
import sys

import numpy as np

import lib896 as X

out = sys.argv[1] if len(sys.argv) > 1 else "/data/tk896/out"
rows = [r for r in X.load() if r["half"] == "A1"]
N, K = len(rows), sum(r["kind"] == "stop" for r in rows)
print(f"A1: {N} trades, Σ {sum(r['pnl'] for r in rows):+.1f}, stops {K}\n")
print("| sign | dir | set n | set Σ | set mean $/trade | rest n | rest mean | diff | stops set (share) | stops rest (share) | wins set n·avg | wins rest n·avg | verdict |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|")
sel = []
for nm, sg, txt, _ in X.SIGNS:
    s = [r for r in rows if r["f_" + nm]]
    o = [r for r in rows if not r["f_" + nm]]
    ms, mo = np.mean([r["pnl"] for r in s]), np.mean([r["pnl"] for r in o])
    ks, ko = sum(r["kind"] == "stop" for r in s), sum(r["kind"] == "stop" for r in o)
    ws = [r["pnl"] for r in s if r["pnl"] > 0]
    wo = [r["pnl"] for r in o if r["pnl"] > 0]
    ok = len(s) >= 15 and ((ms > mo) if sg > 0 else (ms < mo))
    if ok:
        sel.append(nm)
    print(f"| {nm} | {'good' if sg > 0 else 'warn'} | {len(s)} | {sum(r['pnl'] for r in s):+.1f} | {ms:+.2f} | {len(o)} | {mo:+.2f} | {ms - mo:+.2f} | {ks} ({ks / len(s) * 100:.1f} %) | {ko} ({ko / len(o) * 100:.1f} %) | {len(ws)}·{np.mean(ws):+.2f} | {len(wo)}·{np.mean(wo):+.2f} | {'**IN**' if ok else 'out'} |")
print("\nSelected:", ",".join(sel))
open(f"{out}/selected.txt", "w").write(",".join(sel))
