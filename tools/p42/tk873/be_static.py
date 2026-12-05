#!/usr/bin/env python3
"""TK-873 static upper bound of a breakeven stop on the base «База 2,5 % · плечо 5» (engine rows /data/tk861/b25), per lot, no engine run.

  /data/tk592/venv/bin/python be_static.py <out dir>      (srv only; reads the engine rows and the tick store; needs tools/p42/tk865/dissect.py beside it)

Rule family: the lot's stop moves to the lot's entry price e (the engine's `bm=0` / `bm=2` target; bm=3 needs the far pivot, not in the rows — engine cell only) once ARMED:
  t1 — take 1 filled (bm=0), t2 — take 2 filled (bm=2), mXX — MPP ≥ XX % of the frame entry price e_ref (hypothetical, there is no such key).
After arming, the first tape trade at price ≥ e before the base exit of the lot is the breakeven exit: the takes filled up to then stay, the rest leaves at the tick price
(taker fee, owner's tariff −10 %). The lot's variant net − the lot's base net = Δ (engine $ at the 500 $ nominal; ×5 = lev 5). First order: no portfolio effect (slots, p=3),
every tape trade can fill the exit (the engine's xs=1 would wait for a buyer trade — the bound is optimistic for savings, pessimistic for the kill).
Writes <out>/be_lots.csv (one row per lot × rule) and prints the summary.
"""
from __future__ import annotations

import csv
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, "/data/tk865")
import dissect as DS  # noqa: E402  (tools/p42/tk865/dissect.py: items, tape, lots_of)

E8, FEE_T, FEE_M, REFUND = 1e8, 3.5e-4, 1.4e-4, 0.9
MPP_X = [0.1, 0.2, 0.3, 0.5, 1.0]
RULES = ["t1", "t2"] + [f"m{x:g}" for x in MPP_X]


def lot_net(N, epx, takes, rem_px):
    gross = sum(s / 1e6 * (1 - p / epx) for _, p, s in takes)
    fee = N * FEE_T * REFUND / 1e6 + sum(s / 1e6 * FEE_M * REFUND for _, _, s in takes)
    rem = N - sum(s for _, _, s in takes)
    if rem > 0 and rem_px is not None:
        gross += rem / 1e6 * (1 - rem_px / epx)
        fee += rem / 1e6 * FEE_T * REFUND
    return gross - fee


def main(out):
    os.makedirs(out, exist_ok=True)
    its, D = DS.items()
    rows = []
    for ti, x in enumerate(its, 1):
        L = DS.lots_of(x)
        e0 = min(d["entry"][0] for d in L.values())
        t, px, _ = DS.tape(x["agg"], x["sym"], e0, e0 + 24 * 3_600_000)
        for j, d in sorted(L.items()):
            ems, epx, N = d["entry"]
            tp = d["takes_px"]
            e_ref = (5.0 * tp[0] - tp[-1]) / 4.0
            fills = d["takes_fill"]
            xms, xpx, xsz, xk = d["exit"] if d["exit"] else (fills[-1][0], fills[-1][1], 0, "takes")
            gross = sum(s / 1e6 * (1 - p / epx) for _, p, s in fills) + xsz / 1e6 * (1 - xpx / epx)
            fee = N * FEE_T * REFUND / 1e6 + sum(s / 1e6 * FEE_M * REFUND for _, _, s in fills) + xsz / 1e6 * FEE_T * REFUND
            base = gross - fee
            m = (t > ems) & (t <= xms)
            tt, pp = t[m], px[m]
            for r in RULES:
                ta = None
                if r == "t1":
                    ta = fills[0][0] if len(fills) >= 1 and fills[0][0] < xms else None
                elif r == "t2":
                    ta = fills[1][0] if len(fills) >= 2 and fills[1][0] < xms else None
                else:
                    k = DS.first_idx(pp <= e_ref * (1 - float(r[1:]) / 100.0)) if len(pp) else -1
                    ta = int(tt[k]) if k >= 0 else None
                row = dict(trade=ti, sym=x["sym"], lot=j, win=x["w"], kind=xk, takes=len(fills), size=N / 1e6, base_net=base, rule=r, armed=int(ta is not None),
                           trig=0, delta=0.0, var_net=base, t_arm_s=0.0, t_trig_s=0.0)
                if ta is not None:
                    row["t_arm_s"] = (ta - ems) / 1000
                    a = int(np.searchsorted(tt, ta, "right"))
                    k = DS.first_idx(pp[a:] >= epx) if a < len(pp) else -1
                    if k >= 0:
                        tb, bpx = int(tt[a + k]), int(pp[a + k])
                        kept = [f for f in fills if f[0] <= tb]
                        v = lot_net(N, epx, kept, bpx)
                        row.update(trig=1, var_net=v, delta=v - base, t_trig_s=(tb - ems) / 1000)
                rows.append(row)
        if ti % 100 == 0:
            print(ti, len(rows), flush=True)
    with open(f"{out}/be_lots.csv", "w", newline="") as f:
        w = csv.DictWriter(f, list(rows[0].keys()))
        w.writeheader()
        w.writerows(rows)
    print("trades", len(its), "rows", len(rows))


if __name__ == "__main__":
    main(sys.argv[1])
