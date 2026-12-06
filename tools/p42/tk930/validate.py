#!/usr/bin/env python3
"""TK-930: how complete is a «warm» book (replay of diffs without a snapshot) — measured against the provider's hour-start checkpoints.

  python3 validate.py <events.csv> <rawdir> <out.csv> [n=30] [jobs=6]

Sample (fixed before any outcome is read): trade events with day >= 2026-09-15 (hour-start checkpoints exist there), sorted by t_ms,
every k-th to n. For each: hour H = the hour after the event (its start checkpoint = the truth), files H-3 .. H.
  exact — replay from the checkpoint of H-1 through H-1's updates, compare with H's checkpoint (tests the replay itself).
  warm W — empty book, replay the updates from H − W (W = 15, 30, 60, 120, 180 min) to H, compare with H's checkpoint.
Compare within 1 % of the truth mid, per side: $ captured (warm $ / truth $, levels present in both counted at the warm qty), truth $ on
levels missing in warm, 5-tick windows (sliding by 1 tick from the best price) where warm < 0,8 × truth — all windows and «wall» windows
(truth window >= 2 × the median window of that side within 1 %).
"""
import csv
import os
import sys
from concurrent.futures import ThreadPoolExecutor
from multiprocessing import Pool

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import chft  # noqa: E402
import l2  # noqa: E402
import datetime as dt  # noqa: E402

H = 3_600_000
WS = [15, 30, 60, 120, 180]


def hour_of(t):
    x = dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc)
    return x.date().isoformat(), x.hour


def path(raw, s, t):
    d, h = hour_of(t)
    return f"{raw}/{s}/{d}-{h:02d}-orderbook.pq"


def get(raw, s, t):
    p = path(raw, s, t)
    if os.path.exists(p):
        return "ok"
    os.makedirs(os.path.dirname(p), exist_ok=True)
    d, h = hour_of(t)
    return chft.fetch(s, d, h, "orderbook", p)[0]


def truth_book(d):
    """the first snapshot copy of a loaded hour -> (bids dict, asks dict) or None."""
    if not d["snap"][0]:
        return None
    u0 = d["u"][0]
    m = d["snap"] & (d["u"] == u0)
    m[np.argmin(m):] = False  # the first contiguous copy only
    b = {p: q for p, q, s in zip(d["px"][m].tolist(), d["qty"][m].tolist(), d["bid"][m].tolist()) if s and q > 0}
    a = {p: q for p, q, s in zip(d["px"][m].tolist(), d["qty"][m].tolist(), d["bid"][m].tolist()) if not s and q > 0}
    return b, a


def tick_of(prices):
    p = np.unique(np.round(np.array(prices), 10))
    df = np.diff(p)
    return float(df[df > 0].min()) if len(df) else None


def compare(tb, ta, wb, wa):
    bb, ba = max(tb), min(ta)
    mid = (bb + ba) / 2
    tick = tick_of(list(tb)[:2000] + list(ta)[:2000])
    out = {}
    for name, T, W, sgn in (("bid", tb, wb, -1), ("ask", ta, wa, 1)):
        best = bb if sgn < 0 else ba
        lim = mid * (1 + sgn * 0.01)
        n = int(round(abs(lim - best) / tick)) + 1
        grid = np.round(best + sgn * tick * np.arange(n), 10)
        tq = np.array([T.get(p, 0.0) for p in np.round(np.array(list(T)), 10)])
        tmap = dict(zip(np.round(np.array(list(T)), 10).tolist(), tq.tolist()))
        wmap = {round(p, 10): q for p, q in W.items()}
        tv = np.array([tmap.get(p, 0.0) * p for p in grid.tolist()])
        wv = np.array([wmap.get(p, 0.0) * p for p in grid.tolist()])
        miss = np.array([(p in tmap) and (p not in wmap) for p in grid.tolist()])
        k = 5
        tw = np.convolve(tv, np.ones(k), "valid")
        ww = np.convolve(wv, np.ones(k), "valid")
        ok = tw > 0
        med = np.median(tw[ok]) if ok.any() else 0
        wall = tw >= 2 * med
        bad = ww < 0.8 * tw
        out[name] = dict(truth=tv.sum(), cap=wv.sum() / tv.sum() if tv.sum() else np.nan, miss_usd=tv[miss].sum(),
                         bad_win=(bad & ok).sum() / max(ok.sum(), 1), bad_wall=(bad & wall).sum() / max(wall.sum(), 1), n_wall=int(wall.sum()), n_lv=n,
                         mism=int(sum(1 for p in grid.tolist() if p in tmap and p in wmap and abs(tmap[p] - wmap[p]) > 1e-9)))
    return out


def one(arg):
    s, t_ev, raw = arg
    h0 = (t_ev // H + 1) * H  # the hour after the event: its start checkpoint is the truth
    hs = [h0 - 3 * H, h0 - 2 * H, h0 - H, h0]
    st = [get(raw, s, x) for x in hs]
    if any(x != "ok" for x in st):
        return [dict(sym=s, t=t_ev, status="missing " + ",".join(st))]
    ds = [l2.load(path(raw, s, x)) for x in hs]
    tr = truth_book(ds[3])
    if tr is None:
        return [dict(sym=s, t=t_ev, status="no checkpoint at H")]
    rows = []
    # exact: from H-1's checkpoint
    if ds[2]["snap"][0]:
        bk = l2.Book()
        bk.run(dict(ds[2]))
        c = compare(*tr, bk.b, bk.a)
        rows.append(dict(sym=s, t=t_ev, status="ok", mode="exact", gaps=len(bk.gaps), **{f"{sd}_{k}": v for sd in c for k, v in c[sd].items()}))
    for W in WS:
        start = h0 - W * 60_000
        bk = l2.Book()
        for dd in ds[:3]:
            d = {k: v for k, v in dd.items() if k != "_i"}
            m = (d["t"] >= start) & ~d["snap"]
            d = {k: v[m] for k, v in d.items()}
            bk.run(d)
        c = compare(*tr, bk.b, bk.a)
        rows.append(dict(sym=s, t=t_ev, status="ok", mode=f"warm{W}", gaps=len(bk.gaps), **{f"{sd}_{k}": v for sd in c for k, v in c[sd].items()}))
    return rows


def main(evs, raw, out, n=30, jobs=6):
    ev = [r for r in csv.DictReader(open(evs)) if r["ev"] == "trade" and r["day"] >= "2026-09-15"]
    ev.sort(key=lambda r: int(r["t_ms"]))
    step = max(1, len(ev) // n)
    pick = ev[::step][:n]
    with ThreadPoolExecutor(8) as ex:  # downloads
        list(ex.map(lambda r: [get(raw, r["sym"], x) for x in [((int(r["t_ms"]) // H + 1) * H) - k * H for k in range(4)]], pick))
    with Pool(jobs) as p:
        res = [x for rr in p.map(one, [(r["sym"], int(r["t_ms"]), raw) for r in pick]) for x in rr]
    keys = []
    for r in res:
        keys += [k for k in r if k not in keys]
    with open(out, "w", newline="") as f:
        w = csv.DictWriter(f, keys)
        w.writeheader()
        w.writerows(res)
    print(f"{len(pick)} events, {len(res)} rows -> {out}")


if __name__ == "__main__":
    a = sys.argv
    main(a[1], a[2], a[3], int(a[4]) if len(a) > 4 else 30, int(a[5]) if len(a) > 5 else 6)
