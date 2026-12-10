#!/usr/bin/env python3
"""TK-986 critic round 1 item 3(ii) + 6: what sits on the vendor RAW trades at a print's times, split by the clock regime of the print.

  python3 liq_fix_fills.py <dl dir> <jobs file `day HH SYM type`> <out json>        (srv, system python3; raw vendor `trades` + `liquidations` per symbol-hour, new regime hours 06-11.2026)

Per print (side SELL = long liquidated = taker sell = is_buyer_maker True; BUY = taker buy), E = event_time, T = trade_time:
  fill_at_T       a same-side raw trade row with trade_time == T (any order_type); by order_type: MARKET / INSURANCE_FUND / NA
  qty_eq          the same-side rows at ms T sum to the printed filled quantity (relative 1e-6)
  first_at_E-1007 (prints with E - T < 900 ms only) a same-side raw row with trade_time in [E - 1012, E - 1002] (the opening of the 1-s window) against placebo windows [E - 1512, E - 1502] and [E - 1262, E - 1252]
  if_marker_5ms   an INSURANCE_FUND row within +-5 ms of T (any side)
  window_rows     same-side MARKET rows in (E - 1007 - 5, E - 5] that are NOT at ms T (other forced fills of the window cannot be told from voluntary ones: only a count)
Groups: A = E - T < 900 ms, B = 900 <= E - T <= 1100, C = E - T > 1100.
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import vlib  # noqa: E402


def main():
    dl, jobs, out = sys.argv[1:4]
    keys = sorted({(l.split()[0], int(l.split()[1]), l.split()[2]) for l in open(jobs) if l.strip()})
    G = {g: dict(n=0, fill_at_T=0, MARKET=0, IF=0, NA=0, qty_eq=0, first_real=0, plc1=0, plc2=0, if5=0, n_first=0) for g in "ABC"}
    per = []
    for day, hh, sym in keys:
        L = vlib.load(dl, [(day, hh)], sym, "liquidations")
        R = vlib.load(dl, [(day, hh)], sym, "trades")
        if L is None or R is None:
            continue
        tt = R["trade_time"]; o = np.argsort(tt, kind="stable"); tt = tt[o]
        bm = R["is_buyer_maker"][o]; ot = R["order_type"][o]; qty = R["quantity"][o] if "quantity" in R else None
        isIF = ot == "INSURANCE_FUND"
        if_t = tt[isIF]
        for i in range(len(L["side"])):
            T = int(L["trade_time"][i]); E = int(L["event_time"][i]); sell = L["side"][i] == "SELL"
            d = E - T
            g = "A" if d < 900 else ("B" if d <= 1100 else "C")
            a = G[g]; a["n"] += 1
            lo, hi = np.searchsorted(tt, T, "left"), np.searchsorted(tt, T, "right")
            sel = (bm[lo:hi] == sell)
            if sel.any():
                a["fill_at_T"] += 1
                types = set(ot[lo:hi][sel])
                for k in ("MARKET", "INSURANCE_FUND", "NA"):
                    if k in types:
                        a["IF" if k == "INSURANCE_FUND" else k] += 1
                if qty is not None and abs(qty[lo:hi][sel].sum() - L["filled_quantity"][i]) <= 1e-6 * max(1.0, L["filled_quantity"][i]):
                    a["qty_eq"] += 1
            if len(if_t) and (np.searchsorted(if_t, T + 5, "right") - np.searchsorted(if_t, T - 5, "left")) > 0:
                a["if5"] += 1
            if g == "A":
                a["n_first"] += 1
                for off, key in ((1007, "first_real"), (1507, "plc1"), (1257, "plc2")):
                    l2, h2 = np.searchsorted(tt, E - off - 5, "left"), np.searchsorted(tt, E - off + 5, "right")
                    if (bm[l2:h2] == sell).any():
                        a[key] += 1
        per.append((day, hh, sym, len(L["side"])))
    res = dict(groups=G, cases=len(per), prints=sum(p[3] for p in per))
    json.dump(res, open(out, "w"), indent=1)
    for g, a in G.items():
        n = max(a["n"], 1)
        print(g, a["n"], "fill_at_T %.3f" % (a["fill_at_T"] / n), "MARKET %.3f IF %.3f NA %.3f" % (a["MARKET"] / n, a["IF"] / n, a["NA"] / n), "qty_eq %.3f" % (a["qty_eq"] / n), "if5 %.3f" % (a["if5"] / n),
              "first@E-1007 %.3f placebo -1507 %.3f -1257 %.3f" % tuple(a[k] / max(a["n_first"], 1) for k in ("first_real", "plc1", "plc2")))


if __name__ == "__main__":
    main()
