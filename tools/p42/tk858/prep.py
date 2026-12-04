#!/usr/bin/env python3
"""TK-858 prep (srv): the 431 trades of «Сделки» · «База (бот)» (TK-856 index.json) joined with their order logs
(/data/tk856/hist/<w>/f190, fwd/w-D/f190 short-orders.csv) and the Binance aggTrades tape around each trade.

  python3 prep.py  -> /data/p42-tk858/prep/trades.json, /data/p42-tk858/prep/<i>.npz

Per trade npz: tick path entry1 .. last exit (t ms abs, p e8) and 1m bars [entry - 6 h, exit + 24 h] (minute, o, h, l, c in e8; minute = t // 60000).
Times are absolute ms (orders ms + T0 of the window). Nothing is computed here; rules and money live in model.py.
"""
import csv
import datetime as dt
import json
import os
import sys
from concurrent.futures import ProcessPoolExecutor

import numpy as np

sys.path.insert(0, "/data/p42-tk816/code")
import tape as TP  # noqa: E402

TP.ZIP_DIRS = TP.ZIP_DIRS + ["/data/p42-tk803/w-2026-12-02/n2/tree/aggtrades"]
OUT = "/data/p42-tk858/prep"
IDX = "/data/pages/ml/data/trades-base/index.json"
T0 = {"m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12",
      "wa": "2026-06-17", "wb": "2026-07-25", "wc": "2026-09-01", "n1": "2026-10-25"}
RUNS = [(f"/data/tk856/hist/{w}/f190", t) for w, t in T0.items()] + [("/data/tk856/fwd/w-2026-12-02/f190", "2026-11-05")]
PRE, POST = 6 * 3_600_000, 24 * 3_600_000


def ms(day):
    return int(dt.datetime.fromisoformat(day).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def orders():
    """(sym, abs e1 fill ms) -> list of fills [ms, role, type, lot, px_e8, size_u] + level px from setup."""
    res = {}
    for d, t0 in RUNS:
        z = ms(t0)
        groups = {}
        for r in csv.DictReader(open(f"{d}/short-orders.csv")):
            groups.setdefault((r["sym"], r["level"], r["sig_ms"]), []).append(r)
        for (sym, lvl, sig), rows in groups.items():
            fills = [[int(r["ms"]) + z, r["role"], r["type"], int(r["lot"]), int(r["px_e8"]), int(r["size_u"])] for r in rows if r["event"] == "fill"]
            e1 = [f for f in fills if f[1] == "e1"]
            if not e1:
                continue
            res[(sym, e1[0][0])] = {"sig": int(sig) + z, "fills": fills}
    return res


def bars(t, p):
    m = t // 60_000
    u, i0 = np.unique(m, return_index=True)
    i1 = np.r_[i0[1:], len(m)]
    h = np.maximum.reduceat(p, i0)
    lo = np.minimum.reduceat(p, i0)
    return np.stack([u, p[i0], h, lo, p[i1 - 1]], 1).astype(np.int64)


def one(job):
    i, sym, a, b = job
    tp = TP.Tape(sym, keep=4)
    t, p, _, _ = tp.span(a - PRE, b + POST)
    if len(t) == 0:
        return i, 0
    k0, k1 = np.searchsorted(t, a, "left"), np.searchsorted(t, b, "right")
    np.savez_compressed(f"{OUT}/{i}.npz", t=t[k0:k1], p=p[k0:k1], bars=bars(t, p))
    return i, int(k1 - k0)


def main():
    os.makedirs(OUT, exist_ok=True)
    idx = json.load(open(IDX))
    cols = idx["cols"]
    od = orders()
    trades, jobs, miss = [], [], 0
    for row in idx["trades"]:
        r = dict(zip(cols, row))
        o = od.get((r["sym"], r["entry_ms"]))
        if o is None:
            miss += 1
            continue
        last = max(f[0] for f in o["fills"])
        r.update(sig=o["sig"], fills=o["fills"], last_ms=last)
        trades.append(r)
        jobs.append((r["i"], r["sym"], r["entry_ms"], last))
    print("trades", len(trades), "unmatched", miss, flush=True)
    n = {}
    with ProcessPoolExecutor(6) as ex:
        for i, k in ex.map(one, jobs, chunksize=4):
            n[i] = k
    for r in trades:
        r["ticks"] = n[r["i"]]
    json.dump(trades, open(f"{OUT}/trades.json", "w"))
    print("no ticks", sum(1 for v in n.values() if v == 0), "ticks", sum(n.values()), flush=True)


if __name__ == "__main__":
    main()
