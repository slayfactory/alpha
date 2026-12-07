"""TK-934 shared pieces: engine trades + fills of the TK-918 run (c0 / cn / c5n and the H10 cells), window bars, CHD liquidations of TK-931.

Money = engine net × 5 (500 $ margin, lev 5, p = 3). A trade belongs to the window that owns its entry day (UTC), forward rows «forced» after 03.12 dropped
(the TK-918 stats.py convention). Window ms = ms from the window T0 (00:00 UTC of T0).
"""
import collections
import csv
import datetime as dt
import glob
import os
import sys

import numpy as np
import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
import bars42 as B  # noqa: E402

RUN = "/data/tk918/run"
LIQ = "/data/tk931"
USD = 5.0
H, MIN, DAY = 3_600_000, 60_000, 86_400_000
P26 = 1767225600000  # 2026-01-01 UTC
SLIP = 1e-4
FEE_T, FEE_M = 3.5e-4 * 0.9, 1.4e-4 * 0.9  # taker / maker, 10 % refund (п. 12)
W25 = [("y%02d" % m, t0, f"2025-{m:02d}-01", (dt.date(2025, m % 12 + 1, 1) - dt.timedelta(days=1) if m < 12 else dt.date(2025, 12, 31)).isoformat())
       for m, t0 in zip(range(1, 13), ["2024-12-12", "2025-01-12", "2025-02-09", "2025-03-12", "2025-04-11", "2025-05-12", "2025-06-11", "2025-07-12",
                                       "2025-08-12", "2025-09-11", "2025-10-12", "2025-11-11"])]
W26 = [("m01", "2025-12-12", "2026-01-01", "2026-01-31"), ("m02", "2026-01-12", "2026-02-01", "2026-02-28"), ("m03", "2026-02-09", "2026-03-01", "2026-03-31"),
       ("m04", "2026-03-12", "2026-04-01", "2026-04-30"), ("m05", "2026-04-11", "2026-05-01", "2026-05-31"), ("m06", "2026-05-12", "2026-06-01", "2026-06-30"),
       ("wa", "2026-06-17", "2026-07-01", "2026-08-25"), ("wb", "2026-07-25", "2026-08-26", "2026-09-24"), ("wc", "2026-09-01", "2026-09-25", "2026-11-13"),
       ("n1", "2026-10-25", "2026-11-14", "2026-11-24"), ("fwd", "2026-11-05", "2026-11-25", "2026-12-31")]
FWD_D = "2026-12-03"
P42_T = "/data/p42-tk621"
CACHE = {"m01": f"{P42_T}/m01/cache", "m02": f"{P42_T}/m02/cache", "m03": f"{P42_T}/m03/cache", "m04": f"{P42_T}/m04/cache", "m05": f"{P42_T}/m05/cache",
         "m06": "/data/p42-tk686/wj/cache", "wa": f"{P42_T}/wa/cache", "wb": f"{P42_T}/wb/cache", "wc": f"{P42_T}/wc/cache", "n1": f"{P42_T}/n1/cache",
         "fwd": "/data/tk855/bot/cache"}
CACHE.update({w: f"/data/tk904/w/{w}/cache" for w, *_ in W25})
BASES = [("K0", "c0"), ("K0N", "cn"), ("K5N", "c5n")]


def ms(day):
    return int(dt.datetime.fromisoformat(day).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def dstr(x):
    return dt.datetime.fromtimestamp(x / 1000, dt.timezone.utc).strftime("%Y-%m-%d")


def tstr(x):
    return dt.datetime.fromtimestamp(x / 1000, dt.timezone.utc).strftime("%Y-%m-%d %H:%M:%S")


def windows():
    for w, t0, lo, hi in W25 + W26:
        yield w, t0, lo, hi, (f"{RUN}/fwd" if w == "fwd" else f"{RUN}/hist/{w}")


def load(cell, first_ms=0, fills=True):
    """list of trades of one engine cell over all windows; each: dict(w, t0, sym, level, sig, ent, ext, kind, takes, usd, net, gross, fees, fund,
    fills {lot: [(role, type, window ms, px_e8, size)]}, nets {lot: net}, lot2 entered flag). Absolute ms in sig / ent / ext."""
    out = []
    for w, t0, lo, hi, d in windows():
        b = ms(t0)
        fl = collections.defaultdict(lambda: collections.defaultdict(list))
        nets = {}
        if fills:
            for q in csv.DictReader(open(f"{d}/{cell}/short-orders.csv")):
                if q["event"] == "fill":
                    fl[(q["sym"], q["level"], q["sig_ms"])][int(q["lot"])].append(
                        (q["role"], q["type"], int(q["ms"]), int(q["px_e8"]), int(q["size_u"]) / 1e6))
            for q in csv.DictReader(open(f"{d}/{cell}/short-lots.csv")):
                nets[(q["sym"], q["level"], q["sig_ms"])] = {0: float(q["net1"]), 1: float(q["net2"])}
        for r in csv.DictReader(open(f"{d}/{cell}/short-trades.csv")):
            ent = b + int(r["entry_ms"])
            day = dstr(ent)
            if not lo <= day <= hi:
                continue
            if w == "fwd" and day > FWD_D and r["kind"] == "forced":
                continue
            sig = b + int(r["sig_ms"])
            if sig - 60 * MIN < first_ms:
                continue
            k = (r["sym"], r["level"], r["sig_ms"])
            out.append(dict(w=w, t0=b, sym=r["sym"], level=r["level"], sig=sig, ent=ent, ext=b + int(r["exit_ms"]), kind=r["kind"],
                            takes=int(r["takes"]), net=float(r["net"]), usd=float(r["net"]) * USD, gross=float(r["gross"]), fees=float(r["fees"]),
                            fund=float(r["funding"]), day=day, period="2026" if ent >= P26 else "2025H2",
                            fills={k_: list(v) for k_, v in fl[k].items()} if fills else None, nets=nets.get(k)))
    return out


_bars = {}


def bars(w, sym):
    """(5, n) int64 o, h, l, c, qv of the window cache, minute k = window ms // 60 000; None — no file."""
    p = f"{CACHE[w]}/{sym}.b42"
    if p not in _bars:
        _bars[p] = B.load_full(p)[1] if os.path.exists(p) else None
    return _bars[p]


# ---------- liquidations (TK-931 extracted tables, no download) ----------
def hour_ms(s):
    return (pd.to_datetime(s, format="%Y-%m-%d %H") - pd.Timestamp("1970-01-01")) // pd.Timedelta(milliseconds=1)


def coverage(root=LIQ, extra=()):
    """present hours (alive stream), hours with every symbol downloaded (ok_all), (hour, sym) with the coin downloaded."""
    cov = pd.read_csv(f"{root}/coverage.csv")
    cov["ms"] = hour_ms(cov.hour)
    tr, lq = cov.trades.astype(float), cov.liquidations.astype(float)
    present = set(cov.ms[(tr > 0) & (lq >= 0.1 * tr)].astype(np.int64))
    first = int(cov.ms[(tr > 0) & (lq > 0)].min())
    ok_all, ok_coin = set(), set()
    for lp in [f"{root}/liq/log.csv", *extra]:
        if not os.path.exists(lp):
            continue
        log = pd.read_csv(lp, header=None, names=["hour", "what", "st", "n"])
        ok_all |= {int(x) for x in hour_ms(log.hour[(log.what == "*") & (log.st == "ok")])}
        ok_coin |= {(int(hour_ms(h)), w.split(":")[0]) for h, w, s in zip(log.hour, log.what, log.st)
                    if w != "*" and w.endswith(":liquidations") and s in ("ok", "absent")}
    return present, ok_all, ok_coin, first


def liquidations(dirs=(f"{LIQ}/liq/all", f"{LIQ}/liq/coin")):
    fs = []
    for d in dirs:
        fs += sorted(glob.glob(f"{d}/*.parquet"))
    fs = [f for f in fs if not os.path.basename(f).startswith("kline-")]
    liq = pd.concat([pd.read_parquet(f, columns=["sym", "side", "trade_time", "event_time", "recv_ms", "notional"]) for f in fs], ignore_index=True)
    liq = liq[liq.sym.str.endswith("USDT")]
    return liq.drop_duplicates(["sym", "side", "trade_time", "event_time", "notional"])


class Index:
    """per (sym, side): sorted trade_time, event_time, recv_ms, notional; side BUY = a short liquidated (forced buy), SELL = a long liquidated."""

    def __init__(self, liq):
        self.d = {}
        for (s, sd), g in liq.groupby(["sym", "side"]):
            g = g.sort_values(["trade_time", "event_time"])
            self.d[(s, sd)] = (g.trade_time.to_numpy(np.int64), g.event_time.to_numpy(np.int64), g.recv_ms.to_numpy(np.int64), g.notional.to_numpy())

    def get(self, sym, side):
        return self.d.get((sym, side))


def first_cross(arr, a, b, X, Wms):
    """First liquidation (by trade time, in [a, b]) at which the notional of liquidations with trade time in (t − W, t] and ≥ a reaches X.
    Returns (index, trade_time, event_time, recv_ms, W-sum) or None. X ≤ 0 → the first liquidation."""
    if arr is None:
        return None
    t, ev, rc, v = arr
    i0, i1 = np.searchsorted(t, a, "left"), np.searchsorted(t, b, "right")
    if i1 <= i0:
        return None
    tt, vv = t[i0:i1], v[i0:i1]
    c = np.concatenate([[0.0], np.cumsum(vv)])
    lo = np.searchsorted(tt, tt - Wms, "right")
    s = c[1:] - c[lo]
    hit = np.nonzero(s >= X)[0] if X > 0 else np.arange(len(tt))
    if not len(hit):
        return None
    j = int(hit[0])
    return i0 + j, int(tt[j]), int(ev[i0 + j]), int(rc[i0 + j]), float(s[j])
