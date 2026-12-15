#!/usr/bin/env python3
"""TK-1107 Wave 1A (critic item 10): ST-C1 first-bar-close count on the touched trades — the close of the first bar after the entry, above / below the broken level L, with the price-alone twin.
Stored rows (K0N stage-1 `x_e25_cn`, 615 first-come on 01.08.2025–13.11.2026; the 24 trades of the 27 unseen days as the 17th bucket, seen, used up) + the tick store (bar closes), read only, no engine.
Bar = 5 / 30 / 60 min aligned at the epoch; the first close = the next multiple of the bar length after the entry; a trade is touched when the engine exit is later than that close.
The cover (the rule's act) = market buy at the first print >= close + 4 ms; its money relative to the engine's own exit is f * (g_cover - g_exit) with g = short return % of the fill price at that print
and f = pp per % of price move of the trade (the median gross / g_exit of the trades of the same lot count; a model, labelled so).
  srv: PYTHONPATH=$PP /data/tk592/venv/bin/python w1a_c1.py <out dir>   (jobs 4)
"""
import json
import multiprocessing as mp
import os
import sys

import numpy as np

import common45 as K
import ev_tape as T
import lib as L
import w1a_common as C

ROOT1 = "/data/tk1036/batch1/run"
MIX = "/data/tk1036/unseen/mix"
BARS = (5, 30, 60)
LAT = K.LAT
MIN = K.MIN
DEPTH = (0, 25, 50, 100, 200)        # bps below the level L at the close: the rule covers when the close is above L - depth


def one(r):
    a, e, x = r["ent"], r["ent_px"], r["ext"]
    out = dict(k=(r["w"], r["sym"], r["level"], r["sig"]), mo=r["mo"], day=r["day"], cl=C.cl_of(r["kind"], r["pnl"]), pnl=r["pnl"], gross=r["gross"], ent=a, ext=x, u=int(r.get("u", 0)))
    tt, pp, _v, _b, _o = K.STORES[r["per"]].span(r["sym"], a, x + 120_000)
    if len(tt) == 0:
        out["none"] = True
        return out
    j = min(int(np.searchsorted(tt, x, "left")), len(tt) - 1)
    out["gx"] = 100.0 * (1 - pp[j] / e)
    out["L"] = r["level_e8"]
    out["e"] = int(e)
    B = {}
    for b in BARS:
        step = b * MIN
        tc = (a // step + 1) * step
        if x <= tc:
            B[b] = None
            continue
        i = int(np.searchsorted(tt, tc, "left")) - 1                 # the last print before the close
        c = int(pp[max(i, 0)])
        jn = min(int(np.searchsorted(tt, tc + LAT, "left")), len(tt) - 1)
        B[b] = [tc, c, 100.0 * (1 - pp[jn] / e), int(pp[jn])]
    out["B"] = B
    return out


def init(lastms):
    T.LAST_MS = lastms


def main(outd):
    T.WINDOWS["fwd"] = ("2026-11-05", "2026-11-25", "2026-12-10")
    T.FWD_FORCED_AFTER = "2026-11-24"
    os.makedirs(outd, exist_ok=True)
    seen = [r for r in L.rows(ROOT1, C.BASE) if r["fc"]]
    for r in seen:
        r["per"] = r["period"]
    un = C.unseen_rows()
    for r in un:
        r["per"] = r["period"]
        r["u"] = 1
    lastms = T.LAST_MS
    T.LAST_MS = T.ms_of("2026-12-11")
    lots = C.lot2_flags(C.ROOT55, C.BASE)
    lots.update(C.lot2_flags(MIX, C.BASE, windows=("n1", "fwd")))
    jobs = seen + un
    print("rows", len(seen), len(un), flush=True)
    with mp.Pool(4, initializer=init, initargs=(T.ms_of("2026-12-11"),)) as p:
        res = p.map(one, jobs, chunksize=4)
    for r, o in zip(jobs, res):
        o["lot2"] = lots.get(o["k"], -1)
    json.dump(res, open(f"{outd}/c1.json", "w"))
    print("written", len(res), "none", sum(1 for o in res if o.get("none")), flush=True)


if __name__ == "__main__":
    main(sys.argv[1])
