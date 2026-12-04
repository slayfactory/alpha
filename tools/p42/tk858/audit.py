#!/usr/bin/env python3
"""TK-858 phase 1 audit (descriptive, srv): stops, and rt / winners with a big МПУ, on the 429 trades of the base В-254.

  python3 audit.py -> /data/p42-tk858/audit.csv, audit.md (needs model.json of model.py for the «structure stop would sit / hit» columns)

Per trade: МПУ / МПП from the tick store (lib858.path_ext; the page column read zero-filled zips), lot-1 MAE % of price (max p / e1 − 1 over entry .. last exit) and its minute, touch of the level (first trade p ≤ L), lot 2 filled,
after the exit (24 h): max % above the exit and whether the price later reached the level / the first take; structure stops (o1, o2, cw15, pv5)
as % above lot-1 entry and whether the model stop fired. Money lev 3, % of the 500 $ margin.
"""
import csv
import datetime as dt
import json
import sys

import numpy as np

sys.path.insert(0, "/data/p42-tk858/code")
import lib858 as L  # noqa: E402

OUT = "/data/p42-tk858"
GMT4 = dt.timedelta(hours=4)


def main():
    T = L.load()
    M = json.load(open(f"{OUT}/model.json"))
    rows = []
    for tr in T:
        k = np.argmax(tr.p)
        mae1 = (tr.p[k] / tr.e1 - 1) * 100
        tch = np.nonzero(tr.p <= tr.L)[0]
        tms = int(tr.t[tch[0]]) if len(tch) else None
        pre = tr.p[:tch[0]] if len(tch) else tr.p
        mae_pre = (pre.max() / tr.e1 - 1) * 100 if len(pre) else 0.0
        xm = tr.exit_ms // 60000
        hi24 = tr.H(xm + 1, xm + 1441)
        lo24 = tr.Lo(xm + 1, xm + 1441)
        hi_t, lo_t = L.path_ext(tr)
        row = dict(i=tr.i, sym=tr.sym, per=tr.per, entry=(dt.datetime.fromtimestamp(tr.entry_ms / 1000, dt.timezone.utc) + GMT4).strftime("%d.%m %H:%M"),
                   kind=tr.kind, usd=round(tr.pnl * 3, 2), pct=round(tr.pnl * 3 / 5, 1), mpu_page_pct=round(tr.mae * 3 / 5, 1), mpu_pct=round(lo_t * 3 / 5, 1), mpp_pct=round(hi_t * 3 / 5, 1), lots=len(tr.ent), dist_e1_L=round((tr.e1 / tr.L - 1) * 100, 2),
                   mae1=round(mae1, 2), mae1_min=round((tr.t[k] - tr.entry_ms) / 60000, 1), mae_pre=round(mae_pre, 2),
                   touch_min=round((tms - tr.entry_ms) / 60000, 1) if tms else None, hold_min=round((tr.exit_ms - tr.entry_ms) / 60000, 1),
                   up24=round((hi24 / tr.exit_px / 1e8 - 1) * 100, 2) if hi24 else None,
                   lvl24=int(lo24 is not None and lo24 <= tr.L))
        row["lo24_vs_L"] = round((lo24 / tr.L - 1) * 100, 2) if lo24 else None
        for r in ("o1_c5", "o2_c5x2", "cw15", "pv5", "touch_hi"):
            v = M[r][str(tr.i)]
            row[r] = f"{v[2]:.2f}{'*' if v[1] else ''}"
            row[r + "_usd"] = round(v[0] * 3, 2)
        rows.append(row)
    with open(f"{OUT}/audit.csv", "w", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=list(rows[0]))
        w.writeheader()
        w.writerows(rows)
    print("written", len(rows))


if __name__ == "__main__":
    main()
