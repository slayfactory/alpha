#!/usr/bin/env python3
"""TK-943 A (descriptive + the rule without a model): split the touch entries by «the density at L was eaten» (A2a / A2b labels)
and the rule «enter at the eat»: market sell at T_eat + 200 ms priced on the CHFT tape (last taker-sell print), P&L = the touch
part + the tape shift (amendment A pricing). Stops / small minuses / wins kept separate (В-263).

  python3 eatrule.py <frames-events.jsonl> <join.csv> <win root> > out.md
"""
import csv
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
os.environ.setdefault("TK943_WIN", sys.argv[3])
import modela  # noqa: E402

POS = 2500.0
J = {(r["sym"], int(r["t_entry"])): r for r in csv.DictReader(open(sys.argv[2])) if r["t_fill"] == "1"}
ev = [json.loads(l) for l in open(sys.argv[1])]


def cls(r, pn):
    return "stop" if r["t_kind"] == "stop" else ("win" if pn > 0 else "small")


def line(tr):
    out = []
    for k in ("stop", "small", "win"):
        x = [p for c, p in tr if c == k]
        out.append(f"{k} {len(x)} ({sum(x):+.0f})")
    return " · ".join(out) + f" · Σ {sum(p for _, p in tr):+.0f} (n {len(tr)})"


print("| year | group | touch-entry trades (engine P&L) | rule «enter at the eat + 200 ms» (tape-priced) |")
print("|---|---|---|---|")
for y in ("2025", "2026"):
    eaten, not_eaten, rule = [], [], []
    for i in ev:
        if "err" in i:
            continue
        r = J[(i["key"][0], int(i["key"][1]))]
        if r["day"][:4] != y:
            continue
        pn = float(r["t_net"])
        if i["t_eat"] is None:
            not_eaten.append((cls(r, pn), pn))
            continue
        eaten.append((cls(r, pn), pn))
        ref = modela.last_sell(i["key"][0], int(i["key"][1]), int(r["t_entry"]))
        pm = modela.last_sell(i["key"][0], int(i["key"][1]), int(i["t_eat"]) + 200)
        q = pn + (POS * (pm - ref) / ref if ref and pm else 0.0)
        if int(r["t_exit"]) < int(i["t_eat"]) + 200:
            q = pn
        rule.append((cls(r, q), q))
    print(f"| {y} | eaten | {line(eaten)} | {line(rule)} |")
    print(f"| {y} | not eaten | {line(not_eaten)} | — |")
