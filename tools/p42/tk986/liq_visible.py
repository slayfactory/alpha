#!/usr/bin/env python3
"""TK-986 liquidation part: how much of the forced taker flow does the throttled print stream (<= 1 print / symbol / 1000 ms) show?

  python3 liq_visible.py <out json> raw <dl dir> <day> <hours csv> <SYM,SYM,...>          cascade case: raw vendor liquidation files (TK-985 audit download)
  python3 liq_visible.py <out json> compact <liq all dir> <N hours> <seed> <per-hour coin cap> <skip day,...>   sample of the compact hour files (TK-931 / TK-985 s1b)

Per print (side, filled qty z, average price ap, trade time T = the fill time of its last fill, matched to the tape within a few ms):
  tape_same = notional of the SAME-taker-side trades of the coin in the trailing second (T - 1000, T] of OUR tick store (data.binance.vision aggTrades, format v2);
  r = print notional / tape_same.  r ~ 1: the printed order explains the whole second's flow; r << 1: the second holds more same-side flow than the printed order
  (more forced orders unseen, OR voluntary flow - not separable here). Prints are the only forced-order record: r is a LOWER bound of the printed share, 1 - r is an UPPER bound
  of the unseen forced share of that second's same-side flow (no claim that 1 - r is forced).
Same-side: SELL print = a long liquidated = taker SELL; BUY print = a short liquidated = taker BUY.
Isolation: tape days >= 2026-11-14 are never opened (Store status 'iso'): such prints are dropped and counted.
"""
import glob
import json
import os
import random
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import ev_tape  # noqa: E402
import vlib  # noqa: E402
import pyarrow.parquet as pq  # noqa: E402

ST = ev_tape.Store(ev_tape.ROOT25, ev_tape.ROOT26, keep=4)


def prints_raw(dl, day, hours, sym):
    a = vlib.load(dl, [(day, int(h)) for h in hours.split(",")], sym, "liquidations")
    if a is None:
        return []
    return list(zip(a["side"], a["filled_quantity"] * a["average_price"], a["trade_time"], a["event_time"], vlib.recv_ms(a)))


def ratios(sym, pr):
    """pr = [(side, notional, T, E, recv)] -> list of dict per print with tape_same, r."""
    if not pr:
        return [], 0
    lo = min(p[2] for p in pr) - 1500
    hi = max(p[2] for p in pr) + 1500
    T, P, V, B, okd = ST.span(sym, lo, hi)
    out, dropped = [], 0
    for side, nt, t, e, rc in pr:
        d = t // ev_tape.DAY_MS
        if not okd.get(d, False) or len(T) == 0:
            dropped += 1
            continue
        i0, i1 = np.searchsorted(T, t - 1000, "right"), np.searchsorted(T, t, "right")
        want = (side == "BUY")
        m = B[i0:i1] == want
        tape = float(V[i0:i1][m].sum())
        n_tr = int(m.sum())
        out.append(dict(sym=sym, side=side, nt=nt, t=int(t), tape=tape, n_tr=n_tr, r=(nt / tape) if tape > 0 else float("nan")))
    return out, dropped


def summarize(rows, dropped):
    r = np.array([x["r"] for x in rows if x["r"] == x["r"]])
    nt = np.array([x["nt"] for x in rows])
    tape = np.array([x["tape"] for x in rows])
    n_tr = np.array([x["n_tr"] for x in rows])
    if len(r) == 0:
        return dict(n=0, dropped=dropped)
    q = lambda a, p: round(float(np.percentile(a, p)), 3)  # noqa: E731
    return dict(n=len(rows), dropped=dropped, no_tape_same=int(np.isnan([x["r"] for x in rows]).sum()),
                r_p10=q(r, 10), r_p25=q(r, 25), r_p50=q(r, 50), r_p75=q(r, 75), r_p90=q(r, 90),
                share_r_ge_0p9=round(float((r >= 0.9).mean()), 3), share_r_lt_0p5=round(float((r < 0.5).mean()), 3), share_r_lt_0p1=round(float((r < 0.1).mean()), 3),
                sum_print_over_sum_tape=round(float(nt.sum() / max(tape.sum(), 1e-9)), 3),
                trades_in_second_p50=int(np.percentile(n_tr, 50)), trades_in_second_p90=int(np.percentile(n_tr, 90)))


def main():
    out, mode = sys.argv[1], sys.argv[2]
    res = {}
    if mode == "raw":
        dl, day, hours, syms = sys.argv[3:7]
        allrows, dr = [], 0
        for s in syms.split(","):
            rows, d = ratios(s, prints_raw(dl, day, hours, s))
            res[s] = summarize(rows, d)
            allrows += rows
            dr += d
        res["ALL"] = summarize(allrows, dr)
        # by print size class (notional) over the pooled prints
        for lo, hi, name in ((0, 1e4, "<10k"), (1e4, 1e5, "10k-100k"), (1e5, 1e9, ">=100k")):
            sub = [x for x in allrows if lo <= x["nt"] < hi]
            res["size " + name] = summarize(sub, 0)
    else:
        d, nh, seed, cap, skip = sys.argv[3:8]
        files = sorted({os.path.basename(f): f for dd in d.split(",") for f in glob.glob(f"{dd}/*.parquet")}.values())
        skipd = set(skip.split(",")) if skip != "-" else set()
        files = [f for f in files if os.path.basename(f)[:10] not in skipd and os.path.basename(f)[:10] < "2026-11-14"]
        random.Random(int(seed)).shuffle(files)
        allrows, dr, used = [], 0, []
        bymonth = {}
        for f in files[:int(nh)]:
            t = pq.read_table(f, columns=["sym", "side", "trade_time", "event_time", "recv_ms", "notional"]).to_pydict()
            by = {}
            for i, s in enumerate(t["sym"]):
                by.setdefault(s, []).append((t["side"][i], t["notional"][i], t["trade_time"][i], t["event_time"][i], t["recv_ms"][i]))
            top = sorted(by, key=lambda s: -len(by[s]))[:int(cap)]
            h = os.path.basename(f)[:-8]
            used.append(h)
            for s in top:
                rows, dd = ratios(s, by[s])
                allrows += rows
                dr += dd
                bymonth.setdefault(h[:7], []).extend(rows)
        res["ALL"] = summarize(allrows, dr)
        res["hours_used"] = used
        for m in sorted(bymonth):
            res["month " + m] = summarize(bymonth[m], 0)
        for lo, hi, name in ((0, 1e4, "<10k"), (1e4, 1e5, "10k-100k"), (1e5, 1e9, ">=100k")):
            res["size " + name] = summarize([x for x in allrows if lo <= x["nt"] < hi], 0)
    json.dump(res, open(out, "w"), indent=1)
    for k, v in res.items():
        if k != "hours_used":
            print(k, v)


if __name__ == "__main__":
    main()
