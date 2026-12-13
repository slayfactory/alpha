#!/usr/bin/env python3
"""TK-1036 reader of the producer cells C1 / C2a (add-on lot, `x2 x2m=3 x2f=50`, rows of `xe_rows.py`): each cell against its control (a1_l1 for the A1 cells, x_e25_cn for the base-rt cells).
Same tables as `read36.py` (imported) + the exposure-neutral read: on the setups where the add changed the trade, excess = Δ(cell - control) - 0.5 x control P&L of the same setups
(the add is 50 % of lot 1: an add that only scales lot 1 by 1.5 earns 0.5 x control on those setups; the excess is what the add's TIMING earns beyond that).
  srv: python read_c.py <batch2 run root> <retests.csv> <out dir>    (same argv as read36.py; PYTHONPATH as read36.py)
"""
import json
import sys

import lib as L
import read36 as RD

CELLS = {"c1_a1": "a1_l1", "c1_base": "x_e25_cn", "c2a_a1": "a1_l1", "c2a_base": "x_e25_cn"}


def excess(c, b, per):
    cs, bs = {L.skey(r): r for r in L.sel(c, per)}, {L.skey(r): r for r in L.sel(b, per)}
    ks = [k for k in cs if k in bs and (cs[k]["pnl"] != bs[k]["pnl"] or cs[k]["ext"] != bs[k]["ext"])]
    d = sum(cs[k]["pnl"] - bs[k]["pnl"] for k in ks) / 25.0 / L.MONTHS[per]
    ctl = sum(bs[k]["pnl"] for k in ks) / 25.0 / L.MONTHS[per]
    return dict(n_changed=len(ks), delta=d, control_on_same=ctl, excess=d - 0.5 * ctl)


def main():
    rows = {c: L.rows(RD.ROOT, c) for c in list(CELLS) + ["a1_l1", "x_e25_cn"]}
    res = dict(stats={}, paired={}, excess={})
    for c, ctl in CELLS.items():
        res["stats"][c] = {per: RD.stats(rows[c], per) for per in L.PER}
        res["paired"][f"{c} vs {ctl}"] = {per: RD.paired(rows[c], rows[ctl], per, 5036 + len(res["paired"])) for per in L.PER}
        res["excess"][f"{c} vs {ctl}"] = {per: excess(rows[c], rows[ctl], per) for per in L.PER}
    json.dump(res, open(f"{RD.OUT}/engine-read-c.json", "w"), indent=1, default=float)
    print("ok")


if __name__ == "__main__":
    main()
