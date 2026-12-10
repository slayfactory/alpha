#!/usr/bin/env python3
"""TK-986 critic round 1 items 6 + 9 on the cascade of 10.10.2025 (vendor raw `trades` + `liquidations` of hours 20-22, our tick store as the tape).

  python3 liq_fix_casc.py <dl dir> <day> <hours csv> <SYM,SYM,...> <out json>        (srv, system python3)

(a) vendor raw trades id holes per coin and hour (missing trade ids / id span) and per minute 21:00-21:30;
(b) per minute 21:00-21:30: prints per minute against the missing-id share of the minute (Spearman over minutes, per coin): does the print rate dip where the vendor loses tape?
(c) prints with r1 > 1 (print notional > same-side OUR-tape notional of (T - 1000, T]) against the rest: the same-side raw rows at ms T (sum of quantity = the printed filled quantity?), their order types
    (MARKET / INSURANCE_FUND / NA), an INSURANCE_FUND marker within +-5 ms of T, and no same-side raw row at T (raw hole).
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import ev_tape  # noqa: E402
import vlib  # noqa: E402

ST = ev_tape.Store(ev_tape.ROOT25, ev_tape.ROOT26, keep=4)


def spearman(a, b):
    if len(a) < 5:
        return None
    ra = np.argsort(np.argsort(a)); rb = np.argsort(np.argsort(b))
    return float(np.corrcoef(ra, rb)[0, 1]) if ra.std() > 0 and rb.std() > 0 else None


def main():
    dl, day, hours, syms, out = sys.argv[1:6]
    hs = [(day, int(h)) for h in hours.split(",")]
    res = {}
    for s in syms.split(","):
        L = vlib.load(dl, hs, s, "liquidations"); R = vlib.load(dl, hs, s, "trades")
        o = np.argsort(R["trade_time"], kind="stable")
        tt = R["trade_time"][o]; bm = R["is_buyer_maker"][o]; ot = R["order_type"][o]; qty = R["quantity"][o]; tid = R["trade_id"][o]
        # (a) holes per hour of trade_time
        d0 = vlib.vpath(dl, day, hs[0][1], s, "trades")
        hrs = {}
        for h in range(20, 23):
            a = (np.datetime64(f"{day}T{h:02d}:00:00").astype("datetime64[ms]").astype(np.int64)); b = a + 3_600_000
            m = (tt >= a) & (tt < b)
            ids = np.sort(tid[m])
            span = int(ids[-1] - ids[0] + 1) if len(ids) else 0
            hrs[h] = dict(rows=int(m.sum()), id_span=span, missing=span - int(len(np.unique(ids))), missing_share=round((span - len(np.unique(ids))) / max(span, 1), 4))
        # (b) per minute 21:00-21:30
        base = np.datetime64(f"{day}T21:00:00").astype("datetime64[ms]").astype(np.int64)
        pm, ms_ = [], []
        for k in range(30):
            a = base + k * 60000; b = a + 60000
            m = (tt >= a) & (tt < b)
            ids = np.unique(tid[m])
            span = int(ids[-1] - ids[0] + 1) if len(ids) else 0
            ms_.append((span - len(ids)) / max(span, 1) if span else 0.0)
            pm.append(int(((L["event_time"] >= a) & (L["event_time"] < b)).sum()))
        # (c) prints
        sell_all = L["side"] == "SELL"
        grp = {"r1>1": [], "r1<=1": []}
        lo, hi = int(L["trade_time"].min()) - 1500, int(L["trade_time"].max()) + 1500
        T, P, V, B, okd = ST.span(s, lo, hi)
        isIF = ot == "INSURANCE_FUND"; if_t = tt[isIF]
        for i in range(len(L["side"])):
            t = int(L["trade_time"][i]); sell = bool(sell_all[i]); nt = float(L["filled_quantity"][i] * L["average_price"][i])
            i0, i1 = np.searchsorted(T, t - 1000, "right"), np.searchsorted(T, t, "right")
            tape = float(V[i0:i1][B[i0:i1] == (not sell)].sum())
            r = nt / tape if tape > 0 else np.nan
            lo_, hi_ = np.searchsorted(tt, t, "left"), np.searchsorted(tt, t, "right")
            sel = bm[lo_:hi_] == sell
            at = qty[lo_:hi_][sel]
            types = set(ot[lo_:hi_][sel])
            rec = dict(nt=nt, raw_rows=int(sel.sum()), qty_eq=bool(len(at) and abs(at.sum() - L["filled_quantity"][i]) <= 1e-6 * max(1.0, L["filled_quantity"][i])),
                       IF_at_T="INSURANCE_FUND" in types, only_IF=types == {"INSURANCE_FUND"}, if5=bool(len(if_t) and (np.searchsorted(if_t, t + 5, "right") - np.searchsorted(if_t, t - 5, "left")) > 0))
            if r == r:
                grp["r1>1" if r > 1 else "r1<=1"].append(rec)
        sm = {}
        for k, v in grp.items():
            n = max(len(v), 1)
            sm[k] = dict(n=len(v), notional=round(sum(x["nt"] for x in v)), n_only_IF=sum(1 for x in v if x["only_IF"]), notional_only_IF=round(sum(x["nt"] for x in v if x["only_IF"])),
                         n_no_raw=sum(1 for x in v if x["raw_rows"] == 0), notional_no_raw=round(sum(x["nt"] for x in v if x["raw_rows"] == 0)), no_raw_row_at_T=round(sum(1 for x in v if x["raw_rows"] == 0) / n, 3), qty_eq=round(sum(x["qty_eq"] for x in v) / n, 3),
                         IF_row_at_T=round(sum(x["IF_at_T"] for x in v) / n, 3), only_IF_rows_at_T=round(sum(x["only_IF"] for x in v) / n, 3), IF_marker_5ms=round(sum(x["if5"] for x in v) / n, 3))
        res[s] = dict(hours=hrs, minute_prints=pm, minute_missing_share=[round(x, 3) for x in ms_], spearman_prints_vs_missing=spearman(pm, ms_), r_groups=sm,
                      types_all={k: int((ot == k).sum()) for k in ("MARKET", "INSURANCE_FUND", "NA")})
        print(s, json.dumps(res[s])[:900], flush=True)
    json.dump(res, open(out, "w"), indent=1)


if __name__ == "__main__":
    main()
