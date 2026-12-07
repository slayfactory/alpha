#!/usr/bin/env python3
"""TK-953 critic: the add-on lot fill of a100c3 (x2q 0, first seller print after arrival) and a100c3q1 (TK-951 rule) vs the CHFT book replay fill
at the fire + 4 ms (TK-951 chft-fill.csv, TK-950 rule: min(best bid, last seller print ≤ 100 ms)) — bps (+ = engine sells higher = optimistic) and $ on a 1 250 $ lot."""
import csv, datetime as dt, sys
import numpy as np
T0 = {"y07": "2025-06-11", "y08": "2025-07-12", "y09": "2025-08-12", "y10": "2025-09-11", "y11": "2025-10-12", "y12": "2025-11-11",
      "m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12",
      "wa": "2026-06-17", "wb": "2026-07-25", "wc": "2026-09-01", "n1": "2026-10-25", "fwd": "2026-11-05"}
ms = lambda d: int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
root, join, chft = sys.argv[1:4]
J = list(csv.DictReader(open(join)))
P = {(r["sym"], int(r["t"])): r for r in J}
inm = lambda k, y: P[k]["day"][:4] == y and (y == "2026" or P[k]["day"][:7] >= "2025-08")
C = {(r["sym"], int(r["sig_ms"])): float(r["chft_fill"]) for r in csv.DictReader(open(chft)) if r["cell"] == "3" and r["chft_fill"]}
for v in (sys.argv[4].split(",") if len(sys.argv) > 4 else ("a100c3", "a100c3q1")):
    for y in ("2025", "2026"):
        d = []
        for w in T0:
            b0 = ms(T0[w])
            try:
                R = csv.DictReader(open(f"{root}/{'y25' if w.startswith('y') else 'y26'}/{w}/{v}/short-x2.csv"))
            except FileNotFoundError:
                continue
            for r in R:
                k = (r["sym"], b0 + int(r["sig_ms"]))
                if r["lot3"] != "1" or k not in P or P[k]["w"] != w or not inm(k, y) or k not in C:
                    continue
                pe = int(r["entry3_px_e8"]) / 1e8
                d.append(1e4 * (pe / C[k] - 1))
        d = np.array(d)
        print(f"{v} {y}: lots with a CHFT fill {len(d)} · engine − book bps median {np.median(d):+.2f} mean {d.mean():+.2f} p10 {np.percentile(d, 10):+.2f} p90 {np.percentile(d, 90):+.2f} · "
              f"Σ $ at 1 250 $ lot {1250 * d.sum() / 1e4:+.1f}")
