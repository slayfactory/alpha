#!/usr/bin/env python3
"""TK-975 V2b (prereg «Prereg V2b», kb/task/TK-975.md): V2 extended past its grid edge on the old-extreme lines.

  python3 v2b.py events <SYM> <rankpit.csv> <ev_dir> <out_dir>
  python3 v2b.py report <out_dir> <out.json>

Lines: X336 (14-day extreme, age ≥ 2 880 min, slow ≤ 38 bps), X720 (30-day, age ≥ 4 320, slow ≤ 38), X720a (30-day, any speed),
R38 (stored slow random lines ≤ 38 bps, ≤ 80 per coin, seed 975 — the V2 reference). Entry E5 at the Z 10 touch; take
o ∈ {30, 50, 75, 100, 150, 200} bps beyond the level, stop none / 150, τ 300 / 900 / 1 800 s (36 cells).
"""
import datetime as dt
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk975 as T  # noqa: E402
import v2 as V  # noqa: E402

T.OS = [30, 50, 75, 100, 150, 200]
T.CELLS = [(o, s, tau) for o in T.OS for s in T.SS for tau in T.TAUS]
T.NC = len(T.CELLS)
V.LINES = ["X336", "X720", "X720a", "R38"]
V.THR = {"X336": 38.0, "X720": 38.0, "X720a": 1e9, "R38": 38.0}
XW = {0: (20_160, 2_880), 1: (43_200, 4_320)}


def cmd_events(sym, rankpit, evdir, out):
    ranks = T.rank_months(rankpit, sym)
    a = np.load(f"{evdir}/{sym}.npz")
    rng = np.random.default_rng(975 + sum(map(ord, sym)))
    jobs = []
    z10 = (a["z"] == 10) & (a["rank"] <= 100)
    # R38: the same draw as V2 (V2 drew R23 first from the same generator)
    for li, thr in ((None, 23.0), (3, 38.0)):
        idx = np.nonzero(z10 & (a["di"] == 3) & (a["m60"] <= thr))[0]
        if len(idx) > V.RAND_CAP:
            idx = np.sort(rng.choice(idx, V.RAND_CAP, replace=False))
        if li is not None:
            for i in idx:
                jobs.append((int(a["t0"][i]), li, int(a["d"][i]), int(a["px"][i])))
    m0, o, h, l, ok = T.load_bars(sym, d0=dt.date(2025, 10, 15))
    m_lo, m_hi = T.aday(T.EV0) * T.D - m0, (T.aday(T.EV1) + 1) * T.D - m0
    for k, (w, age) in XW.items():
        x = T.x_events(o, h, l, ok, m_lo, m_hi, w, age)
        for m, d, px, _ in x[10]:
            ms = (m0 + m) * 60_000
            if ranks.get(T.ym_of_ms(ms), 999) <= 100:
                jobs.append((ms, 0 if k == 0 else 1, d, px))
                if k == 1:
                    jobs.append((ms, 2, d, px))
    jobs.sort()
    tk = T.Ticks(sym)
    busy, rows, lost = {}, [], {}
    for t, li, d, px in jobs:
        t_min = t // 60_000 * 60_000
        if t < busy.get((li, d), -1):
            lost["busy"] = lost.get("busy", 0) + 1
            continue
        r = T.run_event(tk, t_min, d, px, 10)
        if isinstance(r, str) or r["E5"] is None:
            key = r if isinstance(r, str) else "noentry"
            lost[key] = lost.get(key, 0) + 1
            continue
        if r["m60"] > V.THR[V.LINES[li]]:
            continue
        busy[(li, d)] = r["t0"] + V.BUSY_MS
        e = r["E5"]
        rows.append(dict(li=li, d=d, t0=r["t0"], m60=r["m60"], rank=ranks.get(T.ym_of_ms(r["t0"]), 999), te=e["t_e"],
                         kind=e["kind"], g=e["g"], g250=e["g250"], off=e["off"]))
    n = len(rows)
    keys = ("li", "d", "t0", "m60", "rank", "te", "kind", "g", "g250", "off")
    arr = {k: np.array([r[k] for r in rows]).reshape(n, *(() if np.ndim(rows[0][k]) == 0 else (T.NC,))) for k in keys} if n else {}
    np.savez_compressed(f"{out}/{sym}.npz", sym=np.array(sym), **arr)
    print(sym, n, {V.LINES[i]: sum(1 for r in rows if r["li"] == i) for i in range(len(V.LINES))}, lost, flush=True)


def cmd_report(src, out):
    V.FIXED = (50, 0, 300)    # V2's o20 reference is outside this grid
    V.cmd_report(src, out)


if __name__ == "__main__":
    if sys.argv[1] == "events":
        cmd_events(*sys.argv[2:6])
    else:
        cmd_report(sys.argv[2], sys.argv[3])
