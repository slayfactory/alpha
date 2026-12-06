#!/usr/bin/env python3
"""TK-930 probe: per hour of one coin-day — snapshot rows, update count, chain gaps inside the hour, chain link to the previous hour.
  python3 snap_probe.py <sym> <YYYY-MM-DD> <dir> [h,h,...]
"""
import os
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import chft  # noqa: E402

s, d, out = sys.argv[1], sys.argv[2], sys.argv[3]
HOURS = [int(x) for x in sys.argv[4].split(",")] if len(sys.argv) > 4 else list(range(24))
os.makedirs(out, exist_ok=True)


def one(h):
    p = f"{out}/{s}-{d}-{h:02d}.pq"
    st, n = ("ok", os.path.getsize(p)) if os.path.exists(p) else chft.fetch(s, d, h, "orderbook", p)
    if st != "ok":
        return h, st, None
    t = chft.read(p, ["event_type", "final_update_id", "prev_final_update_id", "last_update_id"]).to_pandas()
    sn = t[t.event_type == "snapshot"]
    u = t[t.event_type == "update"].drop_duplicates("final_update_id")
    g = int((u.prev_final_update_id.values[1:] != u.final_update_id.values[:-1]).sum())
    return h, st, dict(mb=round(n / 1e6, 2), snap_rows=len(sn), snap_ids=sorted(set(sn.final_update_id.dropna().astype(int))) [:3], upd=len(u), gaps_in=g,
                       first_pu=int(u.prev_final_update_id.iloc[0]) if len(u) else None, last_u=int(u.final_update_id.iloc[-1]) if len(u) else None)


with ThreadPoolExecutor(8) as ex:
    res = sorted(ex.map(one, HOURS))
prev = None
for h, st, x in res:
    link = "" if not x or prev is None else ("link ok" if x["first_pu"] == prev else "LINK GAP")
    print(s, d, h, st, "" if not x else f"mb {x['mb']} snap_rows {x['snap_rows']} upd {x['upd']} gaps_in {x['gaps_in']}", link)
    prev = x["last_u"] if x else None
