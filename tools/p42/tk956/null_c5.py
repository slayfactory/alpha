#!/usr/bin/env python3
"""TK-956 amendment 5/6 (PS-1274 §2 + critic review 6 FIX 3, В-267): the C5 null cells — engine cells on K0z (c0z), each skipping a
same-count random selection of the month's K0z candidates (`cand.csv`, every candidate the signal-mode run produced).

Actions and counts per month (month = the candidate's `day`, test months 2025-09 … only; earlier candidates are never drawn):
  n623_<d>  count = the model's P(minus) q_lev flags of the month (xk0all.csv cell 23 = engine xk623)
  n613_<d>  count = the model's P(stop)  q_lev flags of the month (xk0all.csv cell 13 = engine xk613)
  nlev_<d>  count = the levers' removed trades of the month = c0z traded keys (x0all) absent from the c5n traded keys (x3), same window
400 draws per action (rng 1274, months in sorted order). Skip = `xk` at the signal (t_ms = sig_ms), as xk0all.

  python3 null_c5.py <cand.csv> <xk0all.csv> <x0all root> <x3 root> <windows.sh> <out dir> [draws=400]
  → <out>/cells.txt, <out>/xe.csv, <out>/counts.json  (engine: run_x0.sh <out>; gate c0z == TK-957)
"""
import csv
import datetime as dt
import json
import os
import subprocess
import sys

import numpy as np

C0Z = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0 t24=0 fw=30 fx=240 nc24=0 s=2.5"  # = build_x.py C0Z
FIRST = "2025-09"
ACTIONS = (("n623", 23, 10000), ("n613", 13, 20000), ("nlev", None, 30000))


def wt0(path):
    o = subprocess.run(["bash", "-c", f'. {path}; for w in "${{!P42_WT0[@]}}"; do echo "$w ${{P42_WT0[$w]}}"; done'],
                       capture_output=True, text=True, check=True).stdout
    return {w: int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
            for w, d in (l.split() for l in o.splitlines())}


def keys(p):
    return {(r["sym"], int(r["sig_ms"])) for r in csv.DictReader(open(p))}


def month(ms):
    return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).strftime("%Y-%m")


def main(cand, xk0all, x0all, x3, winsh, out, draws=400):
    cr = [r for r in csv.DictReader(open(cand))]
    day = {(r["sym"], int(r["sig_abs"])): r["day"][:7] for r in cr}
    pool = {}
    for (s, t), mo in sorted(day.items()):
        if mo >= FIRST:
            pool.setdefault(mo, []).append((s, t))
    counts = {}
    for name, cell, _ in ACTIONS[:2]:
        c = {}
        for r in csv.DictReader(open(xk0all)):
            if int(r["cell"]) == cell:
                mo = day[(r["sym"], int(r["sig_ms"]))]
                if mo >= FIRST:
                    c[mo] = c.get(mo, 0) + 1
        counts[name] = c
    t0, lev = wt0(winsh), {}
    for sub in ("y25", "y26"):
        for w in sorted(os.listdir(f"{x0all}/{sub}")):
            if not os.path.isdir(f"{x0all}/{sub}/{w}"):
                continue
            z = keys(f"{x0all}/{sub}/{w}/c0z/short-trades.csv")
            b = keys(f"{x3}/{sub}/{w}/c5n/short-trades.csv")
            for s, t in z - b:
                mo = month(t0[w] + t)
                if mo >= FIRST:
                    lev[mo] = lev.get(mo, 0) + 1
    counts["nlev"] = lev
    rng = np.random.default_rng(1274)
    os.makedirs(out, exist_ok=True)
    rows, cells = [], [("c0z", C0Z)]
    for name, _, base in ACTIONS:
        for d in range(draws):
            xk = base + d
            cells.append((f"{name}_{d:03d}", f"{C0Z} xk={xk}"))
            for mo in sorted(counts[name]):
                p = pool.get(mo, [])
                k = min(counts[name][mo], len(p))
                for i in sorted(rng.choice(len(p), k, replace=False)):
                    rows.append((xk, p[i][0], p[i][1], p[i][1]))
    with open(f"{out}/cells.txt", "w") as f:
        for n, c in cells:
            f.write(f"{n} {c}\n")
    with open(f"{out}/xe.csv", "w") as f:
        f.write("cell,sym,sig_ms,t_ms\n")
        for r in rows:
            f.write("%d,%s,%d,%d\n" % r)
    json.dump(dict(counts=counts, pool={m: len(v) for m, v in sorted(pool.items())}, draws=draws, rng=1274), open(f"{out}/counts.json", "w"), indent=1)
    for name in counts:
        print(name, sum(counts[name].values()), dict(sorted(counts[name].items())))
    print("cells", len(cells), "xe rows", len(rows))


if __name__ == "__main__":
    main(*sys.argv[1:7], *(int(a) for a in sys.argv[7:8]))
