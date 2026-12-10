#!/usr/bin/env python3
"""TK-985 Part 3 + arm 2: per-trade rows of every cell of the batch /data/tk985/p3 (amendment 6 windows), first-come flag as TK-983.

  nice -n 19 python3 dump3.py <run root> <cells file> <out_dir>      (srv; stdlib; reuses /data/tk983/slots_check.py)

Columns: the dump.py row (setups are matched across cells by coin and entry time ± 60 s).
"""
import csv
import sys

sys.path.insert(0, "/data/tk983")
import slots_check as S  # noqa: E402

WINS = {"y08", "y09", "y10", "y11", "y12"}
S.C.W25 = [w for w in S.C.W25 if w[0] in WINS]
COLS = ["w", "sym", "ent", "ext", "day", "mo", "pnl", "cl", "kind", "gross", "fees", "fund", "notional", "lot2", "sdist", "nfill", "fc"]
root, cells, out = sys.argv[1], sys.argv[2], sys.argv[3]
for line in open(cells):
    cell = line.split()[0]
    rows, _, _ = S.load(root, cell)
    kept, _ = S.first_come(rows)
    ks = {id(r) for r in kept}
    with open(f"{out}/rows-{cell}.csv", "w", newline="") as fh:
        wr = csv.writer(fh)
        wr.writerow(COLS)
        for r in rows:
            r["fc"] = int(id(r) in ks)
            wr.writerow([r[c] for c in COLS])
    print(cell, len(rows), len(kept), round(sum(r["pnl"] for r in kept), 2), flush=True)
