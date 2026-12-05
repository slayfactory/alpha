#!/usr/bin/env python3
"""TK-871 part A (H3 «сразу в плюс»): first seconds of the 436 base trades on the tick store + the money if the position were closed at T s.

  /data/tk592/venv/bin/python tk871_tape.py <out dir>      (srv only; needs /data/tk865/dissect.py, /data/tk856/code, engine rows /data/tk861/b25)

Per trade (short, lot 1 = the first filled lot, anchor = its entry fill ms and price):
  for T in 5 10 20 30 60 120 s: mpp_T / mpu_T = max favourable (price down) / adverse (price up) move in % of the lot-1 entry price over the prints with entry < t <= entry + T;
  for T in 10 20 30 60 s: the net $ (lev 1, engine money before ×5) of the whole trade if, at T, every lot still open were closed by a market buy
    (trigger = first print with t >= entry + T; fill = first buyer-aggressor print with t >= trigger t + 4 ms, price × (1 + 1 bp) — the exit convention of tk865/farsim.fill, engine `latx`),
    takes already filled before T are kept (maker fee), the rest of the lot pays the taker fee; a lot whose engine exit is at or before T keeps the engine result;
    a lot 2 not yet filled at T never opens (its engine result is dropped, 0 $). `acts_T` = 1 if the rule changes anything (a lot is open at T or a lot is cancelled).
Money = gross − fees as tk865/dissect (taker 3,5 bps, maker 1,4 bps, −10 % refund); the base net of every trade is reconciled to the engine row (max |Δ| printed).
"""
from __future__ import annotations

import csv
import json
import os
import sys

import numpy as np

sys.path.insert(0, "/data/tk865")
sys.path.insert(0, "/data/tk856/code")
import dissect as D  # noqa: E402

E8 = 1e8
FEE_T, FEE_M, REFUND = D.FEE_T, D.FEE_M, D.REFUND
SLIP = 1e-4
LAT = 4
T_DESC = [5, 10, 20, 30, 60, 120]
T_EXIT = [10, 20, 30, 60]
TAPE_S = 125


def lot_exit_ms(d):
    if d["exit"]:
        return d["exit"][0]
    return d["takes_fill"][-1][0] if d["takes_fill"] else d["entry"][0]


def lot_base(d):
    """engine net of a lot (as dissect): -> gross, fee"""
    ems, epx, N = d["entry"]
    gross = 0.0
    fee = N * FEE_T * REFUND / 1e6
    for (_, p, s) in d["takes_fill"]:
        gross += s / 1e6 * (1 - p / epx)
        fee += s / 1e6 * FEE_M * REFUND
    if d["exit"]:
        xms, xpx, xsz, _ = d["exit"]
        gross += xsz / 1e6 * (1 - xpx / epx)
        fee += xsz / 1e6 * FEE_T * REFUND
    return gross, fee


def exit_fill(t, px, bm, t_abs):
    """market buy triggered at the first print >= t_abs: -> (fill px e8 float, fill t) or None if no print."""
    i = int(np.searchsorted(t, t_abs, "left"))
    if i >= len(t):
        return None
    due = t[i] + LAT
    for j in range(i, len(t)):
        if t[j] >= due and not bm[j]:
            return float(px[j]) * (1.0 + SLIP), int(t[j])
    return float(px[-1]) * (1.0 + SLIP), int(t[-1])


def main(out):
    os.makedirs(out, exist_ok=True)
    its, Dd = D.items()
    rows = []
    dev = 0.0
    for ti, x in enumerate(its, 1):
        r = x["r"]
        L = D.lots_of(x)
        js = sorted(L)
        e0 = min(L[j]["entry"][0] for j in js)
        j1 = [j for j in js if L[j]["entry"][0] == e0][0]
        epx1 = L[j1]["entry"][1]
        t, px, bm = D.tape(x["agg"], x["sym"], e0, e0 + TAPE_S * 1000)
        base_net = base_fee = 0.0
        for j in js:
            g, f = lot_base(L[j])
            base_net += g - f
            base_fee += f
        dev = max(dev, abs(base_net - float(r["net"])))
        row = dict(trade=ti, sym=x["sym"], ent_ms=e0, ext_ms=x["ext"], e_px=epx1 / E8, lots=len(js), kind_eng=r["kind"], base_net=base_net, eng_net=float(r["net"]),
                   n_prints_120=int(np.searchsorted(t, e0 + 120_000, "right")),
                   lot2_ms_off=(min(L[j]["entry"][0] for j in js if j != j1) - e0) / 1000 if len(js) > 1 else -1.0,
                   last_exit_s=(max(lot_exit_ms(L[j]) for j in js) - e0) / 1000, first_exit_s=(min(lot_exit_ms(L[j]) for j in js) - e0) / 1000)
        for T in T_DESC:
            m = t <= e0 + T * 1000
            pp = px[m]
            row[f"mpp_{T}"] = max(0.0, (1 - float(pp.min()) / epx1) * 100) if len(pp) else 0.0
            row[f"mpu_{T}"] = max(0.0, (float(pp.max()) / epx1 - 1) * 100) if len(pp) else 0.0
            row[f"np_{T}"] = int(m.sum())
        for T in T_EXIT:
            Ta = e0 + T * 1000
            fl = exit_fill(t, px, bm, Ta)
            net = 0.0
            acts = 0
            n_open = n_cancel = 0
            for j in js:
                d = L[j]
                ems, epx, N = d["entry"]
                xms = lot_exit_ms(d)
                g, f = lot_base(d)
                if ems > Ta:                      # not yet open at T: never opens
                    n_cancel += 1
                    acts = 1
                    continue
                if xms <= Ta or fl is None:       # already closed by the engine at or before T
                    net += g - f
                    continue
                n_open += 1
                acts = 1
                xpx = fl[0]
                gross = 0.0
                fee = N * FEE_T * REFUND / 1e6
                filled = 0
                for (tm, p, s) in d["takes_fill"]:
                    if tm <= Ta:
                        gross += s / 1e6 * (1 - p / epx)
                        fee += s / 1e6 * FEE_M * REFUND
                        filled += s
                rem = max(N - filled, 0)
                gross += rem / 1e6 * (1 - xpx / epx)
                fee += rem / 1e6 * FEE_T * REFUND / 1.0
                net += gross - fee
            row[f"net_{T}"] = net
            row[f"acts_{T}"] = acts
            row[f"nopen_{T}"] = n_open
            row[f"ncancel_{T}"] = n_cancel
            row[f"xfill_s_{T}"] = (fl[1] - e0) / 1000 if fl else -1.0
        rows.append(row)
        if ti % 50 == 0:
            print(ti, flush=True)
    keys = list(rows[0].keys())
    with open(f"{out}/tape_trades.csv", "w", newline="") as f:
        w = csv.DictWriter(f, keys)
        w.writeheader()
        w.writerows(rows)
    json.dump(dict(D=Dd, trades=len(rows), max_dev_net=dev, lat_ms=LAT, slip=SLIP, tape_s=TAPE_S), open(f"{out}/meta.json", "w"))
    print("trades", len(rows), "max |base net - engine|", dev)


if __name__ == "__main__":
    main(sys.argv[1])
