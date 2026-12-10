#!/usr/bin/env python3
"""TK-986 ground truth: the cascade of 10.10.2025 — does every source show it at the same second?  ONE shared rule per quantity (threshold in absolute units, not a share of each source's own peak).

  python3 cascade_common.py <dl dir> <store root 2025> <store root 2026> <out md> <SYM> [<SYM> ...]      (srv; vendor files of 2025-10-10 hours 20-22 in <dl dir>, as cascade_first.py)

First second (UTC, window 20:30:00 .. 23:00:00; baseline 20:30 .. 20:50) at which each source first shows a cascade-sized move:
  price fall      the last price (tape: our store / vendor aggTrades; mark price; index price) is >= X bps below its value 60 s earlier, X = 100 and 300
  tape sell       trailing-60-s taker-sell notional >= 10 x the median of the same series in the baseline (our store; vendor aggTrades)
  liq cluster     >= 3 long-liquidation prints in the trailing 60 s (the stage-1b detection rule), on the EVENT clock and on the vendor RECEIVE clock
  IF markers      >= 3 INSURANCE_FUND marker rows of the raw trades in the trailing 60 s (trade clock)
  L2 rows         trailing-60-s count of L2 diff rows (event clock) >= 10 x its baseline median (only for the hours downloaded)
Offsets are printed against the first second of the 100-bps price crossing of OUR tape. Vendor tape completeness (missing aggregate ids) in the 21:00-21:30 minutes is printed as well.
"""
import datetime as dt
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import cascade_first as cf  # noqa: E402
import vlib  # noqa: E402
from liq_clock import store_span  # noqa: E402

SECS, T0, T1, HRS, DAY = cf.SECS, cf.T0, cf.T1, cf.HRS, cf.DAY
BASE = (SECS >= T0) & (SECS < T0 + 20 * 60_000)


def first(cond):
    i = np.flatnonzero(cond)
    return int(SECS[i[0]]) if len(i) else None


def fmt(ms, ref=None):
    if ms is None:
        return "-"
    s = cf.hms(ms)
    return s if ref is None else f"{s} ({(ms - ref) / 1000:+.0f})"


def main():
    dl, r25, r26, out = sys.argv[1:5]
    lines = ["| coin | source (clock) | rule | first second UTC (offset s vs our tape, −100 bps) |", "|---|---|---|---|"]
    for sym in sys.argv[5:]:
        res = []
        st = store_span(r25, r26, sym, T0 - 61_000, T1 + 1000)
        ref = None
        if st is not None:
            t, p, q, bm = st
            pf = p.astype(np.float64) / 1e8
            fall = cf.price_fall(t, pf)
            ref = first(fall >= 100)
            res.append(("our tick store (aggTrades T)", "price fall >= 100 bps / 60 s", ref))
            res.append(("our tick store (aggTrades T)", "price fall >= 300 bps / 60 s", first(fall >= 300)))
            ts = cf.trailing(cf.per_second(t[bm == 1], (pf * q)[bm == 1]))
            res.append(("our tick store (aggTrades T)", "taker-sell notional >= 10 x baseline median", first(ts >= 10 * max(np.median(ts[BASE]), 1e-9))))
        A = vlib.load(dl, HRS, sym, "aggTrades")
        if A is not None:
            o = np.argsort(A["trade_time"], kind="stable")
            t, pf, q, bmk = A["trade_time"][o], A["price"][o], A["quantity"][o], A["is_buyer_maker"][o]
            fall = cf.price_fall(t, pf)
            res.append(("vendor aggTrades (T)", "price fall >= 100 bps / 60 s", first(fall >= 100)))
            res.append(("vendor aggTrades (T)", "price fall >= 300 bps / 60 s", first(fall >= 300)))
            ts = cf.trailing(cf.per_second(t[bmk], (pf * q)[bmk]))
            res.append(("vendor aggTrades (T)", "taker-sell notional >= 10 x baseline median", first(ts >= 10 * max(np.median(ts[BASE]), 1e-9))))
            ids = A["trade_id"]
            w = (A["trade_time"] >= T0 + 30 * 60_000) & (A["trade_time"] < T0 + 60 * 60_000)         # 21:00 - 21:30
            if w.sum():
                lo, hi = int(ids[w].min()), int(ids[w].max())
                res.append(("vendor aggTrades", f"missing aggregate ids 21:00-21:30: {hi - lo + 1 - len(np.unique(ids[w]))} of {hi - lo + 1}", None))
        M = vlib.load(dl, HRS, sym, "mark_price")
        if M is not None:
            o = np.argsort(M["event_time"], kind="stable")
            for nm, col in (("mark price (E, 1 Hz)", "mark_price"), ("index price (E, 1 Hz)", "index_price")):
                fall = cf.price_fall(M["event_time"][o], M[col][o])
                res.append((nm, "fall >= 100 bps / 60 s", first(fall >= 100)))
                res.append((nm, "fall >= 300 bps / 60 s", first(fall >= 300)))
        L = vlib.load(dl, HRS, sym, "liquidations")
        if L is not None:
            sl = L["side"] == "SELL"
            E = np.sort(L["event_time"][sl])
            Rr = np.sort((L["received_time"] // 1_000_000)[sl])
            res.append(("CHD = CHFT prints, EVENT clock", ">= 3 long prints / 60 s", first(cf.trailing(cf.per_second(E)) >= 3)))
            res.append(("CHD = CHFT prints, vendor RECEIVE clock", ">= 3 long prints / 60 s", first(cf.trailing(cf.per_second(Rr)) >= 3)))
        R = vlib.load(dl, HRS, sym, "trades")
        if R is not None:
            m = R["order_type"] == "INSURANCE_FUND"
            res.append(("raw trades INSURANCE_FUND markers (T)", ">= 3 marker rows / 60 s", first(cf.trailing(cf.per_second(np.sort(R["trade_time"][m]))) >= 3)))
        B = [b for b in (vlib.vpath(dl, DAY, h, sym, "orderbook") for h in (20, 21, 22)) if b]
        if B:
            ev = np.sort(np.concatenate([vlib.read_table(b).column("event_time").to_numpy() for b in B]))
            a = cf.trailing(cf.per_second(ev))
            res.append(("CHFT L2 diff rows (E)", "rows / 60 s >= 10 x baseline median (L2 hours 20-21 only)", first(a >= 10 * max(np.median(a[BASE]), 1e-9))))
        for src, rule, ms in res:
            lines.append(f"| {sym} | {src} | {rule} | {fmt(ms, ref) if ms is not None or 'missing' not in rule else rule.split(': ')[1]} |")
    open(out, "w", encoding="utf-8").write("\n".join(lines) + "\n")
    print("\n".join(lines))


if __name__ == "__main__":
    main()
