#!/usr/bin/env python3
"""TK-968 P-3 (amendment 11, Fable fable-all 3.2): the rows of the engine batch eng3 (file `P42_XE`: cell,sym,sig_ms,t_ms; epoch ms; t = the decision moment,
the engine adds `lat` = 4 ms) and its variants file. Base c5n = K5N two lots (K1 = e2 0 is not used here: neither action touches the entry).

Row cells (the key of the variant picks the action):
  301…312  stop-be: the first stop-coming fire (q1 `stopfires`, set N / A × range W / W ∪ W+ × q 2 / 5 / 10 %, label stop; cross-year model, θ_q of the
           training year) → `xbe` (the stop of every lot open at t + lat moves to its own entry price)                                         t = τ
           301 + range · 6 + set · 3 + q, range W = 0 / WW = 1, set N = 0 / A = 1, q 2 / 5 / 10 = 0 / 1 / 2
  321…332  side: the adverse-move rule at the SAME fired-trade count per year (`adv_eq.py`: score = mid vs the signal-frame mid, bps, up = adverse; θ = the
           k-th largest per-trade max over the range, k = the fired count of cell − 20 in that year; first frame with score ≥ θ; descriptive: θ from the
           test year's own outcome-blind distribution) → `xbe`                                                                                   t = τ
  341…352  add-on: x2 `x2m=3 x2f=50` (an extra lot of 50 % of lot 1 at the row, i.e. ×1,5 of the position) at entry + 60 s / 180 s on base trades that have NO
           stop-coming fire (set N / A, range W, q 2 / 5 / 10 %) with τ ≤ that moment AND mid < the base entry price (short in profit) at the last good
           frame with entry < τ ≤ the moment, age ≤ 2 s                                                                                              t = entry + delay
           341 + delay · 6 + set · 3 + q, delay 60 s = 0 / 180 s = 1
  361, 362 side: the same add-on without the fire condition (in profit only), delay 60 s / 180 s                                                      t = entry + delay
  401…490  grid (null machinery, as cells.py 101…189): signal + 5, 10, … 180 s, then 210, 240, … 1 800 s, every trade → `xbe`
  501…590  the same grid → x2 `x2m=3 x2f=50`
Variants: c5n, v<key><cell> (key xbe / x2; the stop-be cells, the twins and the grid run under `xbm=1`: a lot at or beyond its entry at the first print after the arrival drops the
row), and the side variants `vxba301…312` = the same rows 301…312 WITHOUT the mode (all fires armed: the exit `xx` at the fire for lots beyond their entry).

  python3 cells3.py <feature dir> <q dir with q1-fires.pkl> <out dir> [<grid dir>]   (srv; PYTHONPATH = /data/tk968/code/tk955; lib968 / cells next to this file)
  with a grid dir the stop-be grid 401…490 goes there (a separate batch, run only if the gate of `q3c.py gate` passes — amendment 11c); without it everything goes to <out dir>
"""
import collections
import json
import os
import pickle
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib968 as L  # noqa: E402
from cells import C5N, GRID, LAT, POST, base_trades  # noqa: E402

SB0, ADV0, AD0, ADP0, GSB0, GAD0 = 301, 321, 341, 361, 401, 501
SETS2 = ("N", "A")
QS = (2, 5, 10)
DELAYS = (60_000, 180_000)
FRAME_AGE_MS = 2_000  # the mid of the add-on condition: the last good frame no older than this (frames come every 250 ms; bad runs can be longer)
YEARS = ("2025", "2026")
ACT = {"stopbe": ("xbe", " xbm=1"), "stopbe-adv": ("xbe", " xbm=1"), "grid-xbe": ("xbe", " xbm=1"),  # critic on PS-1291 FIX 1: the stop-be cells under the mode xbm=1
       "addon": ("x2", " x2m=3 x2f=50"), "addon-profit": ("x2", " x2m=3 x2f=50"), "grid-addon": ("x2", " x2m=3 x2f=50")}


def main(d, qd, outd, gridd=None):
    os.makedirs(outd, exist_ok=True)
    F = L.Frames(d)
    S = F.S
    ix = F.ix
    T = [j for j, r in enumerate(S) if r["ev"] == "trade" and r["src"] == "engine"]
    q1 = pickle.load(open(f"{qd}/q1-fires.pkl", "rb"))
    assert q1["T"] == T and q1["keys"] == [(S[j]["sym"], S[j]["t"]) for j in T], "q1 trade list differs from the feature pass"
    B = base_trades()
    sig = {j: S[j]["t"] for j in T}
    sym = {j: S[j]["sym"] for j in T}
    ent = {j: B[(sym[j], sig[j])] for j in T if (sym[j], sig[j]) in B}
    yr = {j: S[j]["yr"] for j in T}
    fires = q1["stopfires"]
    rows, names, seen = [], {}, set()
    Nn = np.array([float(r["N"]) for r in S])
    Lp = np.array([float(r["L"]) for r in S])
    absmid = Lp[F.s] * (1 + F.X[:, ix["bbL_N"]].astype(float) * Nn[F.s] / 1e4) * (1 + F.X[:, ix["spread_bps"]].astype(float) / 2e4)  # the price of the frame (as cells.py `mid`)

    def add(cell, j, t, name, fam):
        if (cell, j) in seen:
            raise SystemExit(f"repeated row cell {cell} setup {j}")
        seen.add((cell, j))
        rows.append((cell, sym[j], sig[j], int(t)))
        names.setdefault(cell, dict(name=name, fam=fam))

    # 301…312 stop-be at the stop-coming fires; the fired count per cell and year is the count of the adverse twin; the adverse move at the fire (frame mid vs the base entry price, bps,
    # up = against the short) is the mechanism line of the gate (amendment 11c)
    fired, fire_adv = {}, {}
    for ri, rng in enumerate(("W", "WW")):
        for si, st in enumerate(SETS2):
            for qi, q in enumerate(QS):
                c = SB0 + ri * 6 + si * 3 + qi
                nm = f"stop-be · stop coming · {'W' if rng == 'W' else 'W ∪ W+'} · set {st} · q {q} %"
                names.setdefault(c, dict(name=nm, fam="stopbe"))
                for yy in YEARS:
                    f = fires[("stop", rng, st, q, yy)]
                    fired[(c, yy)] = len(f)
                    av = []
                    for a, tau in f.items():
                        add(c, T[a], tau, nm, "stopbe")
                        i_ = F.at(T[a], tau)
                        if T[a] in ent and i_ >= 0 and np.isfinite(absmid[i_]):
                            av.append(1e4 * (absmid[i_] / ent[T[a]]["px"] - 1))
                    fire_adv[(c, yy)] = (len(av), float(np.median(av)) if av else float("nan"))
    # 321…332 the adverse-move twin at the same fired count (adv_eq.py)
    mid = (1 + F.X[:, ix["bbL_N"]].astype(float) * Nn[F.s] / 1e4) * (1 + F.X[:, ix["spread_bps"]].astype(float) / 2e4)  # mid ÷ L (as adv_eq.py)
    adv_t, adv_v, mx = {}, {}, {"W": np.full(len(T), -np.inf), "WW": np.full(len(T), -np.inf)}
    for a, j in enumerate(T):
        r = S[j]
        rr = F.rows(j)
        rr = rr[(F.tau[rr] > r["t"]) & (F.tau[rr] + 4 < (r["exit"] or 0)) & ~F.bad[rr]]
        k0 = F.at(j, r["t"])
        if k0 < 0 or not len(rr):
            continue
        adv_t[a], adv_v[a] = F.tau[rr], 1e4 * (mid[rr] / mid[k0] - 1)
        for rg in ("W", "WW"):
            m = np.ones(len(rr), bool) if rg == "WW" else F.tau[rr] <= r["t"] + POST
            if m.any() and np.isfinite(adv_v[a][m]).any():
                mx[rg][a] = np.nanmax(adv_v[a][m])
    yarr = np.array([yr[j] for j in T])
    theta = {}
    for ri, rng in enumerate(("W", "WW")):
        for si, st in enumerate(SETS2):
            for qi, q in enumerate(QS):
                c = SB0 + ri * 6 + si * 3 + qi + (ADV0 - SB0)
                nm = f"stop-be · adverse move at the same fired count · {'W' if rng == 'W' else 'W ∪ W+'} · twin of {c - (ADV0 - SB0)}"
                names.setdefault(c, dict(name=nm, fam="stopbe-adv"))
                for yy in YEARS:
                    k = fired[(c - (ADV0 - SB0), yy)]
                    ya = np.flatnonzero(yarr == yy)
                    order = ya[np.argsort(-mx[rng][ya], kind="stable")]
                    sel = [a for a in order[:k] if np.isfinite(mx[rng][a])]
                    th = mx[rng][sel[-1]] if sel else float("nan")
                    theta[(c, yy)] = (k, len(sel), float(th))
                    for a in sel:
                        tau, v = adv_t[a], adv_v[a]
                        m = (tau <= S[T[a]]["t"] + POST) if rng == "W" else np.ones(len(tau), bool)
                        hit = np.flatnonzero(m & (v >= th))
                        add(c, T[a], tau[hit[0]], nm, "stopbe-adv")
    # 341…352 add-on after the entry on trades with no stop-coming fire yet and in profit; 361 / 362 the same without the fire condition
    stats = collections.Counter()
    age = []

    def profit_frame(j, t):
        """the last good frame with entry < τ ≤ t, age ≤ FRAME_AGE_MS, mid < the base entry price (a short in profit); None otherwise."""
        i = F.at(j, t)
        if i < 0 or F.tau[i] <= ent[j]["entry"] or t - F.tau[i] > FRAME_AGE_MS or not np.isfinite(absmid[i]):
            return None
        age.append(int(t - F.tau[i]))
        return bool(absmid[i] < ent[j]["px"])

    for di, dl in enumerate(DELAYS):
        pr = {}  # the in-profit decision per trade (same for every set / q of this delay)
        for a, j in enumerate(T):
            if j not in ent or not ent[j]["entry"] + dl + LAT < ent[j]["exit"]:
                continue
            pr[a] = profit_frame(j, ent[j]["entry"] + dl)
            stats[(di, "open")] += 1
            stats[(di, "frame")] += pr[a] is not None
            stats[(di, "profit")] += bool(pr[a])
        c = ADP0 + di
        nm = f"add-on ×1,5 at entry + {dl // 1000} s · in profit only (no fire condition)"
        names.setdefault(c, dict(name=nm, fam="addon-profit"))
        for a, p_ in pr.items():
            if p_:
                add(c, T[a], ent[T[a]]["entry"] + dl, nm, "addon-profit")
        for si, st in enumerate(SETS2):
            for qi, q in enumerate(QS):
                c = AD0 + di * 6 + si * 3 + qi
                nm = f"add-on ×1,5 at entry + {dl // 1000} s · no stop-coming fire (set {st}, W, q {q} %) · in profit"
                names.setdefault(c, dict(name=nm, fam="addon"))
                for a, p_ in pr.items():
                    j = T[a]
                    tf = fires[("stop", "W", st, q, yr[j])].get(a)
                    if p_ and (tf is None or tf > ent[j]["entry"] + dl):
                        add(c, j, ent[j]["entry"] + dl, nm, "addon")
    # 401…490 / 501…590 grids (90 delays)
    for g, dm in enumerate(GRID):
        for c0, fam, nm in ((GSB0, "grid-xbe", "grid · xbe at signal + "), (GAD0, "grid-addon", "grid · add-on at signal + ")):
            names.setdefault(c0 + g, dict(name=f"{nm}{dm // 1000} s", fam=fam, delay_ms=dm))
            for j in T:
                add(c0 + g, j, sig[j] + dm, "", fam)
    # amendment 11c (Fable T2, critic): the stop-be grid 401…490 is a SEPARATE batch (`gridd`, root eng3g) — it runs only when the gate finds a stop-be cell with >= 20 effective rows in both years
    isg = lambda c: gridd is not None and GSB0 <= c < GSB0 + len(GRID)  # noqa: E731
    for dd, pick in ((outd, lambda c: not isg(c)), (gridd, isg)):
        if dd is None:
            continue
        os.makedirs(dd, exist_ok=True)
        with open(f"{dd}/xe.csv", "w") as fo:
            fo.write("cell,sym,sig_ms,t_ms\n")
            for r in rows:
                if pick(r[0]):
                    fo.write("%d,%s,%d,%d\n" % r)
    var, gvar, vmap = [f"c5n {C5N}"], [f"c5n {C5N}"], {}
    for c, v in sorted(names.items()):
        key, extra = ACT[v["fam"]]
        nm = f"v{key}{c}"
        (gvar if isg(c) else var).append(f"{nm} {C5N} {key}={c}{extra}")
        vmap[nm] = dict(cell=c, key=key, fam=v["fam"], name=v["name"])
        if v["fam"] == "stopbe":  # the all-fires side variant (xbm off)
            var.append(f"vxba{c} {C5N} xbe={c}")
            vmap[f"vxba{c}"] = dict(cell=c, key="xbe", fam="stopbe-all", name=v["name"] + " · all fires (xbm 0)")
    open(f"{outd}/cells.txt", "w").write("\n".join(var) + "\n")
    if gridd is not None:
        open(f"{gridd}/cells.txt", "w").write("\n".join(gvar) + "\n")
    cnt = collections.Counter(r[0] for r in rows)
    jof = {(sym[j], sig[j]): j for j in T}
    pre = collections.Counter()  # fire rows before the base entry (the engine ignores them: the lot is not open yet)
    for c, s_, sg_, t_ in rows:
        j = jof[(s_, sg_)]
        if c < AD0 and j in ent and t_ + LAT < ent[j]["entry"]:
            pre[c] += 1
    json.dump(dict(cells={str(k): v for k, v in sorted(names.items())}, variants=vmap, grid_ms=GRID, grid0=dict(xbe=GSB0, x2=GAD0), rows=dict(cnt),
                   fired={f"{c}|{y}": n for (c, y), n in fired.items()}, adv_theta={f"{c}|{y}": v for (c, y), v in theta.items()},
                   trades=len(T), base_trades=len(ent), q1p=f"{qd}/q1-fires.pkl", frame_age_ms=FRAME_AGE_MS,
                   grid_root=dict(xbe=os.path.dirname(os.path.abspath(gridd))) if gridd is not None else {},
                   fire_adv={f"{c}|{y}": v for (c, y), v in fire_adv.items()}),
              open(f"{outd}/cells.json", "w"), indent=1, ensure_ascii=False)
    print(f"trades {len(T)} (base trades {len(ent)}) · rows {len(rows)} · row cells {len(cnt)} · variants {len(var)}"
          + (f" (+ {len(gvar)} in the gated stop-be grid batch)" if gridd is not None else "") + f" · last {var[-1].split()[0]}")
    for di, dl in enumerate(DELAYS):
        print(f"add-on delay {dl // 1000} s: base trades open at entry + delay + {LAT} ms {stats[(di, 'open')]} · with a frame (age ≤ {FRAME_AGE_MS} ms, after the entry) "
              f"{stats[(di, 'frame')]} · mid below the entry {stats[(di, 'profit')]}")
    if age:
        print(f"frame age ms at the add-on moment: p50 {np.percentile(age, 50):.0f} · p90 {np.percentile(age, 90):.0f} · max {max(age)}")
    for c in sorted(cnt):
        if c < 400:
            by = collections.Counter(yr[jof[(s_, sg_)]] for cc, s_, sg_, _ in rows if cc == c)
            extra = f" · fired {fired[(c, '2025')]} / {fired[(c, '2026')]}" if c < ADV0 else (
                f" · θ bps (k, got, θ) 2025 {theta[(c, '2025')]} 2026 {theta[(c, '2026')]}" if c < AD0 else "")
            fa = (f" · adverse bps at the fire p50 2025 {fire_adv[(c, '2025')][1]:.0f} (n {fire_adv[(c, '2025')][0]}) · 2026 {fire_adv[(c, '2026')][1]:.0f} (n {fire_adv[(c, '2026')][0]})"
                  if (c, "2025") in fire_adv else "")
            print(f"  {c} {names[c]['name']}: rows {cnt[c]} (2025 {by['2025']} · 2026 {by['2026']}){extra}{fa} · before the base entry {pre[c]}")


if __name__ == "__main__":
    main(*sys.argv[1:5])
