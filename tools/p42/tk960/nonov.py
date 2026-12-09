#!/usr/bin/env python3
"""TK-960: 2025 owner key metrics without November 2025 (trades of 2025-11 removed from the curve).  python3 nonov.py <root:cell:label>…"""
import sys
import lib as L
print("| variant | 2025 all: max d · Sh · stops · small | w/o Nov: max d · Sh · stops · small · Σ |\n|---|---|---|")
for spec in sys.argv[1:]:
    root, cell, lab = spec.split(":")
    rows = L.load_cell(root, cell)
    a = L.metrics(rows, "2025")
    b = L.metrics(rows, "2025", [r["day"][:7] != "2025-11" for r in rows])
    print(f"| {lab} | {a['gap']:.0f} · {a['sh']:.2f} · {a['sn']} · {a['smn']} | {b['gap']:.0f} · {b['sh']:.2f} · {b['sn']} · {b['smn']} · {b['tot']:+.0f} |")
