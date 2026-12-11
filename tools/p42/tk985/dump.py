#!/usr/bin/env python3
"""TK-985: dump the per-trade rows of the two base lines (stored TK-960 cells, no engine run) for the vessels study.

  nice -n 19 python3 dump.py <out_dir>        (srv /data/tk985; stdlib; reuses the TK-983 loader /data/tk983/slots_check.py)

Lines: K0N + e 0,25 = /data/tk960/b2 x_e25_cn; K5N + e 0,25 = /data/tk960/b3 k5n_e25 (binary alpha-tk903.ecd4e417).
Columns: the TK-983 row (pnl = engine net × 5 = $ on 2 500 $ max notional) + fc = kept by first-come one-position (TK-983 basis).
"""
import csv
import sys

sys.path.insert(0, "/data/tk983")
import slots_check as S  # noqa: E402

COLS = ["w", "sym", "ent", "ext", "day", "mo", "pnl", "cl", "kind", "gross", "fees", "fund", "notional", "lot2", "sdist", "nfill", "fc"]
out = sys.argv[1]
for name, root, cell in S.CELLS:
    rows, _, _ = S.load(root, cell)
    kept, _ = S.first_come(rows)
    ks = {id(r) for r in kept}
    with open(f"{out}/rows-{cell}.csv", "w", newline="") as fh:
        wr = csv.writer(fh)
        wr.writerow(COLS)
        for r in rows:
            r["fc"] = int(id(r) in ks)
            wr.writerow([r[c] for c in COLS])
    print(name, cell, len(rows), len(kept), round(sum(r["pnl"] for r in kept), 2))
