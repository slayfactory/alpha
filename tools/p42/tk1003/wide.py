#!/usr/bin/env python3
"""TK-1003 after the fact (NOT pre-registered): the H-371 lead as a pool — trade only coins whose 24 h range before the entry was >= 35,1 % (cut found on these data, TK-1001 critic) — against trading everything.
  /data/tk592/venv/bin/python -I wide.py rows.csv outdir"""
import os
import sys

sys.path.insert(1, os.path.dirname(os.path.abspath(__file__)))
from lib import *  # noqa: E402,F401,F403
from rules import *  # noqa: E402,F401,F403

R = load(sys.argv[1])
O = []
PER = (("2025", "2025-08-01", "2025-12-31"), ("2026", "2026-01-01", "2026-12-10"), ("14.11-10.12", "2026-11-14", "2026-12-10"))
O.append("# TK-1003 after the fact — H-371 as a pool: trade ONLY coins with a 24 h range >= 35,1 % (found on these data); the calm coins are skipped (rows without a range are kept)")
O.append("")
O.append("| cell | period | everything: trades · net · pp a month | wide only: trades · stops · small · wins · net · pp a month | Δ pp a month | calm trades skipped: n · stops cut % · Σ of non-stop removed |")
O.append("|---|---|---|---|---|---|")
for cell in CELLS:
    rows = [r for r in R if r["cell"] == cell]
    base = first_come(rows)
    excl = lambda r: r["rng24"] == r["rng24"] and r["rng24"] < 35.1
    kept, _ = apply_pool(rows, excl)
    for lab, lo, hi in PER:
        b, k = inp(base, lo, hi), inp(kept, lo, hi)
        xb, xk = lines(b), lines(k)
        ex = [r for r in b if excl(r)]
        exs = [r for r in ex if r["cl"] == "stop"]
        pb, pk = pp_month(xb["net"], lo, hi, cell), pp_month(xk["net"], lo, hi, cell)
        O.append(f"| {cell} | {lab} | {xb['n']} · {fc(xb['net'])} · {fc(pb)} | {xk['n']} · {xk['stop'][0]} · {fc(xk['stop'][1])} | {xk['small'][0]} · {fc(xk['small'][1])} | {xk['win'][0]} · {fc(xk['win'][1])} | {fc(xk['net'])} · {fc(pk)} | {fc(pk - pb)} | {len(ex)} · {fc(len(exs) / xb['stop'][0] * 100 if xb['stop'][0] else float('nan'), 0, False)} % · {fc(sum(r['pct'] for r in ex if r['cl'] != 'stop'))} |")
    m = key_metrics(kept, "2025-08-01", "2026-12-10", cell)
    mb = key_metrics(base, "2025-08-01", "2026-12-10", cell)
    O.append(f"| {cell} | whole window | everything: win rate {fc(mb['win_rate'], 1, False)} %, stops a month {fc(mb['stops_mo'], 2, False)}, worst month {fc(mb['worst'])}, months ≥ 3 % {mb['ge3']}, перехай {mb['rehigh']} d | wide only: win rate {fc(m['win_rate'], 1, False)} %, stops a month {fc(m['stops_mo'], 2, False)}, worst month {fc(m['worst'])}, months ≥ 3 % {m['ge3']}, перехай {m['rehigh']} d | | | |")
open(f"{sys.argv[2]}/wide.md", "w", encoding="utf-8").write("\n".join(O) + "\n")
print("\n".join(O))
