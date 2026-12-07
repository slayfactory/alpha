#!/usr/bin/env python3
"""TK-933 (prereg PS-1204): spot «закол» on ticks (pierce below L_s by δ, return ≥ L_s within R s) as a cancel predictor of the futures short.

  python3 tick_wick.py gate <out.txt>                 Gate T: spot tick minute low / close vs the TK-911 spot 1m cache (40 D2 trades, seed 933)
  python3 tick_wick.py scan <uni.csv> <ev.csv> [jobs] one universe row per trade × D; one event row per trade × D × δ × R × window (PRE / X60 / XT)

Inputs (read-only): /data/tk911/trades.csv, /data/tk932/flags.csv (D1_Ls / D2_Ls, natr, exit_min), engine trades / fills (nested.windows()),
spot ticks /data/spot/tick-store, futures ticks /data/tk901 + /data/p42-tk599 tick stores. Money = engine net × 5.
"""
import collections
import csv
import os
import random
import sys
from multiprocessing import Pool

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
for sub in ("..", "../tk908", "../tk911", "../tk932"):
    sys.path.insert(0, os.path.normpath(os.path.join(HERE, sub)))
import bars42 as B  # noqa: E402
import nested as N  # noqa: E402
import tick as TK  # noqa: E402
import wick as WK  # noqa: E402

MIN = 60_000
PRE_S = 60_000         # window start: t_s − 60 s
X60 = 60_000           # X60 end: t_s + 60 s
LAT = 200              # exit latency ms
SLIP = 1e-4
USD = 5.0
DELTAS = [("5bp", None), ("0.1N", 0.1)]
RS = [5_000, 30_000, 60_000]


def load_trades():
    tr = {(r["year"], r["w"], r["cell"], r["sym"], r["sig_min"]): r for r in csv.DictReader(open("/data/tk911/trades.csv"))}
    out = []
    for f in csv.DictReader(open("/data/tk932/flags.csv")):
        if f["listed"] != "1":
            continue
        t = tr[(f["year"], f["w"], f["cell"], f["sym"], f["sig_min"])]
        f["spot"], f["mult"], f["t0"] = t["spot"], t["mult"], t["t0"]
        out.append(f)
    return out


def engine():
    """(w, cell) → (trades by (sym, sig_min), fills by trade key, lot nets by trade key)."""
    eng = {}
    for _, w, t0, lo, hi, d, _ in N.windows():
        for cell in N.CELLS:
            tr = {(t["sym"], t["sig_min"]): t for t, _ in N.trades_of(d, cell, N.ms(t0), lo, hi, w)}
            fl = collections.defaultdict(lambda: collections.defaultdict(list))
            for q in csv.DictReader(open(f"{d}/{cell}/short-orders.csv")):
                if q["event"] == "fill":
                    fl[(q["sym"], q["level"], q["sig_ms"])][int(q["lot"])].append((q["role"], int(q["ms"]), int(q["px_e8"]), int(q["size_u"]) / 1e6))
            lots = {(q["sym"], q["level"], q["sig_ms"]): {0: float(q["net1"]), 1: float(q["net2"])} for q in csv.DictReader(open(f"{d}/{cell}/short-lots.csv"))}
            eng[(w, cell)] = (tr, {k: {a: list(b) for a, b in v.items()} for k, v in fl.items()}, lots)
    return eng


def runs(T, P, Ls):
    """Below-runs of spot trades: list of (i0, i1) index ranges with P < Ls; i1 exclusive (P[i1] ≥ Ls or end)."""
    below = P < Ls
    if not below.any():
        return []
    d = np.diff(np.r_[0, below.astype(np.int8), 0])
    st, en = np.nonzero(d == 1)[0], np.nonzero(d == -1)[0]
    return list(zip(st.tolist(), en.tolist()))


def last_le(T, P, t):
    i = np.searchsorted(T, t, "right") - 1
    return float(P[i]) if i >= 0 else float("nan")


def one(job):
    out_u, out_e = [], []
    ft, st = {}, {}
    for r, fills, lots in job:
        sym, spot, mult = r["sym"], r["spot"], int(r["mult"])
        base = N.ms(r["t0"])
        ts, te, tx = base + int(r["sig_ms"]), base + int(r["entry_ms"]), base + int(r["exit_ms"])
        L, natr = float(r["L"]), float(r["natr"])
        F = ft.setdefault(sym, TK.Tape("fut", sym)).span(ts - 60 * MIN, tx + 5_000)
        S = st.setdefault(spot, TK.Tape("spot", spot)).span(ts - 60 * MIN, tx + 1)
        key = dict(year=r["year"], w=r["w"], cell=r["cell"], sym=sym, sig_min=r["sig_min"], day=r["day"], kind=r["kind"], usd=r["usd"], natr=natr,
                   ts=ts, te=te, tx=tx)
        nod = F is None or S is None or not len(F[0]) or not len(S[0])
        for D in ("D1", "D2"):
            if not r.get(f"{D}_Ls"):
                continue
            Ls = float(r[f"{D}_Ls"])
            out_u.append(dict(key, D=D, Ls=Ls, L=L, notick=int(nod)))
            if nod:
                continue
            sT, sP = S[0], S[1].astype(np.float64) * mult
            fT, fP = F[0], F[1].astype(np.float64)
            rr = runs(sT, sP, Ls)
            for dn, frac in DELTAS:
                dl = 5e-4 if frac is None else frac * natr
                thr = Ls * (1 - dl)
                ep = []
                for i0, i1 in rr:
                    k = np.nonzero(sP[i0:i1] < thr)[0]
                    if not len(k):
                        continue
                    ip = i0 + int(k[0])
                    tp = int(sT[ip])
                    if tp < ts - PRE_S:
                        continue
                    tup = int(sT[i1]) if i1 < len(sT) else None
                    j = i0 + int(np.argmin(sP[i0:i1]))
                    td = int(sT[i0])
                    a, b = np.searchsorted(fT, td, "left"), np.searchsorted(fT, tup if tup is not None else td, "right")
                    fmin = float(fP[a:b].min()) if b > a else last_le(fT, fP, td)
                    ep.append(dict(td=td, tp=tp, tup=tup, tw=int(sT[j]), low=float(sP[j]), depth=(Ls - float(sP[j])) / Ls, fut=fmin / L - 1))
                for R in RS:
                    zk = [e for e in ep if e["tup"] is not None and e["tup"] - e["tp"] <= R]
                    held = [e for e in ep if e["tp"] < te and (e["tup"] is None or e["tup"] - e["tp"] > R)]
                    for win in ("PRE", "X60", "XT"):
                        if win == "PRE":
                            g = [e for e in zk if e["tup"] < te]
                        else:
                            hi = min(ts + X60, tx) if win == "X60" else tx
                            g = [e for e in zk if te <= e["tup"] < hi]
                        if not g:
                            continue
                        e = min(g, key=lambda x: x["tup"]) if win != "PRE" else max(g, key=lambda x: x["depth"])
                        o = dict(key, D=D, delta=dn, R=R // 1000, win=win, n_ep=len(g), held_pre=len(held), Ls=Ls, L=L,
                                 tp_rel=e["tp"] - ts, tup_rel=e["tup"] - ts, dur=e["tup"] - e["tp"], below_ms=e["tup"] - e["td"], tw=e["tw"],
                                 depth_bp=e["depth"] * 1e4, depth_natr=e["depth"] / natr, fut_bp=e["fut"] * 1e4, Ls_bp=(Ls / L - 1) * 1e4)
                        if win != "PRE":
                            T = e["tup"] + LAT
                            px = last_le(fT, fP, T)
                            o["exit_px_bp"] = (px / L - 1) * 1e4
                            o["d"] = WK.counterfactual(fills, lots, T - base, px * (1 + SLIP)) * USD
                        out_e.append(o)
    return out_u, out_e


def cmd_scan(uo, eo, jobs=3):
    rows = load_trades()
    eng = engine()
    by = collections.defaultdict(list)
    for r in rows:
        tr, fl, lots = eng[(r["w"], r["cell"])]
        t = tr[(r["sym"], r["sig_min"])]
        r["sig_ms"], r["entry_ms"], r["exit_ms"] = t["sig_ms"], t["entry_ms"], t["exit_ms"]
        tk = (t["sym"], t["level"], t["sig_ms"])
        by[r["sym"]].append((r, fl.get(tk, {}), lots[tk]))
    with Pool(int(jobs)) as p:
        res = p.map(one, list(by.values()), chunksize=1)
    U = [x for u, _ in res for x in u]
    E = [x for _, e in res for x in e]
    for path, data in ((uo, U), (eo, E)):
        keys = []
        for x in data:
            keys += [c for c in x if c not in keys]
        with open(path, "w", newline="") as f:
            wr = csv.DictWriter(f, fieldnames=keys)
            wr.writeheader()
            wr.writerows(data)
    print("universe", len(U), "no tick", sum(u["notick"] for u in U), "events", len(E))


def cmd_gate(out):
    rows = [r for r in load_trades() if r.get("D2_Ls")]
    rng = random.Random(933)
    pick = rng.sample(rows, 40)
    win = {w: c for _, w, *_, c in N.windows()}
    good = tot = nt = 0
    lines = []
    for r in pick:
        sym, spot, mult = r["sym"], r["spot"], int(r["mult"])
        base = N.ms(r["t0"])
        ts = int(r["sig_min"])
        S = B.load_full(f"/data/tk911/lv/{r['w']}/cache/{sym}.b42")[1]
        tp = TK.Tape("spot", spot).span(base + (ts - 60) * MIN, base + ts * MIN)
        if tp is None or not len(tp[0]):
            nt += 1
            lines.append(f"{sym} {r['w']} {ts}: no tick")
            continue
        T, P = tp[0], tp[1].astype(np.int64) * mult
        g = n = 0
        for m in range(ts - 60, ts):
            a, b = np.searchsorted(T, base + m * MIN), np.searchsorted(T, base + (m + 1) * MIN)
            if b <= a or not S[0, m]:
                continue
            n += 1
            g += int(P[a:b].min()) == int(S[2, m] * mult) and int(P[b - 1]) == int(S[3, m] * mult)
        good, tot = good + g, tot + n
        lines.append(f"{sym} {r['w']} {ts}: {g}/{n}")
    msg = f"gate T: {good}/{tot} minutes equal ({good / max(tot, 1):.4f}), trades without ticks {nt}/40 → {'PASS' if good >= 0.95 * tot else 'FAIL'}"
    open(out, "w").write("\n".join(lines + [msg]) + "\n")
    print(msg)


if __name__ == "__main__":
    {"scan": cmd_scan, "gate": cmd_gate}[sys.argv[1]](*sys.argv[2:])
