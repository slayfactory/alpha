#!/usr/bin/env python3
"""TK-985 audit, ground truth: the 10.10.2025 cascade (≈ 21:00 UTC) — the first second each source shows it, per coin.

  python3 cascade_first.py <dl dir> <store root 2025> <store root 2026> <out md> <SYM> [<SYM> ...]
  expects vendor files for 2025-10-10 hours 20, 21, 22 (liquidations, trades, aggTrades, mark_price; orderbook hours 20-22 for some coins) in <dl dir>.

One rule for every source (fixed before reading the table). Window 20:30:00 .. 23:00:00 UTC; each source gives a per-second activity series a(s):
  tape (our store, vendor aggTrades)  taker-sell notional per second;   prints (CHD = CHFT liquidations)  long-liquidation (SELL) printed notional per second and prints per second;
  INSURANCE_FUND markers  rows per second;   L2  diff rows per second;   price (tape last trade, mark / index price)  the 60-s return, as a fall in bps.
  A(s) = trailing 60-s sum of a (price: the fall over 60 s).  PEAK = the second of max A over the window.  ONSET20 / ONSET50 = the first second where A >= 20 % / 50 % of its own maximum.
  So the question is «when does this source first show a cascade-sized move», each source against its own peak; times are the source's own clock (event / trade time);
  the vendor RECEIVE clock of the prints is shown as a separate row.
"""
import datetime as dt
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, ".."))
import vlib  # noqa: E402
from liq_clock import store_span  # noqa: E402

DAY = "2025-10-10"
T0 = int(dt.datetime(2025, 10, 10, 20, 30, tzinfo=dt.timezone.utc).timestamp() * 1000)
T1 = int(dt.datetime(2025, 10, 10, 23, 0, tzinfo=dt.timezone.utc).timestamp() * 1000)
HRS = [(DAY, 20), (DAY, 21), (DAY, 22)]
SECS = np.arange(T0, T1, 1000, dtype=np.int64)


def hms(ms):
    if ms is None:
        return "-"
    return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).strftime("%H:%M:%S")


def per_second(t, w=None):
    """sum of w (or count) in each second of SECS; t ms sorted."""
    idx = np.searchsorted(t, np.concatenate([SECS, [SECS[-1] + 1000]]), "left")
    if w is None:
        return np.diff(idx).astype(np.float64)
    cs = np.concatenate([[0.0], np.cumsum(w)])
    return cs[idx[1:]] - cs[idx[:-1]]


def trailing(a, n=60):
    cs = np.concatenate([[0.0], np.cumsum(a)])
    k = np.arange(len(a))
    return cs[k + 1] - cs[np.maximum(0, k + 1 - n)]


def onset(A):
    """-> (peak second ms, onset20 ms, onset50 ms, peak value)."""
    if not len(A) or A.max() <= 0:
        return None, None, None, 0.0
    m = A.max()
    return int(SECS[int(np.argmax(A))]), int(SECS[int(np.argmax(A >= 0.2 * m))]), int(SECS[int(np.argmax(A >= 0.5 * m))]), float(m)


def price_fall(t, p):
    a = p[np.maximum(np.searchsorted(t, SECS + 1000, "left") - 1, 0)]                    # price at the END of each second (last value at or before)
    b = p[np.maximum(np.searchsorted(t, SECS + 1000 - 60_000, "left") - 1, 0)]
    return np.maximum(0.0, (1 - a / b) * 1e4)


def one(dl, r25, r26, sym):
    row = {"sym": sym}
    st = store_span(r25, r26, sym, T0 - 61_000, T1 + 1000)
    if st is not None:
        t, p, q, bm = st
        pf = p.astype(np.float64) / 1e8
        sell = bm == 1
        row["tape_sell"] = onset(trailing(per_second(t[sell], (pf * q)[sell])))
        row["tape_price"] = onset(price_fall(t, pf))
        row["tape_n"] = int(((t >= T0) & (t < T1)).sum())
    A = vlib.load(dl, HRS, sym, "aggTrades")
    if A is not None:
        o = np.argsort(A["trade_time"], kind="stable")
        t, pf, q, bmk = A["trade_time"][o], A["price"][o], A["quantity"][o], A["is_buyer_maker"][o]
        row["vagg_sell"] = onset(trailing(per_second(t[bmk], (pf * q)[bmk])))
        row["vagg_n"] = int(((t >= T0) & (t < T1)).sum())
    M = vlib.load(dl, HRS, sym, "mark_price")
    if M is not None:
        o = np.argsort(M["event_time"], kind="stable")
        row["mark_price"] = onset(price_fall(M["event_time"][o], M["mark_price"][o]))
        row["index_price"] = onset(price_fall(M["event_time"][o], M["index_price"][o]))
        e = M["event_time"][(M["event_time"] >= T0) & (M["event_time"] < T1)]
        row["mark_n"] = int(len(e))
        row["mark_gap_gt2s"] = int((np.diff(np.sort(e)) > 2000).sum())
    L = vlib.load(dl, HRS, sym, "liquidations")
    if L is not None:
        o = np.argsort(L["event_time"], kind="stable")
        for k in L:
            L[k] = L[k][o]
        sl = L["side"] == "SELL"
        E, nt = L["event_time"][sl], (L["filled_quantity"] * L["average_price"])[sl]
        row["liq_notional"] = onset(trailing(per_second(E, nt)))
        row["liq_count"] = onset(trailing(per_second(E)))
        Rr = (L["received_time"] // 1_000_000)[sl]
        row["liq_count_on_receive_clock"] = onset(trailing(per_second(np.sort(Rr))))
        w = (E >= T0) & (E < T1)
        row["liq_n_long"] = int(w.sum())
        row["liq_n_short"] = int(((L["side"] == "BUY") & (L["event_time"] >= T0) & (L["event_time"] < T1)).sum())
        row["liq_recv_lag_s_p50_p95"] = (round(float(np.percentile((Rr - E)[w], 50)) / 1000, 1), round(float(np.percentile((Rr - E)[w], 95)) / 1000, 1))
    R = vlib.load(dl, HRS, sym, "trades")
    if R is not None:
        m = R["order_type"] == "INSURANCE_FUND"
        row["ifm"] = onset(trailing(per_second(np.sort(R["trade_time"][m]))))
        row["ifm_n"] = int((m & (R["trade_time"] >= T0) & (R["trade_time"] < T1)).sum())
    B = [vlib.vpath(dl, DAY, h, sym, "orderbook") for h in (20, 21, 22)]
    if all(B):
        ev = np.sort(np.concatenate([vlib.read_table(b).column("event_time").to_numpy() for b in B]))
        row["l2_rows"] = onset(trailing(per_second(ev)))
        row["l2_n"] = int(((ev >= T0) & (ev < T1)).sum())
    return row


def main():
    dl, r25, r26, out = sys.argv[1:5]
    rows = [one(dl, r25, r26, s) for s in sys.argv[5:]]
    lines = ["| coin | source (clock) | activity A(s) = trailing 60 s | peak second | ONSET20 | ONSET50 | peak value | n in window / note |", "|---|---|---|---|---|---|---|---|"]
    names = [("tape_sell", "our tick store (aggTrades T)", "taker-sell notional", "{:,.0f} quote"), ("tape_price", "our tick store", "price fall over 60 s", "{:.0f} bps"),
             ("vagg_sell", "vendor aggTrades (T)", "taker-sell notional", "{:,.0f} quote"), ("mark_price", "vendor mark price (E, 1 Hz)", "mark fall over 60 s", "{:.0f} bps"),
             ("index_price", "vendor index price (E, 1 Hz)", "index fall over 60 s", "{:.0f} bps"), ("liq_notional", "CHD = CHFT liquidation prints (E)", "long printed notional", "{:,.0f} quote"),
             ("liq_count", "CHD = CHFT liquidation prints (E)", "long prints", "{:.0f}"), ("liq_count_on_receive_clock", "CHD = CHFT prints, vendor RECEIVE clock", "long prints", "{:.0f}"),
             ("ifm", "vendor raw trades INSURANCE_FUND markers (T)", "marker rows", "{:.0f}"), ("l2_rows", "CHFT L2 diff rows (E)", "rows", "{:,.0f}")]
    for r in rows:
        for key, src, act, f in names:
            if key not in r:
                continue
            pk, a20, a50, v = r[key]
            note = {"tape_sell": f"rows {r.get('tape_n')}", "vagg_sell": f"rows {r.get('vagg_n')}", "mark_price": f"rows {r.get('mark_n')}, gaps > 2 s {r.get('mark_gap_gt2s')}",
                    "liq_notional": f"long prints {r.get('liq_n_long')}, short prints {r.get('liq_n_short')}", "liq_count_on_receive_clock": f"receive lag p50 / p95 s {r.get('liq_recv_lag_s_p50_p95')}",
                    "ifm": f"markers {r.get('ifm_n')}", "l2_rows": f"rows {r.get('l2_n')}"}.get(key, "")
            lines.append(f"| {r['sym']} | {src} | {act} | {hms(pk)} | {hms(a20)} | {hms(a50)} | {f.format(v)} | {note} |")
    open(out, "w", encoding="utf-8").write("\n".join(lines) + "\n")
    print("\n".join(lines))


if __name__ == "__main__":
    main()
