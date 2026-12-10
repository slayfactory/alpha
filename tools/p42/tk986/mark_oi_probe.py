#!/usr/bin/env python3
"""TK-986 items 1-3: vendor mark / index price (1 Hz stream) and open interest (5-min history) — cadence, repeats, clock, divergence from the tape; resolution only, no outcome.

  python3 mark_oi_probe.py <dl dir> <store root 2025> <store root 2026> <out json> <day:hh1,hh2:SYM> [...]      (srv, system python3; vendor files per `vlib.vpath`)

Per case: mark_price rows, distinct event-time seconds, event-time gap percentiles (ms), share of gaps outside 900-1100 ms, share of rows whose mark / index equal the previous row's, receive - event percentiles (ms),
|mark - last tape price| and |mark - index| in bps per second (last trade of our store at or before the event second), open_interest rows per hour, bar timestamps, receive - (bar start + 300 s) percentiles,
OI change per bar (first / min / max of sum_open_interest_value).
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import vlib  # noqa: E402
from liq_clock import store_span  # noqa: E402

DAY_MS = 86_400_000


def day_ms(day):
    import datetime as dt
    return int(dt.datetime.fromisoformat(day).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def case(dl, r25, r26, spec):
    day, hhs, sym = spec.split(":")
    hours = [(day, int(h)) for h in hhs.split(",")]
    res = dict(case=spec)
    m = vlib.load(dl, hours, sym, "mark_price")
    if m is not None:
        E = m["event_time"]; R = vlib.recv_ms(m)
        o = np.argsort(E, kind="stable"); E = E[o]; R = R[o]; mk = m["mark_price"][o]; ix = m["index_price"][o]
        g = np.diff(E)
        res["mark"] = dict(rows=int(len(E)), distinct_E_seconds=int(len(np.unique(E // 1000))), gap_ms=vlib.pct(g, (0, 1, 5, 50, 95, 99, 100)), gap_outside_900_1100=round(float(((g < 900) | (g > 1100)).mean()), 5),
                           dup_E=int((g == 0).sum()), mark_equal_prev=round(float((np.diff(mk) == 0).mean()), 4), index_equal_prev=round(float((np.diff(ix) == 0).mean()), 4),
                           recv_minus_E_ms=vlib.pct(R - E, (0, 5, 50, 95, 99, 100)), mark_minus_index_bps=vlib.pct(np.abs(mk - ix) / ix * 1e4, (50, 95, 99, 100)),
                           has_funding=bool(np.isfinite(m["funding_rate"]).any()))
        t0, t1 = int(E[0]) - 5000, int(E[-1]) + 1000
        st = store_span(r25, r26, sym, t0, t1)
        if st is not None:
            tT, tP = st[0], st[1].astype(np.float64) / 1e8
            j = np.searchsorted(tT, E, "right") - 1
            ok = j >= 0
            last = tP[j[ok]]
            d = (mk[ok] - last) / last * 1e4
            res["mark"]["mark_minus_last_bps_abs"] = vlib.pct(np.abs(d), (50, 95, 99, 100))
            res["mark"]["mark_minus_last_bps_signed_p01_p99"] = vlib.pct(d, (1, 99))
            di = (ix[ok] - last) / last * 1e4
            res["mark"]["index_minus_last_bps_abs"] = vlib.pct(np.abs(di), (50, 95, 99, 100))
            # staleness of the last trade at the sample (ms between the sample and the trade used)
            res["mark"]["age_of_last_trade_ms"] = vlib.pct(E[ok] - tT[j[ok]], (50, 95, 99, 100))
    o_ = vlib.load(dl, hours, sym, "open_interest")
    if o_ is not None:
        ts = o_["timestamp"]; R = vlib.recv_ms(o_); v = o_["sum_open_interest_value"]
        oo = np.argsort(ts, kind="stable")
        ts, R, v = ts[oo], R[oo], v[oo]
        res["oi"] = dict(rows=int(len(ts)), bar_gap_s=vlib.pct(np.diff(ts) / 1000.0, (0, 50, 100)) if len(ts) > 1 else {},
                         recv_minus_bar_end_s=vlib.pct((R - (ts + 300_000)) / 1000.0, (0, 50, 95, 100)),
                         recv_minus_bar_start_s=vlib.pct((R - ts) / 1000.0, (0, 50, 95, 100)),
                         value_first_min_max_last=[float(v[0]), float(v.min()), float(v.max()), float(v[-1])],
                         bars=[[int(a), round(float(b) / 1e6, 1), int(c // 1000)] for a, b, c in zip(ts, v, R)])
    return res


def main():
    dl, r25, r26, out = sys.argv[1:5]
    cs = [case(dl, r25, r26, s) for s in sys.argv[5:]]
    json.dump(cs, open(out, "w"), indent=1)
    for c in cs:
        mk = c.get("mark", {})
        print(c["case"], "mark rows", mk.get("rows"), "gap p50/p99/max", [mk.get("gap_ms", {}).get(k) for k in (50, 99, 100)], "eq_prev", mk.get("mark_equal_prev"),
              "|mark-last| p50/p99/max", [mk.get("mark_minus_last_bps_abs", {}).get(k) for k in (50, 99, 100)], flush=True)


if __name__ == "__main__":
    main()
