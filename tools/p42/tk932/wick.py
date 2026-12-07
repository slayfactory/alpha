#!/usr/bin/env python3
"""TK-932 (prereg PS-1202): spot «закол» (pierce + return) of the matched level as a cancel predictor of the futures short.

  python3 wick.py flags <out.csv>      one row per K0N / K5N trade: D1 / D2 spot level, Case A / B pre-signal episodes (W 60 / 240),
                                       exit triggers E1 / E2 with the counterfactual Δ $ (engine fills after the trigger closed at the trigger price)
  python3 wick.py report <flags.csv> <out.md>   microscope tables + the PS-1202 verdict rules

Inputs (read-only): /data/tk911/trades.csv (TK-911 = TK-908 set + spot pair), /data/tk911/joined.csv (SP1 flags),
spot level dumps + spot 1m caches /data/tk911/lv/<w>/{s30s.csv,cache}, futures window caches and engine orders (nested.windows()).
Money = engine net × 5 (500 $ margin, lev 5, p = 3).
"""
import bisect
import collections
import csv
import datetime as dt
import math
import os
import random
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, os.path.join(HERE, "..", "tk908"))
import bars42 as B  # noqa: E402
import nested as N  # noqa: E402

LV = "/data/tk911/lv"
TR = "/data/tk911/trades.csv"
R = 5           # return window, minutes
DFRAC = 0.1     # δ = 0,1 × NATR
MATCH = 25e-4   # D1: 25 bp
WS = [60, 240]
USD = 5.0       # engine units → $
SLIP = 1e-4


def arr(path, memo):
    if path not in memo:
        memo[path] = B.load_full(path)[1] if os.path.exists(path) else None
    return memo[path]


def alive_info(levels, t):
    """[(px, born, from of the current price version)] of the levels alive at t."""
    out = []
    for born, end, segs in levels:
        if born <= t < end:
            k = max(bisect.bisect_right([f for f, _ in segs], t) - 1, 0)
            out.append((segs[k][1], born, segs[k][0]))
    return out


def episodes(S, F, Ls, L, d, a, b):
    """Spot episodes in minutes [a, b): an episode starts at the first pierce minute (spot low < Ls(1 − d)) after a spot close ≥ Ls
    (or at a); закол = a spot close ≥ Ls in [m, m + R − 1] and < b. -> list of (kind, m, m2, depth_frac, fut_min_low_rel)."""
    out = []
    o, l, c = S[0], S[2], S[3]
    armed = True
    i = max(a, 0)
    while i < b:
        if o[i] == 0:
            i += 1
            continue
        if armed and l[i] < Ls * (1 - d):
            ret = None
            for j in range(i, min(i + R, b)):
                if o[j] and c[j] >= Ls:
                    ret = j
                    break
            if ret is not None:
                lo = min(int(l[k]) for k in range(i, ret + 1) if o[k])
                fl = [int(F[2, k]) for k in range(i, ret + 1) if F[0, k]]
                out.append(("zakol", i, ret, (Ls - lo) / Ls, (min(fl) / L - 1) if fl else float("nan")))
                i = ret + 1
                armed = True
                continue
            out.append(("held", i, i, 0.0, float("nan")))
            armed = False
            i += 1
            continue
        if not armed and c[i] >= Ls:
            armed = True
        i += 1
    return out


def fut_zakol(S, F, Ls, L, d, a, b):
    """Case B: futures pierce L(1 − d) and futures close ≥ L within R (< b), spot low ≥ Ls over the same minutes."""
    out = []
    i = max(a, 0)
    while i < b:
        if F[0, i] and F[2, i] < L * (1 - d):
            ret = next((j for j in range(i, min(i + R, b)) if F[0, j] and F[3, j] >= L), None)
            if ret is not None:
                sl = [int(S[2, k]) for k in range(i, ret + 1) if S[0, k]]
                if sl and min(sl) >= Ls:
                    out.append((i, ret))
                i = (ret if ret is not None else i) + 1
                continue
        i += 1
    return out


def exit_trigger(S, Ls, d, ts, e, x, quick):
    """First minute m in [e, x) with spot close ≥ Ls given a pierce in [ts − R, m]; quick (E2): the latest pierce ≤ m within R − 1."""
    o, l, c = S[0], S[2], S[3]
    last = None
    for k in range(max(ts - R, 0), min(x, S.shape[1])):
        if o[k] and l[k] < Ls * (1 - d):
            last = k
        if k >= e and o[k] and c[k] >= Ls and last is not None and (not quick or k - last <= R - 1):
            return k
    return None


def counterfactual(fills, lots, T, P):
    """Δ engine units of closing every open size at price P at window ms T (fills after T replaced; a lot entered at ≥ T dropped)."""
    delta = 0.0
    for lot, ev in fills.items():
        ent = [f for f in ev if f[0] in ("e1", "e2")]
        if not ent:
            continue
        E, t_ent = ent[0][2], ent[0][1]
        if t_ent >= T:
            delta -= lots.get(lot, 0.0)
            continue
        for role, ms, px, sz in ev:
            if role in ("e1", "e2") or ms < T:
                continue
            delta += sz * (px - P) / E
    return delta


def cmd_flags(out):
    trades = list(csv.DictReader(open(TR)))
    joined = {(r["year"], r["w"], r["cell"], r["sym"], r["sig_min"]): r for r in csv.DictReader(open("/data/tk911/joined.csv"))}
    win = {w: (d, c) for _, w, _, _, _, d, c in N.windows()}
    dumps, fdumps, memo, eng = {}, {}, {}, {}
    rows = []
    for r in trades:
        k = (r["year"], r["w"], r["cell"], r["sym"], r["sig_min"])
        w, cell, sym = r["w"], r["cell"], r["sym"]
        ts, e = int(r["sig_min"]), int(r["entry_min"])
        L, natr, mult = int(r["lvl_px"]), float(r["natr"]), int(r["mult"])
        d = DFRAC * natr
        o = dict(year=r["year"], w=w, cell=cell, sym=sym, sig_min=ts, entry_min=e, day=r["day"], kind=r["kind"], usd=float(r["pnl"]),
                 natr=natr, L=L, listed=r["listed"], sp25=joined[k]["sp25"], sp_nodata=joined[k]["sp_nodata"])
        rows.append(o)
        if r["listed"] != "1":
            continue
        dd, fc = win[w]
        S = arr(f"{LV}/{w}/cache/{sym}.b42", memo)
        F = arr(f"{fc}/{sym}.b42", memo)
        if S is None or F is None:
            continue
        S = S.copy()
        if mult != 1:
            S[:4] = S[:4] * mult
        n = min(S.shape[1], F.shape[1])
        S, F = S[:, :n], F[:, :n]
        # engine trade (exit minute, fills)
        if (w, cell) not in eng:
            tr = {}
            for t, _ in N.trades_of(dd, cell, N.ms(r["t0"]), *[x for x in [y for y in N.windows() if y[1] == w][0][3:5]], w):
                tr[(t["sym"], t["sig_min"])] = t
            fl = collections.defaultdict(lambda: collections.defaultdict(list))
            for q in csv.DictReader(open(f"{dd}/{cell}/short-orders.csv")):
                if q["event"] == "fill":
                    fl[(q["sym"], q["level"], q["sig_ms"])][int(q["lot"])].append((q["role"], int(q["ms"]), int(q["px_e8"]), int(q["size_u"]) / 1e6))
            lots = {(q["sym"], q["level"], q["sig_ms"]): {0: float(q["net1"]), 1: float(q["net2"])} for q in csv.DictReader(open(f"{dd}/{cell}/short-lots.csv"))}
            eng[(w, cell)] = (tr, fl, lots)
        tr, fl, lots = eng[(w, cell)]
        t = tr[(sym, str(ts))]
        x = int(t["exit_min"])
        tk = (t["sym"], t["level"], t["sig_ms"])
        o["exit_min"] = x
        # levels
        cand, born = {}, {}
        if w not in fdumps:
            fdumps[w] = N.load_dump(f"/data/tk908/lv/{w}/g30s.csv")
        fi = [x_ for x_ in alive_info(fdumps[w].get(sym, []), ts) if x_[0] == L]
        fb = min(fi, key=lambda x_: x_[1]) if fi else None
        o["F_born_ago"], o["F_from_ago"] = (ts - fb[1], ts - fb[2]) if fb else ("", "")
        if joined[k]["sp25"] == "1":
            if w not in dumps:
                dumps[w] = N.load_dump(f"{LV}/{w}/s30s.csv")
            ps = [(p * mult, b_, f_) for p, b_, f_ in alive_info(dumps[w].get(sym, []), ts)]
            ps = [x_ for x_ in ps if abs(x_[0] / L - 1) <= MATCH]
            if ps:
                best = min(ps, key=lambda x_: abs(x_[0] / L - 1))
                cand["D1"] = best[0]
                born["D1"] = max(best[1], fb[1] if fb else 0)
                o["S_born_ago"], o["S_from_ago"] = ts - best[1], ts - best[2]
        m60 = [i for i in range(max(ts - 60, 0), ts) if S[3, i] > 0 and F[3, i] > 0]
        if m60:
            cand["D2"] = L * float(np.mean([S[3, i] / F[3, i] for i in m60]))
            born["D2"] = fb[1] if fb else 0
        for D, Ls in cand.items():
            o[f"{D}_Ls"] = Ls
            o[f"{D}_Ls_bp"] = (Ls / L - 1) * 1e4
            for W in WS:
                ep = episodes(S, F, Ls, L, d, ts - W, ts)
                z = [x_ for x_ in ep if x_[0] == "zakol"]
                o[f"{D}_W{W}_held"] = sum(1 for x_ in ep if x_[0] == "held")
                o[f"{D}_W{W}_A"] = len(z)
                o[f"{D}_W{W}_Astrict"] = sum(1 for x_ in z if x_[4] >= 0)
                if z:
                    deep = max(z, key=lambda x_: x_[3])
                    o[f"{D}_W{W}_m"], o[f"{D}_W{W}_m2"] = deep[1], deep[2]
                    o[f"{D}_W{W}_depth_bp"] = deep[3] * 1e4
                    o[f"{D}_W{W}_depth_natr"] = deep[3] / natr
                    o[f"{D}_W{W}_fut_bp"] = deep[4] * 1e4
                    o[f"{D}_W{W}_ago"] = ts - deep[2]
                o[f"{D}_W{W}_B"] = len(fut_zakol(S, F, Ls, L, d, ts - W, ts))
                # amendment: only episodes that start after both levels exist (born) — a закол of an existing level, not its forming bounce
                zb = [x_ for x_ in z if x_[1] > born[D]]
                o[f"{D}_W{W}_Ab"] = len(zb)
                o[f"{D}_W{W}_Abstrict"] = sum(1 for x_ in zb if x_[4] >= 0)
                if zb:
                    db = max(zb, key=lambda x_: x_[3])
                    o[f"{D}_W{W}_bm"], o[f"{D}_W{W}_bm2"] = db[1], db[2]
                    o[f"{D}_W{W}_bdepth_bp"], o[f"{D}_W{W}_bdepth_natr"] = db[3] * 1e4, db[3] / natr
                    o[f"{D}_W{W}_bfut_bp"], o[f"{D}_W{W}_bago"], o[f"{D}_W{W}_bborn"] = db[4] * 1e4, ts - db[2], db[1] - born[D]
            for E, quick in (("E1", False), ("E2", True)):
                m = exit_trigger(S, Ls, d, ts, e, x, quick)
                if m is None or m + 1 >= n or not F[0, m + 1]:
                    o[f"{D}_{E}"] = 0
                    continue
                P = F[0, m + 1] * (1 + SLIP)
                T = (m + 1) * 60000
                o[f"{D}_{E}"] = 1
                o[f"{D}_{E}_m"] = m
                o[f"{D}_{E}_d"] = counterfactual(fl[tk], lots[tk], T, P) * USD
                o[f"{D}_{E}_fut_bp"] = (F[3, m] / L - 1) * 1e4
    keys = []
    for r in rows:
        keys += [c for c in r if c not in keys]
    with open(out, "w", newline="") as f:
        wr = csv.DictWriter(f, fieldnames=keys)
        wr.writeheader()
        wr.writerows(rows)
    print("rows", len(rows), "D1", sum("D1_Ls" in r for r in rows), "D2", sum("D2_Ls" in r for r in rows))



def cmd_gate():
    """Counterfactual gate: closing at the lot-1 entry price right after the lot-1 entry fill must give Δ = −(gross of lot 1) − net of lot 2
    (lot 2 always enters after lot 1). gross of lot 1 = trade gross − gross of lot 2; checked on trades without lot 2 (exact) and with."""
    bad = n = 0
    worst = 0.0
    for _, w, t0, lo, hi, dd, _ in N.windows():
        for cell in N.CELLS:
            fl = collections.defaultdict(lambda: collections.defaultdict(list))
            for q in csv.DictReader(open(f"{dd}/{cell}/short-orders.csv")):
                if q["event"] == "fill":
                    fl[(q["sym"], q["level"], q["sig_ms"])][int(q["lot"])].append((q["role"], int(q["ms"]), int(q["px_e8"]), int(q["size_u"]) / 1e6))
            lots = {(q["sym"], q["level"], q["sig_ms"]): (q["lot2"], {0: float(q["net1"]), 1: float(q["net2"])}) for q in csv.DictReader(open(f"{dd}/{cell}/short-lots.csv"))}
            for t, _ in N.trades_of(dd, cell, N.ms(t0), lo, hi, w):
                tk = (t["sym"], t["level"], t["sig_ms"])
                l2, nets = lots[tk]
                if l2 != "0" or 1 in fl[tk]:
                    continue
                e1 = [f for f in fl[tk][0] if f[0] == "e1"][0]
                d = counterfactual(fl[tk], nets, e1[1] + 1, e1[2])
                g = float(t["gross"])
                n += 1
                err = abs(d + g)
                worst = max(worst, err)
                bad += err > 1e-3
    print(f"gate CF: {n} single-lot trades, {bad} with |Δ + gross| > 0,001 units, worst {worst:.6f}")


if __name__ == "__main__":
    {"flags": cmd_flags, "gate": cmd_gate}[sys.argv[1]](*sys.argv[2:])
