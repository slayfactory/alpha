#!/usr/bin/env python3
"""TK-1125 wick-only v3: the rungs are spaced from the LIVE BURST (its range and speed so far), not from the past sigma (owner words in `kb/task/TK-1125.md`; brief of 17.12.2026).

Owner: «... лимиток может быть сколько угодно много ... это не должно быть переносимым это должно быть именно подгонкой ... важно адаптироваться к ним в моменте на монете свои рисунки» ·
«рисунок монеты не должен повторяться. если на монете были всплески они с какой то вероятностю да будут в будущем» -> the coin's earlier bursts only SELECT the coin (the armed windows of the selector, the frozen
variant of v2: the same windows, the same `frozen.npz`); the DEPTH of every rung of a second comes from the burst that is running, from the prints before that second only (walk-forward; the order arrives 4 ms later).

Seen data only (2025-12-12 .. 2026-11-13), a DESCRIPTION, NOT a registered trial, no engine. The multiples were written before the run; the first draft (7 rungs a side, up to 12 x / 6 x) was extended to 10 after a 4-coin smoke run showed the REALIZED DEPTHS (p50 20 sigma, p90 36-50 sigma: the deep rungs of the brief were not reached) - money of the smoke was not used; nothing here is fitted on money.
Everything but the rung level is v2 `wick_kernel` (`wick_burst_kernel.machines4`): selector top 20 by 3-h NATR, armed 24 h after a catalogue wick, the frozen variant of every window, 500 $ a position, maker 1.4 / taker 3.5 bps,
latency 4 ms, the exit at the LIVE Kalman centre re-pegged every grid second (rule a of v2: no clock; the end of the tape closes what is left, counted).

The burst measures at second s, all from prints before u_s (the same convention as the v2 gates, `move_ranges`), W seconds back (W = 10 or 60), y = the last print, c = the live centre, sigma = the live MAD sigma:
  ext_W  : the lowest / highest print of the last W seconds (and y)             -> the burst's running extreme on the buy / sell side
  R_W    : the range (highest - lowest) of the last W seconds                   -> the burst's range so far
  V_W    : the largest 1-s range inside the last W seconds                      -> the burst's speed (the fastest second so far)
  e_W    : the excursion of the extreme from the live centre (c - low, high - c, floored at 0)
Rung families (depth = multiple x unit, from the base):
  E  base = the live centre,  unit = e_W   depth m x the excursion so far, m = 1.5 2 3 4 6 8 12 16 24 32   (the critic's «a multiple of the burst's own running extreme»)
  R  base = ext_W,            unit = R_W   a multiple of the range so far BEYOND the running extreme, j = 0.5 1 1.5 2 3 4 6   (the limit follows the price down / up)
  V  base = ext_W,            unit = V_W   a multiple of the fastest second so far beyond the running extreme, j = 0.5 1 1.5 2 3 4 6 8 12 16
Every row: 10 rungs per side, the arming of the v2 headline (selector AND 1-s range >= 1.5 sigma before the second; or 10-s range >= 8 sigma), no rung shallower than DFLOOR sigma below the live centre
(the pooled p15 of the earlier-wick depth, 15.26 sigma, stage `stats` of v1: a shallower rung would be noise, the same number for every coin), exit rule a. Settings: 0 = the v2 headline reproduced (equivalence), then
3 families x W in (10, 60) x gate in (1-s >= 1.5, 10-s >= 8) = 12 rows. HEADLINE (fixed before the run) = family E, W = 60, gate 1-s >= 1.5 sigma (the v2 headline gate)."""
import os
import sys
import time
import multiprocessing as mp

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_only as wo
import wick_burst_kernel as bk
from coin_fit import AI, DAY_MS, MINKNOWN, STEP, WARM, PRE, POST, ladder_of, tick_of, grid_filter, known_mask

LAT = wo.LAT
CAP = 400_000
DFLOOR = 15.0                                                       # sigma: no rung shallower than this below the live centre (pooled p15 of the earlier-wick depth, v1 stage stats)
WINDOWS_S = (10, 60)
FAMS = ("E", "R", "V")
MULT = {"E": (1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0), "R": (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0), "V": (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0)}
GATES = (("g1", 1, 1.5), ("g10", 10, 8.0))                           # (name, window s, k sigma): the v2 gates 1-s >= 1.5 and 10-s >= 8
V2_LADDER = (40.0, 55.0, 80.0)
HEADLINE = ("E", 60, "g1")
FCOLS3 = ("coin", "D", "setting", "vid", "sd", "rung", "mult", "t_in", "p_in", "t_out", "p_out", "how", "net", "level", "centre", "sigma", "unit")
WCOLS3 = ("coin", "D", "wend", "vf", "nk", "n_sel", "status", "tape_end_ms")


def build_settings():
    """setting 0 = the v2 headline reproduced (fixed-sigma rungs 40 / 55 / 80, 1-s >= 1.5 sigma, rule a) - the equivalence row; then the 12 burst rows in a fixed order."""
    S = [dict(id=0, name="v2 headline reproduced: rungs 40/55/80 sigma, 1-s range >= 1.5 sigma, rule a", fam="v2", W=0, gate=("g1", 1, 1.5), mult=V2_LADDER)]
    for fam in FAMS:
        for W in WINDOWS_S:
            for g in GATES:
                S.append(dict(id=len(S), name=f"burst {fam}, W {W} s, gate {g[0]} ({g[1]}-s range >= {g[2]:g} sigma), rungs {MULT[fam]}", fam=fam, W=W, gate=g, mult=MULT[fam]))
    return S


SETTINGS = build_settings()


def headline_id():
    for s in SETTINGS:
        if (s["fam"], s["W"], s["gate"][0]) == HEADLINE:
            return s["id"]
    raise KeyError(HEADLINE)


# ---------------------------------------------------------------------------------------------- the burst measures (prints before the second only)
def _roll(a, W, fn, fill):
    """fn over the window of the last W values ENDING at index s (inclusive), for every s; fill pads the start."""
    pad = np.concatenate([np.full(W - 1, fill), a])
    return fn(np.lib.stride_tricks.sliding_window_view(pad, W)[:len(a)], axis=1)


def burst_features(t, p, w0, ns1, y, c):
    """-> dict W -> (low_W, high_W, R_W, V_W) per grid second s (length ns1), built from the prints with t < u_s only: second s of `second_arrays(lat = 0)` holds [u_s, u_s + 1000), so the seconds s-W .. s-1 are known at u_s.
    low / high include y[s] (the last print before u_s), so a window without a print has range 0."""
    _, lo, hi = lv.second_arrays(t, p, float(w0), 0.0, ns1)
    has = np.isfinite(lo)
    lo_p = np.full(ns1, np.inf)
    hi_p = np.full(ns1, -np.inf)
    lo_p[1:] = np.where(has[:-1], lo[:-1], np.inf)                      # index s = the second s-1 (known at u_s)
    hi_p[1:] = np.where(has[:-1], hi[:-1], -np.inf)
    r_p = np.where(np.isfinite(lo_p), hi_p - lo_p, 0.0)
    yy = y[:ns1]
    out = {}
    for W in WINDOWS_S:
        low = np.minimum(_roll(lo_p, W, np.min, np.inf), yy)
        high = np.maximum(_roll(hi_p, W, np.max, -np.inf), yy)
        out[W] = (low, high, high - low, _roll(r_p, W, np.max, 0.0))
    return out


def rung_arrays(st, feats, y, c, sg):
    """(lbase, lunit) of a setting, each (2, ns1): row 0 = the buy side (rungs below), row 1 = the sell side (rungs above). v2 row: the live centre and sigma."""
    ns1 = len(c)
    if st["fam"] == "v2":
        return np.vstack([c, c]), np.vstack([sg, sg])
    low, high, R, V = feats[st["W"]]
    if st["fam"] == "E":
        eb = np.maximum(c - low, 0.0)
        es = np.maximum(high - c, 0.0)
        return np.vstack([c, c]), np.vstack([eb, es])
    unit = R if st["fam"] == "R" else V
    return np.vstack([low, high]), np.vstack([unit, unit])


def run_window3(t, p, i0, i1, w0, y, c, sg, sel, tick, vf, r1, r10, buf, feats, settings=None, dfloor=None, floor_coin=None):
    """All settings over one window for the frozen variant vf -> (rows (m, 15): setting, vid, side, rung, multiple, then the 10 kernel columns t_in .. unit; the gate cache). y, c, sg, sel, r1, r10 span the whole tape slice (the live centre keeps moving)."""
    settings = SETTINGS if settings is None else settings
    dfl = DFLOOR if dfloor is None else dfloor                       # H6 passes the coin's own floor; floor_coin (the coin's p15 of its earlier-wick depth) is only read by a RUN_WINDOW replacement
    ns1 = len(c)
    send, smin, smax = lv.second_arrays(t, p, float(w0), LAT, ns1)
    mode, fi = wo.VARIANT[vf]
    nofade = np.full(ns1, np.nan)
    cache = {}
    rows = []
    prm = wo._prm()
    for st in settings:
        name, w, k = st["gate"]
        key = (w, k)
        if key not in cache:
            cache[key] = wo.gate_mask(sel, r1 if w == 1 else r10, sg, k)
        act = cache[key]
        if not act.any():
            continue
        lb, lu = rung_arrays(st, feats, y, c, sg)
        lad = np.array(st["mult"], dtype=np.float64)
        n = bk.machines4(t, p, i0, i1, w0, y, c, sg, np.ascontiguousarray(lb), np.ascontiguousarray(lu), 0.0 if st["fam"] == "v2" else dfl, act, send, smin, smax, lad, tick, mode, 1.0, vf, prm, nofade, nofade, buf, 0)
        if n > CAP:
            raise RuntimeError(f"row buffer overflow: setting {st['id']} {n} rows")
        if n:
            r = buf[:n]
            rows.append(np.column_stack([np.full(n, st["id"]), r[:, 0], r[:, 1], r[:, 2], lad[r[:, 2].astype(int)], r[:, 3:13]]))
    return (np.concatenate(rows) if rows else np.zeros((0, 15))), cache


def coin_floor(depth_known, q=15.0):
    """The coin's own floor (sigma): the q-quantile of the finite positive depths of its earlier known wicks (the same wicks `ladder_of` uses); the pooled DFLOOR was this quantile over all coins. Needs >= 2 such depths (the window is skipped otherwise)."""
    d = depth_known[np.isfinite(depth_known) & (depth_known > 0)]
    return float(np.percentile(d, q))


RUN_WINDOW = run_window3                                             # H6 (wick_h6.py) replaces it before the pool forks: the same call with the coin's own floor


def coin_job3(job):
    """One coin: every frozen window of the coin (time order) under every setting. -> (fills as FCOLS3, window rows, tape fallbacks)."""
    sym, coin, A, ev, rank_c, wins = job
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    buf = np.zeros((CAP, 13))
    F, Wr = [], []
    for D, wend, vf, nk0 in wins:
        D, wend, vf = float(D), float(wend), int(vf)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        wrow = [coin, D, wend, vf, nk, 0, 0, np.nan]
        ladder = ladder_of(depth[kn]) if nk >= 2 else None
        if ladder is None or nk < MINKNOWN:
            wrow[6] = 4
            Wr.append(wrow)
            continue
        w0 = ((int(D - WARM)) // STEP) * STEP
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            wrow[6] = 1 if not ok else 2
            Wr.append(wrow)
            continue
        wrow[7] = float(t[-1])
        ns = (int(t[-1]) - w0) // STEP + 1
        p = pe8.astype(np.float64) / 1e8
        i0 = int(np.searchsorted(t, D, side="left"))
        i1 = int(np.searchsorted(t, wend, side="right"))
        tick = tick_of(pe8[i0:])
        y, c, sg = grid_filter(t, p, w0, ns)
        us = w0 + np.arange(ns + 1, dtype=np.int64) * STEP
        lo, hi = int(np.searchsorted(us, D)), int(np.searchsorted(us, wend, side="right"))
        predA = lv.predict_class(cls, t_last, D)[0] == 0
        sel = np.zeros(ns + 1, np.int8)
        sel[lo:hi] = lv.gate_masks(us[lo:hi], tk, retk, retflag, rank_c, lv.SELECTORS[wo.MAIN_SEL], predA)
        r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
        feats = burst_features(t, p, w0, ns + 1, y, c)
        rows, cache = RUN_WINDOW(t, p, i0, i1, w0, y, c, sg, sel, tick, vf, r1, r10, buf, feats, floor_coin=coin_floor(depth[kn]))
        wrow[5] = int(sel.sum())
        Wr.append(wrow)
        if len(rows):
            F.append(np.column_stack([np.full(len(rows), coin), np.full(len(rows), D), rows]))
    Fa = np.concatenate(F) if F else np.zeros((0, len(FCOLS3)))
    return sym, Fa, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS3)), tape.fallback


def stage_run(attrs_path, events_path, watch_path, outd, nproc=8):
    """outd holds frozen.npz (copied from the v2 run: the same windows and variants); writes run.npz."""
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    z = np.load(f"{outd}/frozen.npz")
    Wf = z["Wf"]
    only = set(os.environ.get("ONLY_SYMS", "").split(",")) - {""}
    jobs = []
    for c in np.unique(Wf[:, 1]).astype(int):
        sym = str(asyms[c])
        if only and sym not in only:
            continue
        A = M[M[:, AI["coin"]] == c]
        g = df[df["sym"] == sym].sort_values("tx_ms")
        ev = dict(tk=((g["minute"].to_numpy().astype(np.int64) + 1) * 60_000).astype(np.int64), tx=g["tx_ms"].to_numpy().astype(np.int64), half=g["half_s"].to_numpy().astype(np.float64), side=g["side"].to_numpy().astype(np.int64))
        order = np.argsort(ev["tk"], kind="stable")
        ev = {k: v[order] for k, v in ev.items()}
        w = Wf[Wf[:, 1] == c]
        w = w[np.argsort(w[:, 2])]
        jobs.append((sym, c, A, ev, rank[:, widx[sym]] if sym in widx else np.zeros(lv.NH, np.int16), w[:, [2, 3, 4, 5]]))
    jobs.sort(key=lambda j: -len(j[5]))
    t0 = time.time()
    Fs, Ws, fb = [], [], 0
    with mp.Pool(nproc) as pool:
        for k, (sym, Fa, Wr, f) in enumerate(pool.imap_unordered(coin_job3, jobs, chunksize=1)):
            Fs.append(Fa)
            Ws.append(Wr)
            fb += f
            print(f"{k + 1} / {len(jobs)} {sym}: windows {len(Wr)}, fills {len(Fa)}, {time.time() - t0:.0f} s", flush=True)
    F = np.concatenate(Fs) if Fs else np.zeros((0, len(FCOLS3)))
    Wr = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS3)))
    np.savez_compressed(f"{outd}/run.npz", F=F, W=Wr, fcols=np.array(FCOLS3), wcols=np.array(WCOLS3), settings=np.array([s["name"] for s in SETTINGS]), syms=np.array([str(s) for s in asyms]))
    print(f"run: coins {len(jobs)}, windows {len(Wr)}, fills {len(F)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:6], nproc=int(sys.argv[6]) if len(sys.argv) > 6 else 8)
    elif cmd == "agg":
        import wick_burst_agg
        wick_burst_agg.main(sys.argv[2:])
    else:
        raise SystemExit(f"unknown command {cmd}")
