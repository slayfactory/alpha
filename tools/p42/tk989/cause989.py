#!/usr/bin/env python3
"""TK-989 round 3 item 5: the cause of the replay error. For every anchored group with t >= A: the RAW stored capture at tb (no print removal) walked for N $ — raw top / VWAP and the
exhausted flag. Read together with anch.csv: dev(B top, last same-side print before t), share of b_exh, the B error with the removal step off.
  python3 cause989.py <legsdir> <bookdir> <out.csv>"""
import csv
import os
import sys

import numpy as np
import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk984"))
import sim984 as S  # noqa: E402


def main(legsdir, bookdir, out):
    a = pd.read_csv(f"{legsdir}/anch.csv")
    a = a[a.dt >= 0]
    with open(out, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["sym", "sig", "size", "ms", "t", "raw_vwap", "raw_top", "raw_exh", "raw_depth_usd"])
        for (sym, sig), g in a.groupby(["sym", "sig"]):
            z = np.load(f"{bookdir}/b/{sym}-{sig}.npz")
            capidx = {int(x): j for j, x in enumerate(z["cap_t"])}
            ob, oa = z["cap_off_b"], z["cap_off_a"]
            for r in g.itertuples():
                i = capidx[r.ms]
                if r.kind == "buy":
                    lv = list(zip(z["ap"][oa[i]:oa[i + 1]].tolist(), z["aq"][oa[i]:oa[i + 1]].tolist()))
                else:
                    lv = list(zip(z["bp"][ob[i]:ob[i + 1]].tolist(), z["bq"][ob[i]:ob[i + 1]].tolist()))
                if not lv:
                    continue
                _, vw, exh = S.walk_usd(lv, r.n_usd)
                w.writerow([sym, sig, r.size, r.ms, r.t, f"{vw:.2f}", lv[0][0], int(exh), f"{sum(p / S.PX * q / S.QX for p, q in lv):.0f}"])


if __name__ == "__main__":
    main(*sys.argv[1:4])
