#!/usr/bin/env python3
"""TK-882 part A (static): per base trade the time from the entry to the first trade at or below the level L (tick store), and the price marks at T = 2 / 5 / 10 / 20 min.

  python3 static_touch.py <batch root with hist/<w>/c0> <out.csv>        (srv; venv python with numpy / numba / pyarrow; imports cells_report.py of TK-863 and tape.py of TK-816)

Rows = the K0 trades of the page run (`C.load_cell("c0")`, 436 + forward). L = `short-setup.csv` row role=level, entry price = `short-trades.csv` entry_px_e8, short: the level is touched by the first
print with price <= L at or after the entry fill. touch_min is NaN when no print reached L before the trade's exit. Marks: the last print at or before entry + T (NaN when the trade is closed by then).
"""
import csv
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = sys.argv[1]
OUT = sys.argv[2]
sys.argv = [sys.argv[0], ROOT]
sys.path.insert(0, os.path.join(HERE, "..", "tk863"))
sys.path.insert(0, "/data/p42-tk816/code")
import cells_report as C  # noqa: E402
from tape import Tape  # noqa: E402

T = C.T
MARKS = (2, 5, 10, 20)
BASE = {w: T.ms(t0) for w, t0, *_ in T.WIN}
BASE["fwd"] = T.ms(T.FWD_T0)


def extra(w):
    run = f"{ROOT}/{'fwd' if w == 'fwd' else 'hist/' + w}/c0"
    lvl, epx = {}, {}
    for r in csv.DictReader(open(f"{run}/short-setup.csv")):
        if r["role"] == "level":
            lvl.setdefault((r["sym"], int(r["sig_ms"])), int(r["px_e8"]))
    for r in csv.DictReader(open(f"{run}/short-trades.csv")):
        epx[(r["sym"], int(r["sig_ms"]))] = int(r["entry_px_e8"])
    return lvl, epx


def main():
    rows = C.load_cell("c0")
    ex = {w: extra(w) for w in BASE}
    tapes = {}
    out = []
    for r in sorted(rows, key=lambda r: (r["sym"], r["ent"])):
        w, sym, sig = r["key"][0], r["sym"], r["sig"]
        lvl, epx = ex[w]
        L, e = lvl.get((sym, sig)), epx.get((sym, sig))
        if L is None or e is None:
            out.append(dict(w=w, sym=sym, sig=sig, ent=r["ent"], ext=r["ext"], kind=r["kind"], usd=r["pnl"], day=r["day"], half=r["half"], L=np.nan, entry_px=np.nan, touch_min=np.nan, nprints=0,
                            **{f"px{m}": np.nan for m in MARKS}))
            continue
        tp = tapes.setdefault(sym, Tape(sym, keep=2))
        ts, ps, _, _ = tp.span(r["ent"], r["ext"] + 1)
        hit = np.flatnonzero(ps <= L)
        tm = (ts[hit[0]] - r["ent"]) / 60000 if len(hit) else np.nan
        d = dict(w=w, sym=sym, sig=sig, ent=r["ent"], ext=r["ext"], kind=r["kind"], usd=r["pnl"], day=r["day"], half=r["half"], L=L / 1e8, entry_px=e / 1e8, touch_min=tm, nprints=len(ts))
        for m in MARKS:
            if r["ext"] > r["ent"] + m * 60000 and len(ts):
                k = np.searchsorted(ts, r["ent"] + m * 60000, "right") - 1
                d[f"px{m}"] = ps[k] / 1e8 if k >= 0 else np.nan
            else:
                d[f"px{m}"] = np.nan
        out.append(d)
    with open(OUT, "w", newline="") as f:
        wr = csv.DictWriter(f, fieldnames=list(out[0]))
        wr.writeheader()
        wr.writerows(out)
    print(f"rows {len(out)}, with L {sum(1 for d in out if d['L'] == d['L'])}, touched {sum(1 for d in out if d['touch_min'] == d['touch_min'])}")


if __name__ == "__main__":
    main()
