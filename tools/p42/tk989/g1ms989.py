#!/usr/bin/env python3
"""TK-989 round 3 item 1: G1 with the ms rule of OUR engine code. For every leg of legs.csv (S = 500): the same-side prints AT ms A on the public tape:
first print of ms A (entry rule: src/breakout/tick/entry.rs old_entry — the first same-side trade with ms >= signal + lat_ms, the fill stamp A is its ms),
last print <= A (exit rule: src/breakout/tick/sim.rs xp = 1 — `last_x`, the last exit-side trade with time <= the order's arrival `due` = A), and any print of ms A.
  python3 g1ms989.py <legsdir> <trades-p1.jsonl> <out.csv>"""
import csv
import json
import os
import sys

import numpy as np
import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
for d in (HERE, os.path.join(HERE, "..", "tk986")):
    sys.path.insert(0, d)
import ev_tape as ET  # noqa: E402

ET.LAST_MS = 4_000_000_000_000


def main(legsdir, src, out):
    legs = pd.read_csv(f"{legsdir}/legs.csv")
    legs = legs[(legs["size"] == 500) & legs.cls.isin(["e1", "e2", "e12", "rt", "trail", "stop"])]
    trades = {}
    for ln in open(src):
        t = json.loads(ln)
        trades.setdefault((t["sym"], t["sig"]), t)
    stores = {"25": ET.Store(ET.ROOT25, ET.ROOT26), "26": ET.Store(ET.ROOT26, ET.ROOT25)}
    with open(out, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["sym", "sig", "ms", "cls", "kind", "p_e", "tick_e8", "n_at_A", "p_first_A", "p_last_A", "p_any_min", "p_any_max"])
        for (sym, sig), g in legs.groupby(["sym", "sig"]):
            t = trades[(sym, sig)]
            st = stores["25" if t["day"] < "2026-01-01" else "26"]
            tt, tp, tv, ttb, okd = st.span(sym, int(g.ms.min()) - 2000, int(g.ms.max()) + 2000)
            for r in g.itertuples():
                buy = r.kind == "buy"
                i0, i1 = int(np.searchsorted(tt, r.ms, "left")), int(np.searchsorted(tt, r.ms, "right"))
                m = (ttb[i0:i1] == buy)
                px = tp[i0:i1][m]
                j = int(np.searchsorted(tt, r.ms, "right"))
                last = np.flatnonzero(ttb[:j] == buy)
                w.writerow([sym, sig, r.ms, r.cls, r.kind, f"{r.p_e:.1f}", r.tick_e8, len(px), int(px[0]) if len(px) else "", int(tp[last[-1]]) if len(last) else "",
                            int(px.min()) if len(px) else "", int(px.max()) if len(px) else ""])


if __name__ == "__main__":
    main(*sys.argv[1:4])
