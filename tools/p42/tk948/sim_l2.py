#!/usr/bin/env python3
"""TK-948 S2 (prereg PS-1224): lot 2 own return exit — static tick replay of lot 2 only (lot 1 unchanged; base has s2 / rd / l2s off).

  /data/tk592/venv/bin/python -I sim_l2.py <runs root> <trades.csv> <out.csv> [procs=6]

Per trade with lot 2 filled: armed from max(level touch, lot-2 fill); disarmed by lot 2's first take (print < lot-2 take-1 price);
trigger = first print ≥ thr (any side); exit = the first buyer-aggressor print (engine `xs`) at ≥ trigger + 4 ms (`lat_exit`) × (1 + 1 bp slip),
taker 3,15 bps per leg, lot notional 1 250 $ (= engine 250 units × 5).
thr: G = level × (1 + 0,2 %) (method gate: must reproduce the engine lot-2 rt exits), a = lot-2 entry (y 0 bps), b = lot-2 entry × (1 + 10 bps).
If the base lot 2 exits before the trigger, lot 2 keeps its base result.
"""
import csv
import multiprocessing as mp
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import causes  # noqa: E402
import extract as X  # noqa: E402

FEE = 3.15e-4
SLIP = 1e-4
NOT = 1250.0
Y = {"G": None, "a": 0.0, "b": 10.0}


def l2_orders(d):
    """(sym, level, sig_ms) → (lot-2 take-1 px, lot-2 exit ms, lot-2 exit px)."""
    out = {}
    for r in csv.DictReader(open(f"{d}/short-orders.csv")):
        if r["lot"] != "1":
            continue
        k = (r["sym"], r["level"], r["sig_ms"])
        o = out.setdefault(k, [None, None, None])
        if r["role"] == "take1" and r["event"] == "place" and o[0] is None:
            o[0] = int(r["px_e8"])
        if r["role"] in ("rt", "stop") and r["event"] == "fill":
            o[1], o[2] = int(r["ms"]), int(r["px_e8"])
    return out


def window(task):
    root, year, w, t0, lo, hi, rows = task
    base = causes.ms(t0)
    sub = "y25" if year == "2025" else "y26"
    tk = X.Ticks(X.TS[year])
    cell = {"K0": "c0", "K5N": "c5n"}
    l2 = {b: l2_orders(f"{root}/{sub}/{w}/{c}") for b, c in cell.items()}
    out = []
    for r in rows:
        k = (r["sym"], r["level"], str(int(r["sig_abs"]) - base))
        tk1, xms, xpx = l2[r["base"]].get(k, (None, None, None))
        ent, lp = int(r["ent"]), int(r["lvl_px"])
        e2t = ent + round(float(r["e2_s"]) * 1000)
        e2px = lp * (1 + float(r["e2_bps"]) / 1e4)
        x_abs = base + xms if xms is not None else int(r["ext"])
        net2 = float(r["net2"])
        res = dict(year=r["year"], base=r["base"], w=w, sym=r["sym"], ent=ent, kind=r["kind"], pnl=float(r["pnl"]), net2=net2, kind2=r["kind2"], ntk1=r["ntk1"])
        if r["touch_s"] == "":
            for v in Y:
                res[f"n2_{v}"], res[f"hit_{v}"] = net2, 0
            out.append(res)
            continue
        arm = max(ent + round(float(r["touch_s"]) * 1000), e2t)
        t, p, bm = tk.span3(r["sym"], arm, x_abs + 60_000)
        if tk1 is not None:
            dis = np.flatnonzero(p < tk1)
            t_dis = t[dis[0]] if len(dis) else None
        else:
            t_dis = None
        for v, y in Y.items():
            thr = lp * 1.002 if y is None else e2px * (1 + y / 1e4)
            h = np.flatnonzero(p >= thr)
            if len(h) and (t_dis is None or t[h[0]] < t_dis) and t[h[0]] <= x_abs:
                f = np.flatnonzero((t >= t[h[0]] + 4) & ~bm)
                xp = (p[f[0]] if len(f) else p[h[0]]) * (1 + SLIP)
                res[f"n2_{v}"] = NOT * ((e2px - xp) / e2px) - NOT * FEE * (1 + xp / e2px)
                res[f"hit_{v}"] = 1
                res[f"t_{v}"] = (t[h[0]] - ent) / 1000
            else:
                res[f"n2_{v}"], res[f"hit_{v}"] = net2, 0
        res["x2_s"] = (x_abs - ent) / 1000
        out.append(res)
    return out


def main():
    root, tp, outp = sys.argv[1:4]
    procs = int(sys.argv[4]) if len(sys.argv) > 4 else 6
    rows = [r for r in csv.DictReader(open(tp)) if r["lot2"] == "1"]
    by = {}
    for r in rows:
        by.setdefault((r["year"], r["w"]), []).append(r)
    tasks = [(root, "2025", *w, by.get(("2025", w[0]), [])) for w in causes.W25] + [(root, "2026", *w, by.get(("2026", w[0]), [])) for w in causes.W26]
    with mp.Pool(procs) as pool:
        res = [x for rs in pool.map(window, tasks) for x in rs]
    cols = sorted({c for r in res for c in r}, key=lambda c: (c not in res[0], c))
    with open(outp, "w", newline="") as f:
        wr = csv.DictWriter(f, cols)
        wr.writeheader()
        wr.writerows(res)
    # method gate: lot-2 rt exits before any lot-2 take — replay G vs engine
    g = [r for r in res if r["kind2"] == "rt" and r["ntk1"] == "0"]
    hit = [r for r in g if r["hit_G"]]
    se, sg = sum(r["net2"] for r in hit), sum(r["n2_G"] for r in hit)
    dt_ = [abs(r["t_G"] - r["x2_s"]) for r in hit]
    print(f"gate: lot-2 rt w/o take {len(g)}, replay hit {len(hit)}, engine Σ {se:+.2f} vs replay Σ {sg:+.2f} ({100 * (sg / se - 1):+.2f} %), "
          f"exit time |Δ| ≤ 1 s on {sum(x <= 1 for x in dt_)} of {len(dt_)}")


if __name__ == "__main__":
    main()
