#!/usr/bin/env python3
"""TK-869: per-trade order facts of the base page «База 2,5 % · плечо 5» from the page JSON `ord` (srv: /data/pages/ml/data/trades-b25).

Order row: [name, lot, type, qty, status, fill_t_off, fill_px_e8, reason, trig_t_off, trig_info, filled_qty, filled_val]; time offsets are ms from the trade's `t0`.
trig_info = [t_off, trigger_px_e8, flag, ...] (trail stops: a list of (t_off, px, flag) triplets - the last one is the live trigger).
Short: an entry fill BELOW the trigger and an exit (buy) fill ABOVE the trigger are adverse; slippage is in exchange ticks (page `tick`, e8) and in % of the trigger price.
Output: OUT/orders.csv, one row per trade (i, sym, entry_ms, tick_e8, e1_trig, e1_fill, e1_slip_t, e2_*, take1_dist_pct, takes_filled, exit slip ...).
"""
import csv
import json
import os
import sys

PAGE = os.environ.get("TK869_PAGE", "/data/pages/ml/data/trades-b25")
OUT = os.environ.get("TK869_OUT", "/data/tk869/out")


def last_trig(info):
    """trigger px of a stop/cond order: first px for a plain [t, px, flag]; the last triplet's px for a trail list."""
    if len(info) <= 3:
        return info[1]
    return info[-2] if len(info) % 3 == 0 else info[1]


def main():
    ix = json.load(open(f"{PAGE}/index.json"))
    cols = ix["cols"]
    rows = []
    for t in ix["trades"]:
        r = dict(zip(cols, t))
        d = json.load(open(f"{PAGE}/{r['i']}.json"))
        tick = d["tick"]
        o = d["ord"]
        out = {"i": r["i"], "sym": r["sym"], "entry_ms": r["entry_ms"], "kind": r["kind"], "tick_e8": tick, "lvl": r["lvl"]}
        for nm in ("e1", "e2"):
            q = [x for x in o if x[0] == nm]
            if q and q[0][4] == "f":
                x = q[0]
                trig, fill = x[9][1], x[6]
                out[f"{nm}_filled"] = 1
                out[f"{nm}_trig"] = trig
                out[f"{nm}_fill"] = fill
                out[f"{nm}_slip_t"] = (trig - fill) / tick          # adverse (+) for a short sell
                out[f"{nm}_slip_pct"] = 100.0 * (trig - fill) / trig
            else:
                out[f"{nm}_filled"] = 0
        lots_in = out["e1_filled"] + out.get("e2_filled", 0)
        out["lots_filled"] = lots_in
        t1 = [x for x in o if x[0] == "take1" and x[1] == 0]
        if t1:
            out["take1_px"] = t1[0][6]
            out["take1_dist_pct"] = 100.0 * (out["e1_fill"] - t1[0][6]) / out["e1_fill"]
            out["take1_from_lvl_pct"] = 100.0 * (r["lvl"] * 1e8 - t1[0][6]) / (r["lvl"] * 1e8)
        takes = [x for x in o if x[0].startswith("take")]
        tf = [x for x in takes if x[4] == "f"]
        out["takes_filled"] = len(tf)
        out["takes_total"] = len(takes)
        out["take1_reached"] = int(any(x[0] == "take1" and x[4] == "f" for x in o))
        # exits: filled stop / rt orders (buy to close)
        ex = [x for x in o if x[0] in ("stop", "rt") and x[4] == "f"]
        sl = []
        for x in ex:
            trig = last_trig(x[9])
            sl.append(((x[6] - trig) / tick, 100.0 * (x[6] - trig) / trig, x[7]))
        if sl:
            out["exit_reason"] = sl[0][2]
            out["exit_slip_t"] = sum(s[0] for s in sl) / len(sl)
            out["exit_slip_pct"] = sum(s[1] for s in sl) / len(sl)
            out["exit_n"] = len(sl)
        rows.append(out)
    names = []
    for r in rows:
        for k in r:
            if k not in names:
                names.append(k)
    os.makedirs(OUT, exist_ok=True)
    with open(f"{OUT}/orders.csv", "w", newline="") as f:
        w = csv.DictWriter(f, names)
        w.writeheader()
        w.writerows(rows)
    print(len(rows), "rows ->", f"{OUT}/orders.csv")


if __name__ == "__main__":
    sys.exit(main())
