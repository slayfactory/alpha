#!/usr/bin/env python3
"""TK-1055 shared reader pieces (stored rows and engine cells; reuses lib53 / rows45 / lib, no copy of their logic).

  raw_scan / raw_rows  every stored row of a cell with ALL days (the reader's `light_rows` keeps only owned days <= 13.11.2026) + the base row's take legs (`takes`); the scan stops at a row >= 11.12.2026 (reserved, PS-1384).
  pair_d               paired Δ per base first-come key, % of the deposit (= pp; pnl / 25); a base key the cell has no row for counts as lost (Δ = - base).
  aff_d                affected Δ: cell - control per base first-come key (read53.aff_null definition), the keys with |d| > 0.
  trim_rows / null_trim   leave-top-N-out on paired / affected Δ; the same-trim null = the draws of read53.aff_null (same month-stratified same-count draws, same rng order) with the N largest d of EACH draw removed before the year sums.
  boot_trim            7-day-block bootstrap (as read53.boot_mean: blocks over entry days, 4000 resamples, seed 7) of the leave-top-N-out paired Δ: the trim is applied INSIDE each resample; returns {N: (p5, p50, p95)} in pp a month.
  episodes             entries of one coin or several chained by gaps <= 24 h = one episode (single linkage on entry time).
  r1_rows / r2_rows    reading models on the stored A-pre rows: R1 keeps the far part only if the base row had >= 1 take leg; R2 pauses far parts for 24 h after 3 far stops in a row.

  srv: PYTHONPATH=/data/tk1055/code:/data/tk1053/code:/data/tk1045/code:/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python -c "import lib55"
"""
import csv
import os

import numpy as np

import ev_tape as T
import lib as L
import rows45 as W

BASE = "x_e25_cn"
MON = {"2025": 5.0, "2026": 11.0}
M = 16.0
RESERVED = "2026-12-11"
H24 = 24 * 3_600_000


def raw_rows(root, cell):
    out = []
    for w in W.WINS:
        t0, lo, hi = T.WINDOWS[w]
        b = T.ms_of(t0)
        p = f"{root}/{w}/{cell}/short-trades.csv"
        if not os.path.exists(p):
            continue
        for r in csv.DictReader(open(p, encoding="utf-8")):
            ent = b + int(r["entry_ms"])
            d = T.day_str(ent)
            out.append(dict(w=w, sym=r["sym"], level=int(r["level"]), sig=b + int(r["sig_ms"]), ent=ent, ext=b + int(r["exit_ms"]), day=d, kind=r["kind"], takes=int(r["takes"]), pnl=float(r["net"]) * 5,
                            owned=(lo <= d <= hi)))
    return out


def raw_scan(root, cells):
    """[(cell, window, n rows, max entry day)] over every stored file the run opens; SystemExit when any row is >= 11.12.2026."""
    res = []
    for c in cells:
        for w in W.WINS:
            rr = [r for r in raw_rows(root, c) if r["w"] == w]
            if rr:
                res.append((c, w, len(rr), max(r["day"] for r in rr)))
    bad = [x for x in res if x[3] >= RESERVED]
    if bad:
        raise SystemExit(f"STOP: stored rows at or after {RESERVED}: {bad}")
    return res


def pair_d(cell_rows, base_fc):
    cs = {L.skey(r): r for r in cell_rows}
    return {L.skey(b): ((cs[L.skey(b)]["pnl"] if L.skey(b) in cs else 0.0) - b["pnl"]) / 25.0 for b in base_fc}


def aff_d(cell_all, ctrl_all, base_fc):
    cm, hm = {L.skey(r): r for r in cell_all}, {L.skey(r): r for r in ctrl_all}
    d = {L.skey(b): ((cm[L.skey(b)]["pnl"] if L.skey(b) in cm else 0.0) - (hm[L.skey(b)]["pnl"] if L.skey(b) in hm else 0.0)) / 25.0 for b in base_fc}
    return d, [k for k in d if abs(d[k]) > 1e-9]


def year_of(mo):
    return "2025" if mo < "2026" else "2026"


def trim_rows(d, keys, mo_of, ns=(0, 5, 10, 20), drop=None):
    """leave-top-N-out over `keys` (d ranked descending): per N pooled / 2025 / 2026 sums in pp a month and the share of the top-N in the N = 0 sum; `drop` = a fixed key set removed first (its own row)."""
    vals = sorted(keys, key=lambda k: -d[k])
    tot = sum(d[k] for k in keys)
    out = {}
    for n in ns:
        left = vals[n:]
        y = {"2025": 0.0, "2026": 0.0}
        for k in left:
            y[year_of(mo_of[k])] += d[k]
        out[n] = dict(pooled=(y["2025"] + y["2026"]) / M, y2025=y["2025"] / MON["2025"], y2026=y["2026"] / MON["2026"], share=(sum(d[k] for k in vals[:n]) / tot if tot else float("nan")))
    if drop is not None:
        y = {"2025": 0.0, "2026": 0.0}
        for k in keys:
            if k not in drop:
                y[year_of(mo_of[k])] += d[k]
        out["fixed"] = dict(pooled=(y["2025"] + y["2026"]) / M, y2025=y["2025"] / MON["2025"], y2026=y["2026"] / MON["2026"], share=(sum(d[k] for k in keys if k in drop) / tot if tot else float("nan")))
    return out


def null_trim(d, aff, base_fc, nd=400, seed=0, ns=(0, 5, 10, 20)):
    """the draws of read53.aff_null (month-stratified, same count of distinct base first-come keys, same rng order) with the N largest d of each draw removed before the year sums: {N: {year: [draws]}}."""
    ks = [L.skey(r) for r in base_fc]
    mo = {L.skey(r): r["mo"] for r in base_fc}
    pool_m, cnt_m = {}, {}
    for k in ks:
        pool_m.setdefault(mo[k], []).append(k)
    for k in aff:
        cnt_m[mo[k]] = cnt_m.get(mo[k], 0) + 1
    rng = np.random.default_rng(seed)
    out = {n: {"2025": [], "2026": []} for n in ns}
    for _ in range(nd):
        vals = []
        for m, c in cnt_m.items():
            idx = rng.choice(len(pool_m[m]), size=min(c, len(pool_m[m])), replace=False)
            vals += [(d[pool_m[m][i]], year_of(m)) for i in idx]
        vals.sort(key=lambda t: -t[0])
        for n in ns:
            s = {"2025": 0.0, "2026": 0.0}
            for v, y in vals[n:]:
                s[y] += v
            for y in s:
                out[n][y].append(s[y] / MON[y])
    return out


def boot_trim(d, day_of, nday, ns=(0, 5, 10, 20), nd=4000, seed=7):
    """d {key: pp}, day_of {key: day index}; the resample picks ceil(nday / 7) blocks of 7 consecutive days (start uniform in 0..nday-7) over the entry days, collects the d of the keys of those days
    (a key in two blocks counts twice), removes the N largest and sums over nday days / 16 months."""
    by_day = [[] for _ in range(nday)]
    for k, v in d.items():
        i = day_of[k]
        if 0 <= i < nday:
            by_day[i].append(v)
    arr = [np.array(x, dtype=float) for x in by_day]
    rng = np.random.default_rng(seed)
    kb = -(-nday // 7)
    st = rng.integers(0, nday - 7 + 1, (nd, kb))
    idx = (st[:, :, None] + np.arange(7)[None, None, :]).reshape(nd, -1)[:, :nday]
    res = {n: [] for n in ns}
    for row in idx:
        v = np.concatenate([arr[i] for i in row])
        v = -np.sort(-v)
        for n in ns:
            res[n].append(float(v[n:].sum()) / M)
    return {n: tuple(float(np.percentile(res[n], q)) for q in (5, 50, 95)) for n in ns}


def episodes(rows):
    """rows with `ent` (ms): chain by gaps <= 24 h; returns list of episodes (lists of rows)."""
    ep = []
    for r in sorted(rows, key=lambda r: r["ent"]):
        if ep and r["ent"] - ep[-1][-1]["ent"] <= H24:
            ep[-1].append(r)
        else:
            ep.append([r])
    return ep


def is_far_stop(c, b):
    return c["kind"] == "stop" and not (b is not None and b["kind"] == "stop" and c["ext"] <= b["ext"] + 1000)


def r1_rows(cell_rows, base_fc, base_takes):
    """R1: the far part is kept only if the base row had >= 1 take leg at its exit; else the row is the base row (no far part, Δ = 0).
    Known limit (result critic FIX 3, 14.12): a key the engine refused with the far part open stays lost (Δ = - base) whatever the earlier far part would have been; R1 drops that earlier far part when its base row had no take leg, so such a key should be the base row (Δ = 0). Unconditioned: the R1 number is a lower bound, +0.60 here, +0.72 if every lost key reverted; conditioning on the predecessor is not done."""
    cs = {L.skey(r): r for r in cell_rows}
    out = []
    for b in base_fc:
        k = L.skey(b)
        if base_takes.get(k, 0) >= 1:
            if k in cs:                    # a key the engine refused with the far part open stays lost (Δ = - base), as in the cell
                out.append(cs[k])
        else:
            out.append(b)
    return out


def r2_rows(cell_rows, base_fc, n_stops=3, pause=H24, events=None):
    """R2: entries in order; after `n_stops` far stops in a row no far part opens for `pause` ms from the exit of the last of them (row = base row, Δ = 0); a non-stop far outcome or the end of a pause resets the count.
    Returns (rows, number of pauses, list of paused keys)."""
    cs = {L.skey(r): r for r in cell_rows}
    out, run, until, npause, paused = [], 0, -1, 0, []
    for b in sorted(base_fc, key=lambda r: r["ent"]):
        k = L.skey(b)
        if b["ent"] < until:
            paused.append(k)
            out.append(b)
            continue
        if k not in cs:                    # a key the engine refused with the far part open stays lost (Δ = - base), as in the cell
            continue
        c = cs[k]
        out.append(c)
        if is_far_stop(c, b):
            run += 1
            if run >= n_stops:
                until, run, npause = c["ext"] + pause, 0, npause + 1
                if events is not None:
                    events.append(T.day_str(c["ext"])[:7])
        else:
            run = 0
    return out, npause, paused
