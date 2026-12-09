#!/usr/bin/env python3
"""TK-968 amendment 5 item 7 (Fable D4): the stop-coming model's first fires vs the adverse-move score at the SAME fired-trade count, per year.

  python3 adv_eq.py <frames dir> <q dir with q1-fires.pkl> <out md>

Stop-coming fires = Q1d first fires (cross-year model, θ_q from the training year). Adverse score per frame = mid vs the signal-frame mid, bps
(shorts: up = adverse), on the same frames as Q1d (after the entry, before the exit, not bad; W = up to signal + 3 min, WW = up to the exit).
Equal count: per year the adverse threshold θ is the k-th largest per-trade max over the range, k = the stop-coming fired-trade count of that
cell and year (descriptive: θ is set on the test year's own outcome-blind distribution, not causal). Reported: fired trades, stops / small / wins
among them, of the year's totals, median lead from the first fire to the exit of the fired stops.
Amendment 12 T8 (Fable third pass; print only): the equal-count θ sits at the stop distance (k = 8…54 → 76…233 bps), so its lead is ≈ 0 by construction;
beside it the adverse bps AT the park fire (median over the fired trades) and a comparator matched on it (θ = that median: the trades whose max adverse
over the range ≥ θ; fired · stops · small · wins, median lead).
"""
import collections
import os
import pickle
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import lib968 as L  # noqa: E402

POST = 180_000


def fire_adverse(tau, adv, t_fire):
    """amendment 12 T8: the adverse bps (mid vs the signal-frame mid, shorts: up = adverse) at the frame with τ == t_fire; nan if no such frame in the range."""
    i = int(np.searchsorted(tau, t_fire))
    return float(adv[i]) if i < len(tau) and tau[i] == t_fire else float("nan")


def matched_theta(adv_at_fires):
    """amendment 12 T8: the matched comparator's θ = the median of the adverse bps at the park fires (finite ones); nan if none."""
    fin = [x for x in adv_at_fires if np.isfinite(x)]
    return float(np.median(fin)) if fin else float("nan")


def select_ge(mx, idx, th):
    """trades of idx whose max adverse over the range is finite and ≥ th, in idx order."""
    return [a for a in idx if np.isfinite(th) and np.isfinite(mx[a]) and mx[a] >= th]


def main(d, qd, out):
    F = L.Frames(d)
    T = [j for j, r in enumerate(F.S) if r["ev"] == "trade" and r["src"] == "engine"]
    q1 = pickle.load(open(f"{qd}/q1-fires.pkl", "rb"))
    assert q1["T"] == T, "q1 trade list differs from the frames"
    fires = q1["stopfires"]
    yr = np.array([F.S[j]["yr"] for j in T])
    out_ = np.array([F.S[j]["out"] for j in T])
    tot = {y: collections.Counter(out_[yr == y]) for y in ("2025", "2026")}
    ix = F.ix
    Nn = np.array([float(r["N"]) for r in F.S])
    mid = (1 + F.X[:, ix["bbL_N"]].astype(float) * Nn[F.s] / 1e4) * (1 + F.X[:, ix["spread_bps"]].astype(float) / 2e4)
    mx = {"W": np.full(len(T), -np.inf), "WW": np.full(len(T), -np.inf)}
    first = {"W": {}, "WW": {}}
    per = []
    for a, j in enumerate(T):
        r = F.S[j]
        rr = F.rows(j)
        ok = (F.tau[rr] > r["t"]) & (F.tau[rr] + 4 < (r["exit"] or 0)) & ~F.bad[rr]
        rr = rr[ok]
        k0 = F.at(j, r["t"])
        if k0 < 0 or not len(rr):
            per.append(None)
            continue
        adv = 1e4 * (mid[rr] / mid[k0] - 1)
        per.append((F.tau[rr], adv))
        for rg in ("W", "WW"):
            m = np.ones(len(rr), bool) if rg == "WW" else F.tau[rr] <= r["t"] + POST
            if m.any() and np.isfinite(adv[m]).any():
                mx[rg][a] = np.nanmax(adv[m])
    W = ["# TK-968 — stop-coming fires vs the adverse-move score at the same fired-trade count (amendment 5 item 7, descriptive)\n",
         "Totals (stops / small / wins): " + " · ".join(f"{y} {tot[y]['stop']} / {tot[y]['loss']} / {tot[y]['win']}" for y in ("2025", "2026")) + "\n",
         "| range | set · q | year | stop-coming: fired · stops · small · wins | lead to the exit of fired stops, median s | adverse at the same count: θ bps · "
         "fired · stops · small · wins | lead, median s | 968-B stop-coming fired · stops: exact / warm | "
         "adverse bps at the park fire, median (Fable T8) | matched comparator (θ = that median): fired · stops · small · wins | lead, median s |\n"
         "|---|---|---|---|---|---|---|---|---|---|---|---|"]
    exT = F.exact[T]
    for rg in ("W", "WW"):
        for st in ("N", "A", "T"):
            for q in (2, 5, 10):
                for y in ("2025", "2026"):
                    f = fires.get(("stop", rg, st, q, y))
                    if f is None:
                        continue
                    k = len(f)
                    c = collections.Counter(out_[a] for a in f)
                    ls = [(F.S[T[a]]["exit"] - t) / 1000 for a, t in f.items() if out_[a] == "stop"]
                    ya = np.flatnonzero(yr == y)
                    order = ya[np.argsort(-mx[rg][ya], kind="stable")]
                    sel = [a for a in order[:k] if np.isfinite(mx[rg][a])]
                    th = mx[rg][sel[-1]] if sel else float("nan")
                    ca = collections.Counter(out_[a] for a in sel)

                    def lead(sel_, th_):
                        la_ = []
                        for a in sel_:
                            if out_[a] != "stop":
                                continue
                            tau, adv = per[a]
                            m = (tau <= F.S[T[a]]["t"] + POST) if rg == "W" else np.ones(len(tau), bool)
                            hit = np.flatnonzero(m & (adv >= th_))
                            if len(hit):
                                la_.append((F.S[T[a]]["exit"] - tau[hit[0]]) / 1000)
                        return float(np.median(la_)) if la_ else float("nan")
                    la = lead(sel, th)
                    # amendment 12 T8: the adverse bps at the park fire (median) and the comparator matched on it (θ = that median)
                    adv_f = [fire_adverse(per[a][0], per[a][1], t) for a, t in f.items() if per[a] is not None]
                    thm = matched_theta(adv_f)
                    selm = select_ge(mx[rg], ya, thm)
                    cm = collections.Counter(out_[a] for a in selm)
                    W.append(f"| {rg} | {st} · {q} % | {y} | {k} · {c['stop']} of {tot[y]['stop']} · {c['loss']} · {c['win']} | "
                             f"{np.median(ls):.0f} | {th:.1f} · {len(sel)} · {ca['stop']} of {tot[y]['stop']} · {ca['loss']} · {ca['win']} | "
                             f"{la:.0f} | " + " / ".join(
                                 f"{nm} {sum(1 for a in f if exT[a] == e)} · {sum(1 for a in f if exT[a] == e and out_[a] == 'stop')} of "
                                 f"{int(((yr == y) & (exT == e) & (out_ == 'stop')).sum())}" for nm, e in (("exact", True), ("warm", False)))
                             + f" | {thm:.1f} (defined at {sum(1 for x in adv_f if np.isfinite(x))} of {k} fires) | {len(selm)} · {cm['stop']} of {tot[y]['stop']} · "
                             f"{cm['loss']} · {cm['win']} | {lead(selm, thm):.0f} |")
    open(out, "w").write("\n".join(W) + "\n")
    print("\n".join(W))


if __name__ == "__main__":
    main(*sys.argv[1:4])
