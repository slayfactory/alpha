#!/usr/bin/env python3
"""TK-956: the key-metric tables of the engine batch (run_x.sh) — every cell per year and month, owned entry days (causes.py windows).

  python3 analyze_x.py <x root> <out.json>

Money = engine net × 5 (500 $ margin, lev 5). Base ×size (the x2 reference, same exposure): base P&L × Σ fees(x2 cell) / Σ fees(base) per
year (fees ∝ traded notional). Metrics: outcome.metrics (перехай, WR, Sharpe, stops / minuses in a row, n·$ of stops, small minuses, wins, R:R).
"""
import csv
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk906"))
from causes import W25, W26, day_of, ms  # noqa: E402
from outcome import table  # noqa: E402


def load(root):
    by = {}
    for yr, wins, sub in (("2025", W25, "y25"), ("2026", [w for w in W26 if w[0] != "fwd"], "y26")):
        for w, t0, lo, hi in wins:
            d = f"{root}/{sub}/{w}"
            if not os.path.isdir(d):
                continue
            base = ms(t0)
            for cell in os.listdir(d):
                p = f"{d}/{cell}/short-trades.csv"
                if not os.path.exists(p):
                    continue
                for r in csv.DictReader(open(p)):
                    ent = base + int(r["entry_ms"])
                    if not (lo <= day_of(ent) <= hi):
                        continue
                    pnl = float(r["net"]) * 5
                    lab = "stop" if r["kind"] == "stop" else ("minus" if pnl <= 0 else "win")
                    by.setdefault(cell, []).append((ent, pnl, lab, float(r["fees"]) * 5))
    return by


def main(root, out):
    by = load(root)
    res = {c: table([t[:3] for t in v]) for c, v in by.items()}
    base = by.get("c5n", [])
    for c, v in by.items():
        if not c.startswith("x2"):
            continue
        for yr in ("2025", "2026"):
            fb = sum(t[3] for t in base if day_of(t[0])[:4] == yr)
            fx = sum(t[3] for t in v if day_of(t[0])[:4] == yr)
            k = fx / fb if fb else 1.0
            res[f"c5n×size[{c}]"] = res.get(f"c5n×size[{c}]", {})
            sub = table([(t[0], t[1] * k, t[2]) for t in base if day_of(t[0])[:4] == yr])
            res[f"c5n×size[{c}]"].update({kk: vv for kk, vv in sub.items() if kk.startswith(yr)})
            res[f"c5n×size[{c}]"][f"k{yr}"] = k
    json.dump(res, open(out, "w"), indent=1, default=float)
    for c in sorted(res):
        for yr in ("2025", "2026"):
            m = res[c].get(yr)
            if m:
                print(f"{c:22s} {yr} n {m['n']:4d} Σ {m['sum']:+8.1f} перехай {m['gap']:5.1f} WR {m['wr']:4.1f} Sh {m['sh']:5.2f} st× {m['stops_row']} "
                      f"−× {m['minus_row']} − {m['minus_n']} st {m['stops_n']}·{m['stops_usd']:+.0f} small {m['small_n']}·{m['small_usd']:+.0f} "
                      f"win {m['wins_n']}·{m['wins_usd']:+.0f} RR {m['rr']:.2f}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
