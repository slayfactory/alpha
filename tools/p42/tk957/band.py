#!/usr/bin/env python3
"""TK-957 amendment 5 (post hoc): band skip rows on K0 / K5N / K0N with the owner key metrics per year and month. Reuses analyze.py up to the grid.
  python3 band.py <out dir>     (srv)"""
import os, sys
src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "analyze.py"), encoding="utf-8").read()
exec(compile(src[:src.index("VARS = [")], "analyze_head", "exec"))
ROWS = [("skip A1 ∈ [20, 30)", lambda r: 20 <= r["A1"] < 30), ("skip A1 ∈ [10, 30)", lambda r: 10 <= r["A1"] < 30),
        ("skip A1 ∈ [20, 30) ∪ (b) A1 < 40", lambda r: 20 <= r["A1"] < 30 or (r["A1"] < 40 and r["sl7"]))]
o = ["# TK-957 amendment 5 — post-hoc band skips (найдено на этих данных)\n\nmetrics: max d to a new high · WR · Sharpe · stops in a row · minuses in a row · minuses n · stops n · R:R\n"]
for lab, f in ROWS:
    o.append(f"\n## {lab}\n\n| base | year | fired | stops cut (exp.) | small cut (exp.) | wins cut (exp.) | base | variant | Σ $ (Δ) |\n|---|---|---|---|---|---|---|---|---|\n")
    for name in ("K0", "K5N", "K0N"):
        for y in ("2025", "2026"):
            rows = yr(name, y)
            bq = stats(rows, [1.0] * len(rows), y, name)
            w = [0.0 if f(r) else 1.0 for r in rows]
            q = stats(rows, w, y, name)
            nf = w.count(0.0)
            sh = nf / len(rows)
            cut = lambda c: f"{bq[c][0] - q[c][0]} ({sh * bq[c][0]:.1f})"
            o.append(f"| {name} | {y} | {nf} | {cut('stop')} | {cut('small')} | {cut('win')} | {mstr(bq['om'])} | {mstr(q['om'])} | {q['tot']:+.1f} ({q['tot'] - bq['tot']:+.1f}) |\n")
    for name in ("K0", "K5N"):
        o.append(f"\n### {lab} — months {name}\n\n| month | base | variant | stops n · $ base → var | small n · $ base → var | Δ $ |\n|---|---|---|---|---|---|\n")
        for y in ("2025", "2026"):
            rows = yr(name, y)
            bq = stats(rows, [1.0] * len(rows), y, name)
            q = stats(rows, [0.0 if f(r) else 1.0 for r in rows], y, name)
            for m in sorted(bq["mon"]):
                b_, v_ = bq["mon"][m], q["mon"].get(m)
                if v_ is None:
                    continue
                o.append(f"| {m} | {mstr(b_['om'])} | {mstr(v_['om'])} | {b_['stop'][0]} · {b_['stop'][1]:+.0f} → {v_['stop'][0]} · {v_['stop'][1]:+.0f} | "
                         f"{b_['small'][0]} · {b_['small'][1]:+.0f} → {v_['small'][0]} · {v_['small'][1]:+.0f} | {v_['tot'] - b_['tot']:+.1f} |\n")
open(f"{OUT}/band.md", "w").write("".join(o))
print("ok")
