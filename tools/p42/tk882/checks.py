#!/usr/bin/env python3
"""TK-882 nitpick checks on the R30 cells (K0, K5): (1) left-censoring of the 30-day look-back (01.01-11.01 have < 30 d of history): ΔΣ A1 without January; (2) ΔΣ without the 5 best coins of the set;
(3) repeat trades on the same calendar day as another set trade (clustering): share. Usage: python3 checks.py /data/tk882/batch   (srv)"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import lib882 as L  # noqa: E402

for nm, cell in (("K0", "c0"), ("K5", "c5")):
    main, warm = L.cell_rows(cell)
    L.add_flags(main, warm)
    for x in ("30", "inf"):
        fl = f"first_{x}"
        rep = [r for r in main if not r[fl]]
        a1 = [r for r in rep if r["half"] == "A1"]
        a1nj = [r for r in a1 if r["day"] >= "2026-02-01"]
        allA1 = [r for r in main if r["half"] == "A1"]
        mean_nj = sum(r["pnl"] for r in main if r["half"] == "A1" and r["day"] >= "2026-02-01") / max(1, len([r for r in main if r["half"] == "A1" and r["day"] >= "2026-02-01"]))
        by = {}
        for r in rep:
            by[r["sym"]] = by.get(r["sym"], 0.0) + r["pnl"]
        top5 = sorted(by.values(), reverse=True)[:5]
        days = {}
        for r in rep:
            days[r["day"]] = days.get(r["day"], 0) + 1
        multi = sum(v for v in days.values() if v > 1)
        print(f"{nm} R{x}: set {len(rep)} Σ {sum(r['pnl'] for r in rep):+.1f}; A1 Feb–Jun only: n {len(a1nj)} Σ {sum(r['pnl'] for r in a1nj):+.1f} → ΔΣ {0.5 * sum(r['pnl'] for r in a1nj):+.1f}, excess over random {0.5 * (sum(r['pnl'] for r in a1nj) - len(a1nj) * mean_nj):+.1f}; "
              f"Σ without the 5 best coins {sum(r['pnl'] for r in rep) - sum(top5):+.1f} (ΔΣ {0.5 * (sum(r['pnl'] for r in rep) - sum(top5)):+.1f}); set trades on a day with ≥ 2 set trades: {multi} of {len(rep)}; "
              f"set trades in Jan: {sum(r['day'] < '2026-02-01' for r in rep)}, first_30 trades in 01.01–11.01 (look-back < 30 d): {sum(r[fl] for r in main if r['day'] <= '2026-01-11')} of {sum(1 for r in main if r['day'] <= '2026-01-11')}")
