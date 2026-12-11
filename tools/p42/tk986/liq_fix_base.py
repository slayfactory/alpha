#!/usr/bin/env python3
"""TK-986 critic round 1 items 5 + 10: (a) pin the clock switch inside the hour file 2026-04-14_03; (b) cluster counts (chain / sliding definitions) per 20-min window around the 10.10.2025 cascade, raw vendor files of hours 20-22.

  python3 liq_fix_base.py <switch dir all> <dl_casc dir> <out json>      (srv, system python3)
"""
import json
import sys
import datetime as dt
import os

import numpy as np
import pyarrow.parquet as pq

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import vlib  # noqa: E402


def utc(y, mo, d, h, mi=0):
    return int(dt.datetime(y, mo, d, h, mi, tzinfo=dt.timezone.utc).timestamp() * 1000)


def detect(e):
    n = len(e)
    qual = np.zeros(n, bool)
    if n >= 3:
        qual[2:] = e[2:] - e[:-2] <= 60000
    sq = qual.copy(); sq[1:] &= ~qual[:-1]
    gap = np.diff(e); runid = np.concatenate([[0], np.cumsum(gap > 30000)])
    det = []
    seen = set()
    for k in np.flatnonzero(qual):
        if k >= 2 and runid[k] == runid[k - 2] and runid[k] not in seen:
            seen.add(runid[k]); det.append(int(e[k]))
    return np.array(det, np.int64), e[sq]


def main():
    sw, dl, out = sys.argv[1:4]
    res = {}
    t = pq.read_table(f"{sw}/2026-04-14_03.parquet", columns=["event_time", "trade_time"]).to_pydict()
    E = np.array(t["event_time"]); T = np.array(t["trade_time"]); d = E - T
    o = np.argsort(E); E, d = E[o], d[o]
    new = d > 900
    res["switch"] = dict(n=len(E), first_E_new=dt.datetime.fromtimestamp(E[new][0] / 1000, dt.timezone.utc).isoformat() if new.any() else None,
                         last_E_old=dt.datetime.fromtimestamp(E[~new][-1] / 1000, dt.timezone.utc).isoformat() if (~new).any() else None,
                         new_share_before_first_new=float(new[:np.flatnonzero(new)[0]].mean()) if new.any() else None,
                         old_after_first_new=int((~new[np.flatnonzero(new)[0]:]).sum()) if new.any() else None)
    wins = [("20:30-20:50", utc(2025, 10, 10, 20, 30), utc(2025, 10, 10, 20, 50)), ("20:50-21:10", utc(2025, 10, 10, 20, 50), utc(2025, 10, 10, 21, 10)),
            ("21:10-21:30", utc(2025, 10, 10, 21, 10), utc(2025, 10, 10, 21, 30)), ("21:30-21:50", utc(2025, 10, 10, 21, 30), utc(2025, 10, 10, 21, 50))]
    res["windows"] = {}
    for s in ("BTCUSDT", "ETHUSDT", "SOLUSDT", "DOGEUSDT", "ATOMUSDT"):
        L = vlib.load(dl, [("2025-10-10", h) for h in (20, 21, 22)], s, "liquidations")
        e = np.sort(L["event_time"])
        det, sl = detect(e)
        res["windows"][s] = {n: dict(prints=int(((e >= a) & (e < b)).sum()), chain_clusters=int(((det >= a) & (det < b)).sum()), sliding_starts=int(((sl >= a) & (sl < b)).sum())) for n, a, b in wins}
    json.dump(res, open(out, "w"), indent=1)
    print(json.dumps(res["switch"])); [print(s, v) for s, v in res["windows"].items()]


if __name__ == "__main__":
    main()
