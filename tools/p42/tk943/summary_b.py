#!/usr/bin/env python3
"""TK-943 B: every look of the prereg + amendment ranked by the weaker test year (search mode), stops and small minuses as separate lines.

  python3 summary_b.py <out root> > B-summary.md
"""
import json
import sys

R = sys.argv[1]
SETS = [("prereg (371 features, train one year → test other)", "B"), ("F1 compact (32 features, cross-year)", "B-compact"),
        ("F2 pooled purged CV, 371 features", "B-pooled"), ("F2 pooled purged CV, compact", "B-pooled-compact")]
rows = []
for name, d in SETS:
    res = json.load(open(f"{R}/{d}/results.json"))
    by = {}
    for x in res:
        by.setdefault((x["label"], x["k"]), {})[x["test"]] = x
    for (lab, k), yy in by.items():
        a, b = yy["2025"], yy["2026"]
        rows.append((min(a["V"], b["V"]), name, lab, k, a, b))
rows.sort(key=lambda r: -r[0])


def cut(x):
    s = x["skip_lines"]
    return (f"{x['n_skip']}: stops {s['stop'][0]} ({s['stop'][1]:+.0f}) · small {s['small'][0]} ({s['small'][1]:+.0f}) · wins {s['win'][0]} ({s['win'][1]:+.0f}) "
            f"→ V {x['V']:+.0f} $ (pct {x['pct']:.0f})" if x["n_skip"] else "0")


print("| # | set | label | k % | 2025 skipped (test) | 2026 skipped (test) | pass 2025 / 2026 |")
print("|---|---|---|---|---|---|---|")
for i, (w, name, lab, k, a, b) in enumerate(rows, 1):
    print(f"| {i} | {name} | {lab} | {k} | {cut(a)} | {cut(b)} | {'yes' if a['passed'] else 'no'} / {'yes' if b['passed'] else 'no'} |")
