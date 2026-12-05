#!/usr/bin/env python3
"""TK-865 phase 2: static tape simulator of the FAR PART of a lot (short) — rules of the far part on the real tape, vs the base final leg.

  /data/tk592/venv/bin/python farsim.py <out dir> [gate|grid|placebo]

The far part = the half of the lot (100 − q = 50 %) that the base leaves to the trail / return / stop; in the base every lot's final leg is ≥ this half (takes fill at most 50 % of the lot).
Rules of the far part (causal, tick by tick, frame = real price of a short; the same order as `Pos::on_trade_inner`):
  stop      price ≥ S (the lot's hard stop, +2.5 % of the entry), tightened by the trail / break-even;
  far take  price strictly below X (maker, at X);
  trail     armed when the extreme low is ≥ a below the entry; exit price ≥ low + rr (a, rr in NATR; a = 0 — off);
  return    after the touch (a trade ≤ level) a trade ≥ level·(1 + rf) closes (rf < 0 — off);
  time      T minutes after the entry; stall: no new low for τ minutes while in profit; be: after the low is B NATR below the entry the stop moves to the entry.
Exit = the trigger trade price (+1 bp slip for the market exits); latency 4 ms and the exit-side rule are not modelled (gate `gate`: base-like rules on the lots without takes vs the engine).
"""
from __future__ import annotations

import csv
import os
import sys

import numba as nb
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dissect as D  # noqa: E402

E8 = 1e8
FEE_T, FEE_M, REFUND = 3.5e-4, 1.4e-4, 0.9
SLIP = 1e-4
KIND = {0: "none", 1: "stop", 2: "x", 3: "trail", 4: "rt", 5: "time", 6: "stall", 7: "be", 8: "end"}


@nb.njit(cache=True)
def fill(t, px, bm, i, lat):
    """index of the first exit-side trade (bm False: a short exits by a buy) with t >= t[i] + lat; the last trade if there is none."""
    n = len(px)
    due = t[i] + lat
    for j in range(i, n):
        if t[j] >= due and not bm[j]:
            return j
    return n - 1


@nb.njit(cache=True)
def far_exit(t, px, bm, ent_ms, e_ref, nat, lvl, S, X, a, rr, rf, T_ms, tau_ms, be_nat, lat, touched0):
    """-> (index of the exit trade, exit price e8 (float), kind code). t, px, bm: trades strictly after the entry (px int64 e8; bm — buyer is the maker = the seller aggressor).
    A market exit triggered by trade i is filled by the first buyer-aggressor trade with t ≥ t[i] + lat (the engine's `latx`, rule `xs`), +1 bp slip."""
    n = len(px)
    low = 1e30
    touched = touched0       # TK-787 (`rp`): a trade beyond the level between the signal and the fill counts as a touch (entry price at / beyond the level)
    trail = 1e30
    be_px = 1e30
    stop = S
    skind = 1
    last_new = ent_ms
    for i in range(n):
        p = float(px[i])
        if p >= stop:
            j = fill(t, px, bm, i, lat)
            return j, float(px[j]) * (1.0 + SLIP), skind
        if X > 0.0 and p < X:
            return i, X, 2
        if p < low:
            low = p
            last_new = t[i]
            if a > 0.0 and e_ref - low >= a * nat:
                tr = low + rr * nat
                if tr < trail:
                    trail = tr
            if be_nat > 0.0 and e_ref - low >= be_nat * nat:
                be_px = e_ref
            stop, skind = S, 1
            if be_px < stop:
                stop, skind = be_px, 7
            if trail < stop:
                stop, skind = trail, 3
        if not touched and p <= lvl:
            touched = True
        k = 0
        if rf >= 0.0 and touched and p >= lvl * (1.0 + rf):
            k = 4
        elif T_ms > 0 and t[i] - ent_ms >= T_ms:
            k = 5
        elif tau_ms > 0 and low < e_ref and t[i] - last_new >= tau_ms:
            k = 6
        if k > 0:
            j = fill(t, px, bm, i, lat)
            return j, float(px[j]) * (1.0 + SLIP), k
    return n - 1, float(px[n - 1]) * (1.0 + SLIP), 8


def cfg(**k):
    d = dict(X=0.0, a=0.0, rr=0.0, rf=0.002, T=0.0, tau=0.0, be=0.0, name="")
    d.update(k)
    return d


def run_cfg(c, t, px, bm, ent_ms, e_ref, nat, lvl, S, touched0):
    X = e_ref - c["X"] * nat if c["X"] > 0 else 0.0           # nat — absolute price of 1 NATR
    return far_exit(t, px, bm, np.int64(ent_ms), e_ref, nat, lvl, S, X, c["a"], c["rr"], c["rf"], np.int64(c["T"] * 60000), np.int64(c["tau"] * 60000), c["be"], np.int64(4), touched0)


def main(out, mode):
    its, Dd = D.items()
    grid = GRID if mode == "grid" else (GRID2 if mode == "grid2" else ([cfg(name="gate: base-like (rt 0.2 %, stop)")] if mode == "gate" else []))
    rows = []
    placebo = []
    for ti, x in enumerate(its, 1):
        L = D.lots_of(x)
        e0 = min(d["entry"][0] for d in L.values())
        a0 = (e0 - D.H_MS) if mode == "placebo" else min(e0, x["sig"] + 1) - 1
        t, px, bm = D.tape(x["agg"], x["sym"], a0, e0 + D.H_MS * (2 if mode == "placebo" else 1))
        for j, d in sorted(L.items()):
            ems, epx, N = d["entry"]
            tp = d["takes_px"]
            tp1, tp8 = tp[0], tp[-1]
            e_ref = (5.0 * tp1 - tp8) / 4.0
            u = (tp1 - tp8) / (5.0 * tp1 - tp8)
            nat = u * e_ref
            S = float(d["stop_px"])
            lvl = (x["lvl"] or 0.0) * E8
            pre = (t > x["sig"]) & (t <= ems)
            touched0 = bool(lvl > 0 and np.any(px[pre] <= lvl))      # TK-787: a trade beyond the level between the signal and the fill is a touch
            m = t > ems
            tt, pp, bb = t[m], px[m], bm[m]
            base = d["exit"]
            xms, xpx, xsz, xk = base if base else (ems, epx, 0, "takes")
            base_info = dict(trade=ti, lot=j, sym=x["sym"], month=D.B.day_of(x["ent"])[:7], ent_ms=ems, N=N / 1e6, takes=len(d["takes_fill"]), kind=xk, exit_ms=xms, exit_px=xpx, exit_sz=xsz / 1e6,
                             e_px=epx, natr_pct=u * 100)
            if mode != "placebo":
                for ci, c in enumerate(grid):
                    i, xp, k = run_cfg(c, tt, pp, bb, ems, e_ref, nat, lvl, S, touched0)
                    rows.append(dict(base_info, cfg=ci, kind_far=KIND[k], far_ms=int(tt[i]), far_px=xp, far_s=(int(tt[i]) - ems) / 1000))
            else:
                for sh in (-24, -12, 12, 24):
                    s_ms = ems + sh * 3_600_000
                    mm = (t > s_ms) & (t <= s_ms + D.H_MS)
                    if mm.sum() < 50:
                        continue
                    t2, p2, b2 = t[mm], px[mm], bm[mm]
                    e2 = float(p2[0])
                    for X in (5.0, 10.0, 15.0, 20.0):
                        S2 = e2 * 1.025
                        i, xp, k = run_cfg(cfg(X=X, rf=-1.0), t2, p2, b2, s_ms, e2, nat, 0.0, S2, False)
                        placebo.append(dict(trade=ti, lot=j, shift=sh, X=X, kind=KIND[k], gross=1.0 - xp / e2, nat_pct=u * 100))
        if ti % 100 == 0:
            print(ti, len(rows), len(placebo), flush=True)
    os.makedirs(out, exist_ok=True)
    if rows:
        with open(f"{out}/far_{mode}.csv", "w", newline="") as f:
            w = csv.DictWriter(f, list(rows[0].keys()))
            w.writeheader()
            w.writerows(rows)
        with open(f"{out}/grid_{mode}.csv", "w", newline="") as f:
            w = csv.DictWriter(f, ["cfg"] + list(cfg().keys()))
            w.writeheader()
            for ci, c in enumerate(grid):
                w.writerow(dict(cfg=ci, **c))
    if placebo:
        with open(f"{out}/placebo.csv", "w", newline="") as f:
            w = csv.DictWriter(f, list(placebo[0].keys()))
            w.writeheader()
            w.writerows(placebo)


def build_grid():
    g = []
    for X in (5.0, 10.0, 15.0, 20.0, 25.0):
        for rf in (-1.0, 0.002):
            g.append(cfg(X=X, rf=rf, name=f"hold X{X:g} rf{'off' if rf < 0 else rf}"))
    for X in (10.0, 15.0, 20.0):
        for a in (2.0, 3.0, 4.0):
            for rr in (2.0, 3.0, 4.0, 6.0):
                g.append(cfg(X=X, a=a, rr=rr, rf=0.002, name=f"trail a{a:g} rr{rr:g} X{X:g}"))
        for T in (15, 30, 60, 120, 240):
            g.append(cfg(X=X, T=T, rf=0.002, name=f"time {T}m X{X:g}"))
        for tau in (10, 20, 30):
            g.append(cfg(X=X, tau=tau, rf=0.002, name=f"stall {tau}m X{X:g}"))
        for be in (2.0, 3.0, 4.0):
            g.append(cfg(X=X, be=be, rf=0.002, name=f"be {be:g} X{X:g}"))
        for rf in (0.005, 0.01, 0.02):
            g.append(cfg(X=X, rf=rf, name=f"rt depth {rf} X{X:g}"))
    # no far take: pure fallback exits
    for a, rr in ((2.0, 2.0), (3.0, 4.0), (4.0, 6.0)):
        g.append(cfg(a=a, rr=rr, rf=0.002, name=f"trail only a{a:g} rr{rr:g}"))
    return g


def build_grid2():
    """the fallbacks with the return rule relaxed (rt off or 2 % above the level) — with the base 0.2 % return the far part is closed by it in 70–90 % of the lots and the fallbacks never act"""
    g = []
    for rf in (-1.0, 0.02):
        tag = "rt off" if rf < 0 else "rt 2%"
        for X in (10.0, 15.0, 20.0):
            for a, rr in ((2.0, 3.0), (2.0, 4.0), (3.0, 4.0), (3.0, 6.0), (4.0, 6.0)):
                g.append(cfg(X=X, a=a, rr=rr, rf=rf, name=f"{tag} trail a{a:g} rr{rr:g} X{X:g}"))
            for T in (30, 60, 120, 240, 480):
                g.append(cfg(X=X, T=T, rf=rf, name=f"{tag} time {T}m X{X:g}"))
            for tau in (10, 20, 30, 60):
                g.append(cfg(X=X, tau=tau, rf=rf, name=f"{tag} stall {tau}m X{X:g}"))
            for be in (2.0, 3.0, 4.0):
                g.append(cfg(X=X, be=be, rf=rf, name=f"{tag} be {be:g} X{X:g}"))
        for a, rr in ((2.0, 3.0), (3.0, 4.0), (4.0, 6.0)):
            g.append(cfg(a=a, rr=rr, rf=rf, name=f"{tag} trail only a{a:g} rr{rr:g}"))
        for T in (60, 240):
            g.append(cfg(T=T, rf=rf, name=f"{tag} time only {T}m"))
        g.append(cfg(rf=rf, name=f"{tag} stop only"))
    return g


GRID = build_grid()
GRID2 = build_grid2()

if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "grid")
