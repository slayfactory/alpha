#!/usr/bin/env python3
"""TK-973 critic 2 item 5: the book AT THE LEVEL for the limit entry of the 72-hour break with a 12-hour pause (H72p12).

  python3 bkl.py <ev3 dir> <raw dir> <out.csv> <SYM:k,...>     k filled H72p12 entries per coin from 28.06.2025 (CHFT era), seed 973

The limit entry rests on side d at the broken level `lim` (tick-rounded as in tk973.cmd_mm) and fills on the first print ≥ 1 tick
THROUGH it (t_f). The through-fill model is size-free; this measures what sits at the level price on our side of the book:
resting $ at `lim` at placement (+5 / +50 ms after the break print), the max over 1-s steps up to the fill, and just before t_f
(t_f − 1 ms) — the queue the through-print consumed. A size-Q order joins the queue; if Q ≫ that queue, the sellers (buyers for a
short) must bring Q more to trade through → the 1-tick-through fill is not guaranteed at that size. Also $ on our side within 5 bps
of the level just before t_f. Warm book (no snapshot in the hour files): every level touched in the replayed 1–2 h is present.
Flow (CHFT aggTrades, sizes): $ of aggressor prints INTO our side at the level or through it (long: sells at ≤ lim; short: buys at
≥ lim) from placement (+5 / +50 ms) to t_f + 1 s and t_f + 60 s. A size-Q order behind a queue q_ahead (resting $ at the level at
placement) fills min(1, max(0, flow − q_ahead) / Q) — FIFO, cancels ahead ignored (conservative), our own order's effect on the
path ignored (optimistic).
"""
import csv
import gc
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk932"))
import tk973 as K  # noqa: E402
from book import Replay  # noqa: E402

CHFT0 = 1751068800000 + 2 * 3_600_000      # 28.06.2025 00:00 UTC + 2 h (the previous hour must exist for the warm book)
STEP = 1000
FLOW_W = [1000, 60_000]


def hour_path(raw, sym, h, kind):
    import datetime as dt
    import chft
    x = dt.datetime.fromtimestamp(h / 1000, dt.timezone.utc)
    pth = f"{raw}/binance_futures-{sym}-{x.date().isoformat()}-{x.hour:02d}-{kind}.pq"
    st = "ok" if os.path.exists(pth) else chft.fetch(sym, x.date().isoformat(), x.hour, kind, pth)[0]
    return pth, st


def flow(raw, sym, d, lim, t0s, t1s):
    """$ of aggressor prints into side d at or through lim, for every (t0, t1) pair → list (None if a file is missing)."""
    import chft
    import pyarrow.compute as pc
    lo, hi = min(t0s), max(t1s)
    ts, px, qv, sell = [], [], [], []
    paths = []
    for h in range(lo // 3_600_000 * 3_600_000, hi + 1, 3_600_000):
        pth, st = hour_path(raw, sym, h, "aggTrades")
        if st != "ok":
            return None
        paths.append(pth)
        t = chft.read(pth, ["trade_time", "price", "quantity", "is_buyer_maker"])
        ts.append(t.column("trade_time").to_numpy())
        px.append(pc.cast(t.column("price"), "float64").to_numpy())
        qv.append(pc.cast(t.column("quantity"), "float64").to_numpy())
        sell.append(t.column("is_buyer_maker").to_numpy(zero_copy_only=False))
    for pth in paths:
        os.remove(pth)
    t, p, q, s_ = (np.concatenate(x) for x in (ts, px, qv, sell))
    eps = lim * 1e-9
    m = (s_ & (p <= lim + eps)) if d == 1 else (~s_ & (p >= lim - eps))
    usd = np.where(m, p * q, 0.0)
    return [float(usd[(t >= a) & (t <= b)].sum()) for a, b in zip(t0s, t1s)]


def at_level(bk, d, lim):
    side = bk.b if d == 1 else bk.a
    q = side.get(lim)
    if q is None:                               # float keys: match within a hair of the tick
        for p, qq in side.items():
            if abs(p - lim) <= lim * 1e-9:
                q = qq
                break
    return (q or 0.0) * lim


def near(bk, d, lim, bps=5):
    side = bk.b if d == 1 else bk.a
    lo, hi = (lim * (1 - bps / 1e4), lim * (1 + 1e-9)) if d == 1 else (lim * (1 - 1e-9), lim * (1 + bps / 1e4))
    return sum(p * q for p, q in side.items() if lo <= p <= hi)


def main(ev_dir, raw, out, spec):
    rng = np.random.default_rng(973)
    os.makedirs(raw, exist_ok=True)
    fo = open(out, "w", newline="")
    w = csv.writer(fo)
    w.writerow(["sym", "dir", "t_b", "t_f", "lim", "q_p5", "q_p50", "q_max", "q_pre_fill", "near5_pre_fill", "gaps"]
               + [f"flow_{dl}ms_{wn // 1000}s" for dl in (5, 50) for wn in FLOW_W])
    for item in spec.split(","):
        sym, k = item.split(":")
        z = np.load(f"{ev_dir}/{sym}.npz")
        mm = np.load(f"{ev_dir}/{sym}-mm.npz")
        di = list(mm["defs"]).index("H72p12")
        tick_rows = np.nonzero(z["has_tick"])[0]
        assert len(tick_rows) == len(mm["ev_t_b"]) and (z["ev_t_b"][tick_rows].astype(np.int64) == mm["ev_t_b"]).all()
        sel = np.nonzero((mm["ev_def"] == di) & (mm["filled"] == 1) & (mm["ev_t_b"] >= CHFT0))[0]
        pick = np.sort(rng.choice(sel, size=min(int(k), len(sel)), replace=False))
        print(sym, "eligible", len(sel), "picked", len(pick), flush=True)
        tk = K.Ticks(sym)
        for r in pick:
            i = tick_rows[r]
            t_b, d, thr = int(z["ev_t_b"][i]), int(z["ev_dir"][i]), int(z["ev_thr"][i])
            v = tk.span(t_b, t_b + K.RT_WAIT_MS + 1)
            if v is None or not len(v[0]):
                continue
            t, p, _, tick = v
            lim = (int(np.floor(thr / tick)) * tick) if d == 1 else (int(np.ceil(thr / tick)) * tick)
            j = np.searchsorted(t, t[0] + 5, "right")
            thru = (p[j:] <= lim - tick) if d == 1 else (p[j:] >= lim + tick)
            kk = np.nonzero(thru)[0]
            if not len(kk):
                continue
            t_f = int(t[j + int(kk[0])])
            limf = lim / 1e8
            rp = Replay("binance_futures", sym, raw, t_b)
            if t_f // 3_600_000 > t_b // 3_600_000:      # the fill falls in the next hour: add that hour to the replay
                import datetime as dt
                import chft
                h = t_f // 3_600_000 * 3_600_000
                x = dt.datetime.fromtimestamp(h / 1000, dt.timezone.utc)
                pth = f"{raw}/binance_futures-{sym}-{x.date().isoformat()}-{x.hour:02d}.pq"
                st = "ok" if os.path.exists(pth) else chft.fetch(sym, x.date().isoformat(), x.hour, "orderbook", pth)[0]
                rp.paths.append(pth)
                rp.status.append(st)
            if any(s != "ok" for s in rp.status):
                rp.cleanup()
                continue
            bk = rp.at(t_b + 5)
            q5 = at_level(bk, d, limf)
            bk = rp.at(t_b + 50)
            q50 = at_level(bk, d, limf)
            qmax = max(q5, q50)
            for ts in range(t_b + 50 + STEP, t_f - 1, STEP):
                qmax = max(qmax, at_level(rp.at(ts), d, limf))
            bk = rp.at(t_f - 1)
            qf = at_level(bk, d, limf)
            qmax = max(qmax, qf)
            fl = flow(raw, sym, d, limf, [t_b + dl for dl in (5, 50) for _ in FLOW_W], [t_f + wn for _ in (5, 50) for wn in FLOW_W])
            if fl is None:
                fl = [""] * 4
            w.writerow([sym, d, t_b, t_f, limf, round(q5), round(q50), round(qmax), round(qf), round(near(bk, d, limf)),
                        sum(1 for g in bk.gaps if g < t_f)] + [round(x) if x != "" else "" for x in fl])
            fo.flush()
            rp.cleanup()
            rp.data = None
            del rp
            gc.collect()
    fo.close()


if __name__ == "__main__":
    main(*sys.argv[1:5])
