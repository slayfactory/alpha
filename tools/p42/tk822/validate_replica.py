#!/usr/bin/env python3
"""TK-822: the Python replica against the engine - every filled lot of the 547 R2 trades: legs (ms, price, size) and trade net.

Usage: validate_replica.py [orders_root [trades_root]]  (defaults: TK-789 / TK-816 order logs, out-fix1 trades).
Prints mismatch counts; exit code 1 on any leg mismatch. Lot-2 p0 is re-derived from the tape by the engine entry rule.
"""
import sys

import numpy as np

sys.path.insert(0, __import__("os").path.dirname(__file__))
import lib822 as L
import lots as LT
import replica as R


def main():
    trades = L.load_trades()
    orders = L.load_orders()
    setup = LT.load_setup()
    lots = LT.build_lots(trades, orders, setup)
    tapes = R.Tapes()
    lots.sort(key=lambda x: (x["sym"], x["entry_abs"]))
    bad_legs = bad_p0 = inexact = 0
    net = {}
    for lt in lots:
        if lt["p0"] is None or lt["lot"] == 1:
            t, px, q, bm = tapes.span(lt["sym"], lt["entry_abs"] - 10, lt["entry_abs"])
            ls = R.last_seller(t, px, bm, lt["entry_abs"])
            p0 = ls[0] if ls else None
            if lt["lot"] == 1 and (p0 is None or p0 - p0 // 10_000 != lt["e"]):
                # ez = 2 / immediate entries: price of a print not in the ew window - recover p0 from e
                cand = [p for p in range(lt["e"] * 10_000 // 9_999 - 2, lt["e"] * 10_000 // 9_999 + 3) if p - p // 10_000 == lt["e"]]
                p0 = cand[0] if cand else None
                bad_p0 += 1
        else:
            p0 = lt["p0"]
        r = R.run_lot(tapes, lt["sym"], lt["sig_abs"], lt["entry_abs"], p0, lt["e"], lt["takes"], lt["stop"], lt["lp"], lt["size_u"])
        inexact += not r["a_exact"]
        ok = [(a, b, c) for a, b, c, _ in r["legs"]] == [(a, b, c) for a, b, c, _ in lt["legs"]]
        if not ok:
            bad_legs += 1
            if bad_legs <= 5:
                print("LEG MISMATCH", lt["win"], lt["sym"], lt["sig_ms"], lt["lot"], lt["note"], "\n  engine", lt["legs"], "\n  replica", r["legs"], r["kind"])
        k = (lt["win"], lt["sym"], lt["sig_ms"])
        net[k] = net.get(k, 0.0) + r["net"]
    tr = trades.set_index(LT.KEY)
    d = np.array([net[k] + tr.loc[k].funding - tr.loc[k].net for k in net])
    print(f"lots {len(lots)} leg-mismatch {bad_legs} lot2-p0-not-in-ew {bad_p0} a_dist-inexact {inexact}")
    print(f"trades {len(d)} max|net diff| {np.abs(d).max():.3e} n>2e-5 {(np.abs(d) > 2e-5).sum()}")
    sys.exit(1 if bad_legs else 0)


if __name__ == "__main__":
    main()
