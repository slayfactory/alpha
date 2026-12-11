#!/usr/bin/env python3
"""TK-988: candidate wall episodes (pre-filter, a superset, no outcome) from the TK-956 `episodes.jsonl`.

  python3 cands.py <episodes.jsonl> <jobs csv> <out.npz>

Keeps the episodes of the TK-977 coin-days (jobs3000.csv, months 2025-09 … 2026-11) that were approached (first_zone not null) with a peak P ≥ 2 500 $
(the 12 500 $ rule of the prereg is applied later on the replayed book; the 2 500 $ rows feed the own-units count). Output columns as the jsonl fields.
"""
import json
import re
import sys

import numpy as np

WHY = {"cancel": 1, "through": 2, "out": 3, "eaten": 4, "open_end": 5, None: 0}
PRE = re.compile(r'"P": ([0-9.eE+-]+)')


def main(src, jobs, out):
    allow = {tuple(x.strip().split(",")) for x in list(open(jobs))[1:]}
    cols = {k: [] for k in ("sym", "day", "id", "ask", "c", "t0", "t_end", "why", "P", "P_open", "norm_open", "arr", "first_zone", "dirty", "dk_end")}
    n = kept = 0
    for line in open(src):
        n += 1
        if '"first_zone": null' in line:
            continue
        m = PRE.search(line)
        if not m or float(m.group(1)) < 2500.0:
            continue
        r = json.loads(line)
        k = (r["sym"], r["day"])
        if k not in allow or not ("2025-09" <= r["day"][:7] <= "2026-11"):
            continue
        kept += 1
        for key in cols:
            v = r.get(key)
            if key == "why":
                v = WHY[v]
            elif v is None:
                v = -1
            cols[key].append(v)
        if n % 2_000_000 == 0:
            print(n, kept, flush=True)
    np.savez(out, **{k: np.array(v) for k, v in cols.items()})
    print("done", n, kept, flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:4])
