#!/usr/bin/env python3
"""TK-943 A: every look (prereg void pricing, amendment A tape / Δ=0, A2a, A2b) — per test year: model vs base vs touch line,
stops / small minuses / wins n ($) separate, new highs, longest days without a new high.

  python3 summary_a.py <dir with A*/results.json> > A-summary.md
"""
import json
import sys

R = sys.argv[1]
SETS = [("prereg label, replay best-bid pricing (VOID, PS-1220)", "A-replay-void"), ("prereg label, tape pricing", "A-tape"), ("prereg label, Δ = 0", "A-none"),
        ("A2a eat-check fix, tape", "A2a-tape"), ("A2a eat-check fix, Δ = 0", "A2a-none"), ("A2b standing wall, tape", "A2b-tape"), ("A2b standing wall, Δ = 0", "A2b-none")]


def ln(d, c=None):
    s = f"stops {d['stop'][0]} ({d['stop'][1]:+.0f}) · small {d['small'][0]} ({d['small'][1]:+.0f}) · wins {d['win'][0]} ({d['win'][1]:+.0f}) · **Σ {d['sum']:+.0f}**"
    return s + (f" · highs {c[0]} · gap {c[1]:.0f} d" if c else "")


print("| set | test year | q % | model | base K5N | touch line (no model) | random-subset pct | pass |")
print("|---|---|---|---|---|---|---|---|")
for name, d in SETS:
    for x in json.load(open(f"{R}/{d}/results.json"))["res"]:
        print(f"| {name} | {x['test']} | {x['q']} | {ln(x['lines'], x['curve'])} | {ln(x['base_lines'], x['base_curve'])} | {ln(x['touch_lines'], x['touch_curve'])} | "
              f"{x['pct']:.0f} | {'yes' if x['passed'] else 'no'} |")
