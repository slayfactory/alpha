#!/usr/bin/env python3
"""TK-879 gate of the flag columns (before any P&L is read): ra4 / s0004 / ret15x of the engine candidate tables (`ftab_<w>.csv`) against the static set of step 1 (features.csv of TK-874, ret15 and signal hour).

  python3 gate_x.py <batch root> <features.csv>          (srv; venv python with pandas)

Match = (sym, abs signal ms), abs = T0 of the window + sig_ms. Prints matched rows, max |ret15x - ret15| on the traded rows with src = tick, the ra4 = 1 and s0004 = 1 sets against the static ones (ret15 <= -4; hour GMT+4 in 0..3), every difference named.
"""
import datetime as dt
import sys

import numpy as np
import pandas as pd

T0 = {"m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12", "wa": "2026-06-17", "wb": "2026-07-25", "wc": "2026-09-01", "n1": "2026-10-25", "fwd": "2026-11-05"}
HOUR = 3_600_000


def main(root, feat):
    rows = []
    for w, d in T0.items():
        try:
            f = pd.read_csv(f"{root}/ftab_{w}.csv")
        except FileNotFoundError:
            continue
        f["abs"] = int(dt.datetime.strptime(d, "%Y-%m-%d").replace(tzinfo=dt.timezone.utc).timestamp() * 1000) + f["sig_ms"]
        f["w"] = w
        rows.append(f)
    ft = pd.concat(rows).drop_duplicates(["sym", "abs"])
    e = pd.read_csv(feat)
    e["hr4"] = ((e["sig"] + 4 * HOUR) // HOUR) % 24
    m = e.merge(ft[["sym", "abs", "w", "ret15x", "ra4", "s0004"]], left_on=["sym", "sig"], right_on=["sym", "abs"], how="left")
    got = m["w"].notna()
    print(f"traded {len(e)}, matched {int(got.sum())}, unmatched {int((~got).sum())}")
    tk = m[got & (m["src"] == "tick") & m["ret15"].notna() & m["ret15x"].notna()]
    print(f"ret15: tick rows compared {len(tk)}, max |ret15x - ret15| {(tk['ret15x'] - tk['ret15']).abs().max():.3e}")
    for name, mine, ref in (("ra4", m["ra4"], m["ret15"] <= -4), ("s0004", m["s0004"], m["hr4"] < 4)):
        a = set(m.index[got & (mine == 1)])
        b = set(m.index[ref.fillna(False)])
        print(f"{name}: table set {len(a)} of traded, static set {len(b)}, only table {sorted(a - b)}, only static {sorted(b - a)}")
        for i in sorted(a ^ b):
            r = m.loc[i]
            print(f"    i {int(r['i'])} {r['sym']} src {r['src']} ret15 {r['ret15']:.4f} / x {r['ret15x']} hr4 {int(r['hr4'])} period {r['period']}")
    print("candidates in tables:", len(ft), "ra4 = 1:", int((ft["ra4"] == 1).sum()), "s0004 = 1:", int((ft["s0004"] == 1).sum()), "ra4 empty:", int(ft["ra4"].isna().sum()))


if __name__ == "__main__":
    main(*sys.argv[1:3])
