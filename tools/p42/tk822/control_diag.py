#!/usr/bin/env python3
"""TK-822 control builds: what exactly a failed LEGS / MONEY invariant is (no reference output, the run's own files + tape).

  control_diag.py <run-root> [...]
FEES   rates the run charges: least squares of trade fees on (entry notional, take-leg notional, market-exit-leg notional), bp;
       the tariff is 3.15 / 1.26 / 3.15. Sum of (tariff - engine) fees, $ at the 1 500 $ position.
TAKES  every take fill of the order log against the prints of its millisecond: through (a print strictly below the take price of
       the short), touch (lowest print = take price), none (lowest print above the take price).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(__file__))
import control_check as CC
import lib822 as L
import lots as LT
import replica as R


def main():
    for root in sys.argv[1:]:
        trades, orders, setup = CC.load_all(root)
        lots = LT.build_lots(trades, orders, setup)
        tr = trades.set_index(LT.KEY)
        by = {}
        for lt in lots:
            x = by.setdefault((lt["win"], lt["sym"], lt["sig_ms"]), [0.0, 0.0, 0.0])
            x[0] += lt["size_u"] / 1e6
            for ms, px, u, maker in lt["legs"]:
                x[1 if maker else 2] += u / 1e6 * px / lt["e"]
        keys = list(by)
        a = np.array([by[k] for k in keys])
        y = np.array([float(tr.loc[k].fees) for k in keys])
        coef, *_ = np.linalg.lstsq(a, y, rcond=None)
        res = y - a @ coef
        tariff = a @ np.array([R.TAKER_BPS, R.MAKER_BPS, R.TAKER_BPS]) / 1e4
        per = {}
        own = L.load_trades(root).set_index(LT.KEY)
        for k, d in zip(keys, tariff - y):
            if k in own.index:
                p = own.loc[k].period
                per[p] = per.get(p, 0.0) + d * L.MULT
        print(f"{root}\nFEES   trades {len(keys)} rates bp: entry {coef[0] * 1e4:.4f} take legs {coef[1] * 1e4:.4f} market exit legs {coef[2] * 1e4:.4f} (tariff {R.TAKER_BPS} / {R.MAKER_BPS} / {R.TAKER_BPS}); "
              f"max |residual| {np.abs(res).max():.2e}; tariff - engine fees, $ per period: { {p: round(v, 2) for p, v in per.items()} }; trades with |d| > 2e-5: {(np.abs(tariff - y) > 2e-5).sum()}", flush=True)
        tapes = R.Tapes()
        c = {"through": 0, "touch": 0, "none": 0}
        ex = []
        lots.sort(key=lambda x: (x["sym"], x["entry_abs"]))
        for lt in lots:
            for ms, px, u, maker in lt["legs"]:
                if not maker:
                    continue
                t, p, q, bm = tapes.span(lt["sym"], ms, ms)
                lo = int(p.min()) if len(p) else None
                kind = "none" if lo is None or lo > px else ("touch" if lo == px else "through")
                c[kind] += 1
                if kind != "through" and len(ex) < 3:
                    ex.append((lt["win"], lt["sym"], lt["sig_ms"], ms - L.t0_ms(lt["win"]), px, lo))
        print(f"TAKES  fills {sum(c.values())}: {c}; examples (win, sym, sig_ms, fill ms, take px, lowest print of the ms): {ex}", flush=True)


if __name__ == "__main__":
    main()
