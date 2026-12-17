#!/usr/bin/env python3
"""TK-1125 H1 driver (executor, 17.12.2026): the burst-life exit and the no-re-arm rule on the wick-only v2 headline row (ladder A 40 / 55 / 80 sigma, 1-s range >= 1.5 sigma, live Kalman centre, 4 ms, 500 $, 1.4 / 3.5 bps).

Owner words: «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «нужно четкое обоснование для таймаута. он не может просто так быть».
Spec: turbo-critic record `docs/research/reviews/tk1125-turbo-critic-2026-12-17-hypotheses.md` H1 (a) no re-arm while the burst is alive, (b) the target of a position whose burst is still alive after the COIN'S OWN fade time is pulled to the
nearest bounce (maker, never a stop). The coin's own fade time = the Kaplan-Meier p75 of the time-to-fade of the coin's EARLIER fills of the same row under the v2 rule (walk-forward; a fill whose fade is not yet seen at the window start is
censored there; < 5 faded fills = no pull, counted). Fade = the notional of the last 10 s <= 3 x the coin's own median of that number over the 1 800 s that ended 60 s before the fill: the tape only, up to the decision (`wick_h1_kernel.py`).
Five variants on the SAME windows / frozen variants / selector / tape as v2 (stage `run` of `wick_only.py`): 0 = v2 rule a (reconciled to the stored v2 fills), 1 = (a) only, 2 = (b) only, 3 = (a) + (b) = H1, 4 = H1c: (a) opens only after the coin's own fade time (a stack inside the usual life of a wick stands) + (b).
Seen days only (2025-12-12 .. 2026-11-13), a description, nothing registered, no critic record.
  PYTHONPATH=<code> python wick_h1.py run <attrs> <events> <watch> <wo-out-dir with frozen.npz and stats/> <out-dir> [nproc]
  PYTHONPATH=<code> python wick_h1.py agg <attrs> <events> <watch> <wo-out-dir> <out-dir> <kb-dir> <v2-kb-dir>"""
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
import wick_h1_kernel as hk
from coin_fit import AI, MINKNOWN, STEP, WARM, ladder_of, tick_of, grid_filter, known_mask

LAT = wo.LAT
CAP = 100_000
VAR = ((0, 0, False, False), (1, 1, False, False), (2, 0, True, False), (3, 1, True, False), (4, 1, True, True))          # (variant, block, pull, block delayed by the coin's own fade time)
SETTING = {0: 4, 1: 101, 2: 102, 3: 103, 4: 104}                                    # setting ids written to the fills (4 = the v2 headline row)
NAMES = {0: "v2 (rule a)", 1: "H1a no re-arm", 2: "H1b pulled target", 3: "H1 = a + b", 4: "H1c = a from the coin's own fade time + b"}
FCOLS = wo.FCOLS + ("fade_ms", "tpull_ms")
FADE_Q = 0.75
REF_KIND = os.environ.get("H1_REF", "median")             # the coin's own rate of the 30 min before: median (run 1) or mean (run 2: the turbo-critic's "rate of the 30 min before the burst", F2)


def tape_arrays(t, nv, w0, ns1):
    """(fstat, fthr) per grid second, from prints before the second only."""
    cn = np.concatenate([[0.0], np.cumsum(nv.astype(np.float64))])
    u = w0 + np.arange(ns1, dtype=np.int64) * STEP
    a = np.searchsorted(t, u - 10_000, side="left")
    b = np.searchsorted(t, u, side="left")
    f10 = cn[b] - cn[a]
    s = pd.Series(f10)
    med = s.rolling(cf.NW + 1, min_periods=300).median().to_numpy()
    mean = s.rolling(cf.NW + 1, min_periods=300).mean().to_numpy()
    ref = np.where(mean > 0, mean, np.nan) if REF_KIND == "mean" else np.where(med > 0, med, np.where(mean > 0, mean, np.nan))
    ref = np.concatenate([np.full(60, np.nan), ref[:-60]])[:ns1]
    return np.ascontiguousarray(f10), np.ascontiguousarray(3.0 * ref)


def own_fade(h_tin, h_fade, D, q=FADE_Q):
    """The coin's own fade time (ms) at the window start D: KM quantile over the coin's earlier fills (time to fade; not faded by D = censored at D). -> (ms or NaN, fills used, faded fills)."""
    tin, fd = np.asarray(h_tin, float), np.asarray(h_fade, float)
    m = tin < D
    if not m.any():
        return np.nan, 0, 0
    tin, fd = tin[m], fd[m]
    age = D - tin
    ev = np.isfinite(fd) & (fd <= age)
    u = np.maximum(np.where(ev, fd, age), 1000.0)
    tq = wo.km_quantile(u, ev, q)
    return (max(tq, 1000.0) if tq == tq else np.nan), int(m.sum()), int(ev.sum())


def coin_job(job):
    sym, coin, A, ev, rank_c, wins, bs = job
    tape = wo.Tape(sym)
    t_first, t_last, depth, cls = A[:, AI["t_first"]], A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    buf = np.zeros((CAP, 13))
    st = wo.SETTINGS[wo.headline_id(0)]
    prm = st["prm"]
    lat, turn = float(prm[0]), float(prm[3])
    twait = 600_000.0 if prm[lv.P_NEW] > 0 else float(prm[lv.P_TIMEOUT])
    F, Wr = [], []
    h_tin, h_fade = [], []
    for D, wend, vf, nk0 in wins:
        D, wend, vf = float(D), float(wend), int(vf)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        ladder = ladder_of(depth[kn]) if nk >= 2 else None
        wrow = [coin, D, wend, vf, nk, np.nan, 0, 0, 0, 0, 0, 0, 0] + [np.nan] * 5 + [0, 0, np.nan, np.nan, np.nan]
        if ladder is None or nk < MINKNOWN:
            wrow[12] = 4
            Wr.append(wrow)
            continue
        wrow[13:18] = list(ladder)
        w0 = ((int(D - WARM)) // STEP) * STEP
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            wrow[12] = 1 if not ok else 2
            Wr.append(wrow)
            continue
        wrow[22] = float(t[-1])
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
        act = wo.gate_mask(sel, r1, sg, st["gate"][2])
        wrow[6] = int(sel.sum())
        wrow[8] = int(act.sum())
        tp, nh, ne = own_fade(h_tin, h_fade, D)
        wrow[18], wrow[19], wrow[20] = nh, ne, tp
        if not act.any():
            Wr.append(wrow)
            continue
        send, smin, smax = lv.second_arrays(t, p, float(w0), LAT, len(c))
        fstat, fthr = tape_arrays(t, nv, w0, len(c))
        lad = np.array(st["lad"][1], dtype=np.float64)
        mode, fi = wo.VARIANT[vf]
        f = st["fs"][fi]
        for var, block, pull, delayed in VAR:
            tpv = tp if pull else np.nan
            bd = (tp if delayed else -1.0)
            n = hk.machines5(t, p, i0, i1, w0, y, c, sg, act, send, smin, smax, lad, tick, mode, f, vf, lat, turn, twait, block, bd, tpv, fstat, fthr, buf, 0)
            if n > CAP:
                raise RuntimeError(f"row buffer overflow {n}")
            if not n:
                continue
            r = buf[:n]
            rows = np.column_stack([np.full(n, coin), np.full(n, D), np.full(n, SETTING[var]), r[:, 0], r[:, 1], r[:, 2], lad[r[:, 2].astype(int)], r[:, 3:11], r[:, 11], r[:, 12]])
            F.append(rows)
            if var == 0:
                h_tin.extend(r[:, 3].tolist())
                h_fade.extend(r[:, 11].tolist())
        Wr.append(wrow)
    Fa = np.concatenate(F) if F else np.zeros((0, len(FCOLS)))
    return sym, Fa, np.array(Wr, dtype=np.float64).reshape(-1, len(wo.WCOLS2)), tape.fallback


def stage_run(attrs_path, events_path, watch_path, wod, outd, nproc=3):
    os.makedirs(outd, exist_ok=True)
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    z = np.load(f"{wod}/frozen.npz")
    Wf = z["Wf"]
    S = np.load(f"{wod}/stats/bstats.npz")["S"]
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
        sc = S[S[:, 0] == c]
        bs = np.full(len(A), np.nan)
        bs[sc[:, 1].astype(int)] = sc[:, 3]
        w = Wf[Wf[:, 1] == c]
        w = w[np.argsort(w[:, 2])]
        jobs.append((sym, c, A, ev, rank[:, widx[sym]] if sym in widx else np.zeros(lv.NH, np.int16), w[:, [2, 3, 4, 5]], bs))
    jobs.sort(key=lambda j: -len(j[5]))
    t0 = time.time()
    Fs, Ws, fb = [], [], 0
    with mp.Pool(nproc) as pool:
        for k, (sym, Fa, Wr, f) in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            Fs.append(Fa)
            Ws.append(Wr)
            fb += f
            print(f"{k + 1} / {len(jobs)} {sym}: windows {len(Wr)}, fills {len(Fa)}, {time.time() - t0:.0f} s", flush=True)
    F = np.concatenate(Fs) if Fs else np.zeros((0, len(FCOLS)))
    Wr = np.concatenate(Ws) if Ws else np.zeros((0, len(wo.WCOLS2)))
    np.savez_compressed(f"{outd}/run.npz", F=F, W=Wr, fcols=np.array(FCOLS), wcols=np.array(wo.WCOLS2), asyms=np.array([str(a) for a in asyms]))
    print(f"run: coins {len(jobs)}, windows {len(Wr)}, fills {len(F)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:7], nproc=int(sys.argv[7]) if len(sys.argv) > 7 else 3)
    elif cmd == "agg":
        import wick_h1_agg
        wick_h1_agg.main(sys.argv[2:])
    else:
        raise SystemExit(f"unknown command {cmd}")
