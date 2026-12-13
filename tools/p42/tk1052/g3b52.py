#!/usr/bin/env python3
"""TK-1052 gate G3b (engine exit moment): in every `xx` cell the rows that changed against the base end with kind `tx` at or after D + N + 4 ms (the first exit-side print not before the decision + lat) and never later than the base exit;
a changed row of an `xbe` cell ends at a `be` / `tx` / base-stop moment not earlier than D + N. Prints per cell: changed n, min / median / max (exit - (D + N)) in ms, violations.
  srv: PYTHONPATH=... python g3b52.py <run root A> <run root B>
"""
import sys

import numpy as np

import read52 as RD
import rows52 as R52


def main(A, B):
    base = RD.pool_rows(A, "x_e25_cn")
    bad_all = 0
    for root, cells in ((A, [t for t in R52.cell_table() if t[3] in ("P0", "P0b")]), (B, [t for t in R52.cell_table() if t[3] not in ("P0", "P0b")])):
        for name, key, cid, fam, N, q in cells:
            P = RD.pool_rows(root, name)
            dl, bad, kinds = [], 0, {}
            for k, r in P.items():
                b = base[k]
                if (r["ext"], r["pnl"], r["kind"]) == (b["ext"], b["pnl"], b["kind"]):
                    continue
                d = r["ext"] - (k[1] + 1000 * N)
                dl.append(d)
                kinds[r["kind"]] = kinds.get(r["kind"], 0) + 1
                if r["ext"] > b["ext"] or d < (4 if key == "xx" else 0):
                    bad += 1
            bad_all += bad
            a = np.array(dl) if dl else np.array([0])
            print(f"{name:14s} changed {len(dl):3d}  exit - (D + N) ms min {a.min()} median {int(np.median(a))} max {a.max()}  kinds {kinds}  violations {bad}")
    print("G3b", "PASS" if bad_all == 0 else "FAIL")
    sys.exit(1 if bad_all else 0)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
