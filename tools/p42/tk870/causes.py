#!/usr/bin/env python3
"""TK-870 H1 causes (before any run): the `rt` exits of the base «База 2,5 % · плечо 5» (engine rows /data/tk861/b25) on the tape, lot by lot, no engine run.

  /data/tk592/venv/bin/python causes.py <out dir>        (srv only; reuses tools/p42/tk865/dissect.py: items(), tape())

Per rt lot: the trigger (`aux_ms` of the fill), the return threshold at the trigger (last `place` / `reprice` of the rt order: after a take = the level, before it = level + rf),
today's slippage (fill vs threshold, ticks / bps), the fee share (taker 3.5 vs maker 1.4 bps, −10 % refund, п. 12), and the counterfactual of the maker order on the tape:
a reduce-only buy limit at the threshold (rounded down to the coin tick), live `LAT` ms after the trigger, filled by a trade <= limit − rm·tick (strictly through), given up by a trade
>= threshold + rx (market exit at that trade), for rm in RM, rx in RX. Static: every number is per lot against the base exit, no portfolio effect (slots, re-entries).
The static upper bound = every rt lot filled at the limit price as maker (slippage saved + fee saved).
"""
from __future__ import annotations

import csv
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, "/data/tk865/code")
import dissect as DS  # noqa: E402

FEE_T, FEE_M, REFUND = DS.FEE_T, DS.FEE_M, DS.REFUND
LAT = 4                       # lat_exit_ms of the base
SLIP = 1e-4                   # slip_bps = 1 of the base: a market exit of a short fills 1 bp above the trade; a maker fill has none
RM = [1, 2]
RX = [50, 60, 100, 200, 500]      # thousandths of a percent of the level price: 0.05 / 0.1 / 0.2 / 0.5 %
MIN_TRADES = 100              # MK_MIN_TRADES of the engine tick rule
H_MS = 24 * 3_600_000


def tick_of(agg, sym, a):
    """the coin tick as the engine takes it: the gcd of the price differences of the day before the signal (unique prices: the same gcd, cheap)."""
    _t, p, _ = DS.tape(agg, sym, a - 86_400_000, a)
    if len(p) < MIN_TRADES:
        return 0
    u = np.unique(p)
    return int(np.gcd.reduce(np.diff(u))) if len(u) > 1 else 0


def rt_events(x):
    base = x["base"]
    ev = {}
    for o in x["ods"]:
        if o["role"] == "rt":
            ev.setdefault(int(o["lot"]), []).append((base + int(o["ms"]), o["event"], int(o["px_e8"]), int(o["size_u"]), base + int(o["aux_ms"]), o["note"]))
    return ev


def first_idx(cond):
    i = int(np.argmax(cond)) if len(cond) else 0
    return i if len(cond) and cond[i] else -1


def main(out):
    os.makedirs(out, exist_ok=True)
    its, D = DS.items()
    lim_n = int(os.environ.get("MAX_TRADES", "0"))
    if lim_n:
        its = its[:lim_n]
    rows, n_lots, kinds = [], 0, {}
    for ti, x in enumerate(its, 1):
        L = DS.lots_of(x)
        ev = rt_events(x)
        for j, d in sorted(L.items()):
            n_lots += 1
            k = d["exit"][3] if d["exit"] else "takes"
            kinds[k] = kinds.get(k, 0) + 1
            if k != "rt" or j not in ev:
                continue
            e = ev[j]
            fills = [z for z in e if z[1] == "fill"]
            if not fills:
                continue
            f_ms, f_px, f_sz, trig, _ = fills[-1][0], fills[-1][2], fills[-1][3], fills[-1][4], fills[-1][5]
            pre = [z for z in e if z[1] in ("place", "reprice") and z[0] <= trig]
            if not pre:
                continue
            thr = pre[-1][2]
            after_take = any(z[1] == "reprice" for z in pre)
            epx = d["entry"][1]
            tick = tick_of(x["agg"], x["sym"], d["entry"][0])
            t, p, bm = DS.tape(x["agg"], x["sym"], trig - 1, trig + H_MS)
            size = f_sz / 1e6
            row = dict(trade=ti, sym=x["sym"], lot=j, win=x["w"], trig_ms=trig, fill_ms=f_ms, lat_fill=f_ms - trig, thr=thr / 1e8, fill_px=f_px / 1e8, e_px=epx / 1e8, size=size,
                       after_take=int(after_take), tick=tick / 1e8,
                       slip_bps=(f_px - thr) / thr * 1e4, slip_ticks=((f_px - thr) / tick) if tick else float("nan"),
                       fee_taker=size * FEE_T * REFUND, fee_saved=size * (FEE_T - FEE_M) * REFUND,
                       slip_usd=size * (f_px - thr) / epx, stop_px=(d["stop_px"] or 0) / 1e8)
            lvl = thr if after_take else thr / 1.002

            def mkt_exit(after_ms):
                """the base market exit: the first trade of the exit side (a buyer-aggressor for a short) at or after `after_ms` — the engine's `pending` rule (xs)."""
                k = int(np.searchsorted(t, after_ms, "left"))
                j2 = first_idx(~bm[k:])
                return k + j2 if j2 >= 0 else -1

            kb = mkt_exit(trig + LAT)
            row["base_chk"] = int(kb >= 0 and abs(int(p[kb]) * (1 + SLIP) - f_px) <= 2)       # the tape reproduces the engine's exit price (trade price + 1 bp slippage)
            if tick and len(t):
                lim = (thr // tick) * tick
                i0 = int(np.searchsorted(t, trig, "left"))
                p_trig = int(p[i0]) if i0 < len(p) else f_px
                live = trig + LAT
                k_live = int(np.searchsorted(t, live, "left"))
                p_arr = int(p[k_live - 1]) if k_live - 1 >= i0 else p_trig   # the last trade before the order is live (the trigger trade if none)
                row["lim"] = lim / 1e8
                row["marketable"] = int(p_arr < lim)
                row["slip_lim_usd"] = size * (f_px - lim) / epx          # the slippage saved against the base if filled at the limit price
                row["static_gain_usd"] = row["slip_lim_usd"] + row["fee_saved"]
                m = t >= live
                tt, pp = t[m], p[m]
                for rm in RM:
                    i_fill = first_idx(pp <= lim - rm * tick)
                    for rx in RX:
                        dist = int(lvl * rx / 1e5)
                        key = f"rm{rm}_rx{rx}"
                        if p_trig >= thr + dist:
                            row[f"{key}_out"], row[f"{key}_d"] = "noorder", 0.0
                            continue
                        if p_arr < lim:
                            row[f"{key}_out"], row[f"{key}_d"] = "mkt", 0.0      # marketable on arrival: the market exit as the base
                            continue
                        i_give = first_idx(pp >= thr + dist)
                        cand = [(i, o) for i, o in ((i_fill, "fill"), (i_give, "give")) if i >= 0]
                        if not cand:
                            row[f"{key}_out"], row[f"{key}_d"] = "end", 0.0
                            continue
                        i, o = min(cand, key=lambda z: (z[0], 0 if z[1] == "fill" else 1))
                        row[f"{key}_t"] = (tt[i] - trig) / 1000
                        if o == "fill":
                            dd = size * (f_px - lim) / epx + row["fee_saved"]
                        else:
                            kx = mkt_exit(int(tt[i]) + LAT)
                            px_x = (int(p[kx]) if kx >= 0 else int(pp[i])) * (1 + SLIP)
                            dd = size * (f_px - px_x) / epx
                        row[f"{key}_out"], row[f"{key}_d"] = o, dd
            rows.append(row)
        if ti % 40 == 0:
            print(ti, len(rows), flush=True)
    keys = sorted({k for r in rows for k in r}, key=lambda k: (k not in rows[0], k))
    with open(f"{out}/rt_lots.csv", "w", newline="") as f:
        w = csv.DictWriter(f, keys)
        w.writeheader()
        w.writerows(rows)
    json.dump(dict(D=D, trades=len(its), lots=n_lots, kinds=kinds, rt_rows=len(rows)), open(f"{out}/meta.json", "w"))
    print("trades", len(its), "lots", n_lots, kinds, "rt rows", len(rows))


if __name__ == "__main__":
    main(sys.argv[1])
