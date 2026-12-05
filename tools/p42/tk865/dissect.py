#!/usr/bin/env python3
"""TK-865 phase 1: dissection of the base «База 2,5 % · плечо 5» (engine rows /data/tk861/b25) on the tape — per lot, no rule run.

  /data/tk592/venv/bin/python dissect.py <out dir>      (srv only; reads the engine rows, the tick store / window trees)

Writes <out>/lots.csv — one row per filled lot of the 436 page trades: entry, NATR, the base ladder / exit (kind, takes filled, final leg), the lot's P&L
(gross − fees, reconciled to the engine trade row), and the tape path after the entry up to the hard stop or H hours (first-passage times of far targets,
МПП inside the base life and over the full horizon, post-exit extreme). Frame: the lot is a short, favourable = price down, distances from the engine
frame entry price e_ref = (5·take1 − take8) / 4 (the ladder is e·(1 − k·NATR), k = 1 … 5), so X = 5 NATR is exactly the base take 8.
"""
from __future__ import annotations

import csv
import datetime as dt
import json
import os
import sys

import numpy as np

sys.path.insert(0, "/data/tk856/code")
import tk856_build as B  # noqa: E402
import tape as TP  # noqa: E402

E8 = 1e8
ROOT = os.environ.get("ROOT", "/data/tk861/b25")
H_MS = int(float(os.environ.get("H_HOURS", "24")) * 3_600_000)
NATR_X = [5.0, 7.5, 10.0, 15.0, 20.0, 25.0]       # current ×1, ×1.5, ×2, ×3, ×4, ×5
PCT_X = [5.0, 8.0, 10.0, 15.0, 20.0]
FEE_T, FEE_M, REFUND = 3.5e-4, 1.4e-4, 0.9      # owner's tariff (п. 12): futures maker 1.4 / taker 3.5 bps, −10 % refund


def items():
    D = sorted(f for f in os.listdir(ROOT) if f.startswith("base-"))[-1][5:15]
    its = []
    for w, t0, lo, hi in B.WIN:
        its += [dict(x, agg=f"/data/p42-tk621/{w}/aggtrades", w=w) for x in B.load(f"{ROOT}/hist/{w}/b25", t0, lo, hi)]
    its += [dict(x, agg=f"/data/p42-tk803/w-{D}/n2/tree/aggtrades", w="fwd") for x in B.load(f"{ROOT}/fwd/w-{D}/b25", B.FWD_T0, B.FWD_LO, D)]
    nxt = (dt.date.fromisoformat(D) + dt.timedelta(days=1)).isoformat()
    its += [dict(x, agg="/data/tk855/bot/tree/aggtrades", w="live") for x in B.load(f"{ROOT}/live", B.FWD_T0, nxt, "2099-12-31") if x["r"]["kind"] != "forced"]
    its.sort(key=lambda x: x["ent"])
    return its, D


def tape(agg, sym, a, b):
    """(t ms abs, px e8, bm) of the coin for a < t <= b; the tick store first, else the window tree (as tk856_build.path_ext; the tree has no side: bm = 0 = every trade fills an exit)."""
    ts, ps, bs = [], [], []
    for d in range(a // 86_400_000, b // 86_400_000 + 1):
        v = TP.read_day(sym, d)
        if v is None or not len(v[0]):
            v = B.tree_day(agg, sym, B.day_of(d * 86_400_000))
            if v is not None:
                v = (v[0], v[1], None, np.zeros(len(v[0]), bool))
        if v is None:
            continue
        t, p, bm = v[0], v[1], v[3]
        m = (t > a) & (t <= b)
        ts.append(t[m]); ps.append(p[m]); bs.append(bm[m])
    if not ts:
        return np.empty(0, np.int64), np.empty(0, np.int64), np.empty(0, bool)
    return np.concatenate(ts), np.concatenate(ps), np.concatenate(bs)


def first_idx(cond):
    i = int(np.argmax(cond)) if len(cond) else 0
    return i if len(cond) and cond[i] else -1


def lots_of(x):
    """the lots of a trade from the order log: dict lot -> entry/ladder/exit."""
    base = x["base"]
    L = {}
    for o in x["ods"]:
        j = int(o["lot"])
        d = L.setdefault(j, dict(takes_px=[], takes_fill=[], exit=None, entry=None, stop_px=None, size=0))
        ev, role = o["event"], o["role"]
        ms = base + int(o["ms"])
        px = int(o["px_e8"])
        if role in ("e1", "e2") and ev == "fill":
            d["entry"] = (ms, px, int(o["size_u"]))
        elif role.startswith("take") and ev == "place":
            d["takes_px"].append(px)
        elif role.startswith("take") and ev == "fill":
            d["takes_fill"].append((ms, px, int(o["size_u"])))
        elif role == "stop" and ev == "place" and d["stop_px"] is None:
            d["stop_px"] = px
        elif role in ("stop", "rt", "tx", "nx", "tu") and ev == "fill":
            d["exit"] = (ms, px, int(o["size_u"]), o["note"] if role == "stop" else role)
    return {j: d for j, d in L.items() if d["entry"] is not None}


def main(out):
    os.makedirs(out, exist_ok=True)
    its, D = items()
    rows, dev_net, dev_fee = [], 0.0, 0.0
    for ti, x in enumerate(its, 1):
        r = x["r"]
        L = lots_of(x)
        e0_ms = min(d["entry"][0] for d in L.values())
        t, px, _bm = tape(x["agg"], x["sym"], e0_ms, e0_ms + H_MS)
        tr_net = tr_fee = 0.0
        for j, d in sorted(L.items()):
            ems, epx, N = d["entry"]
            tp = d["takes_px"]
            tp1, tp8 = tp[0], tp[-1]
            e_ref = (5.0 * tp1 - tp8) / 4.0
            u = (tp1 - tp8) / (5.0 * tp1 - tp8)           # NATR as a fraction of the entry price
            # base lot money: legs = take fills (maker) + the final leg (taker)
            gross = fee = 0.0
            fee += N * FEE_T * REFUND / 1e6
            for (_, p, s) in d["takes_fill"]:
                gross += s / 1e6 * (1 - p / epx)
                fee += s / 1e6 * FEE_M * REFUND
            xms, xpx, xsz, xk = d["exit"] if d["exit"] else (d["takes_fill"][-1][0], d["takes_fill"][-1][1], 0, "takes")
            if d["exit"]:
                gross += xsz / 1e6 * (1 - xpx / epx)
                fee += xsz / 1e6 * FEE_T * REFUND
            tr_net += gross - fee
            tr_fee += fee
            # tape after the lot entry
            m = t > ems
            tt, pp = t[m], px[m]
            sp = d["stop_px"]
            i_stop = first_idx(pp >= sp)
            end = i_stop if i_stop >= 0 else len(pp)       # the path up to the stop hit (excl.) or the horizon
            life = int(np.searchsorted(tt, xms, "right"))
            life = min(life, end) if end > 0 else life
            cm = np.minimum.accumulate(pp[:end]) if end else pp[:0]
            row = dict(trade=ti, sym=x["sym"], sig_ms=r["sig_ms"], lot=j, win=x["w"], month=B.day_of(x["ent"])[:7], ent_ms=ems, e_px=epx / E8, e_ref=e_ref / E8, natr_pct=u * 100,
                       size=N / 1e6, stop_pct=(sp / e_ref - 1) * 100 if sp else 0.0, kind=xk, takes=len(d["takes_fill"]), exit_ms=xms, exit_px=xpx / E8, exit_sz=xsz / 1e6,
                       gross=gross, fee=fee, net=gross - fee, stop_hit=int(i_stop >= 0), t_stop_s=(tt[i_stop] - ems) / 1000 if i_stop >= 0 else -1.0, n_path=end,
                       t_end_s=(tt[end - 1] - ems) / 1000 if end else 0.0, live=int(x.get("live", 0)))
            if end:
                mn_life = int(pp[:life].min()) if life else int(epx)
                mn_full = int(cm[-1])
                row.update(mfe_life_pct=max(0.0, (1 - mn_life / e_ref) * 100), t_mfe_life_s=((tt[int(np.argmin(pp[:life]))] - ems) / 1000) if life else 0.0,
                           mfe_full_pct=max(0.0, (1 - mn_full / e_ref) * 100), t_mfe_full_s=(tt[int(np.argmin(pp[:end]))] - ems) / 1000)
                post = pp[life:end]
                row.update(post_mfe_pct=max(0.0, (1 - int(post.min()) / e_ref) * 100) if len(post) else 0.0, post_n=len(post))
                for X in NATR_X:
                    k = first_idx(cm < e_ref * (1 - X * u))
                    row[f"tN{X:g}_s"] = (tt[k] - ems) / 1000 if k >= 0 else -1.0
                for X in PCT_X:
                    k = first_idx(cm < e_ref * (1 - X / 100.0))
                    row[f"tP{X:g}_s"] = (tt[k] - ems) / 1000 if k >= 0 else -1.0
                # the price at the horizon end (or the stop price) for the runner scenario
                row["end_px"] = pp[end - 1] / E8
            else:
                row.update(mfe_life_pct=0.0, t_mfe_life_s=0.0, mfe_full_pct=0.0, t_mfe_full_s=0.0, post_mfe_pct=0.0, post_n=0, end_px=epx / E8)
                for X in NATR_X:
                    row[f"tN{X:g}_s"] = -1.0
                for X in PCT_X:
                    row[f"tP{X:g}_s"] = -1.0
            rows.append(row)
        dev_net = max(dev_net, abs(tr_net - float(r["net"])))
        dev_fee = max(dev_fee, abs(tr_fee - float(r["fees"])))
        if ti % 50 == 0:
            print(ti, len(rows), flush=True)
    keys = list(rows[0].keys())
    with open(f"{out}/lots.csv", "w", newline="") as f:
        w = csv.DictWriter(f, keys)
        w.writeheader()
        w.writerows(rows)
    json.dump(dict(D=D, trades=len(its), lots=len(rows), max_dev_net=dev_net, max_dev_fee=dev_fee, H_hours=H_MS / 3.6e6), open(f"{out}/meta.json", "w"))
    print("trades", len(its), "lots", len(rows), "max |net − engine|", dev_net, "max |fees − engine|", dev_fee)


if __name__ == "__main__":
    main(sys.argv[1])
