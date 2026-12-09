#!/usr/bin/env python3
"""TK-956 step 2 (amendments PS-1286 / PS-1288): the scored population = every owned K5N candidate of the c5n signal-mode run (`/data/tk956/cand5`,
reentry=2; owned window by entry day, months 2025-09 … as `null_c5.cands`) with its level px; and the per-candidate extraction windows
[signal − 90 min, signal] in whole hours, overlapping windows of one coin merged.

  python3 sigjobs.py <cand5 root> <windows.sh> <out dir>   → <out>/cands.csv (sym, sig_abs, L_e8, w, level, day, month), <out>/winjobs.csv (sym, day, h_from, h_to)
"""
import csv
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from extract import hname  # noqa: E402
from null_c5 import FIRST, WINS, cands, wt0  # noqa: E402

H = 3_600_000
PRE = 90 * 60_000


def main(cand5, winsh, out):
    t0 = wt0(winsh)
    c5 = {k: v for k, v in cands(cand5, "c5n", t0).items() if v[2][:7] >= FIRST}
    px = {}
    for w, _, _, _ in WINS:
        b = t0[w]
        for r in csv.DictReader(open(f"{cand5}/run/{w}/c5n/short-setup.csv")):
            if r["role"] == "level":
                px[(w, r["sym"], b + int(r["sig_ms"]))] = int(r["px_e8"])
    rows = []
    for (sym, sig), (w, lv, day) in sorted(c5.items(), key=lambda x: (x[0][1], x[0][0])):
        rows.append(dict(sym=sym, sig_abs=sig, L_e8=px[(w, sym, sig)], w=w, level=lv, day=day, month=day[:7]))
    os.makedirs(out, exist_ok=True)
    with open(f"{out}/cands.csv", "w", newline="") as f:
        wr = csv.DictWriter(f, list(rows[0]))
        wr.writeheader()
        wr.writerows(rows)
    spans = {}
    for r in rows:
        s = r["sig_abs"]
        spans.setdefault(r["sym"], []).append(((s - PRE) // H * H, s // H * H))
    jobs = []
    for sym, sp in spans.items():
        sp.sort()
        cur = list(sp[0])
        for a, b in sp[1:]:
            if a <= cur[1]:
                cur[1] = max(cur[1], b)
            else:
                jobs.append((sym, *cur))
                cur = [a, b]
        jobs.append((sym, *cur))
    with open(f"{out}/winjobs.csv", "w") as f:
        f.write("sym,day,h_from,h_to\n")
        for sym, a, b in sorted(jobs, key=lambda x: (x[1], x[0])):
            f.write(f"{sym},{hname(a)[0]},{a},{b}\n")
    hours = sum((b - a) // H + 1 for _, a, b in jobs)
    print(len(rows), "candidates,", len(jobs), "windows,", hours, "hours (a coin-day = 25 hours)")


if __name__ == "__main__":
    main(*sys.argv[1:4])
