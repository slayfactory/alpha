#!/usr/bin/env python3
"""TK-1125 H1b driver (executor, 17.12.2026): the under-water block + the pull at the coin's own p50 hold, on the wick-only v2 headline row (ladder A 40 / 55 / 80 sigma, 1-s range >= 1.5 sigma, live Kalman centre, 4 ms, 500 $, 1.4 / 3.5 bps).

Owner words: «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «нужно четкое обоснование для таймаута. он не может просто так быть».
Spec: the Next of `kb/task/TK-1125/data/wick-only/h1-burst-life/README.md`: (1) block a side's re-arm only while the same-side stack is UNDER WATER and the tape is alive (the state in the moment, `wick_h1b_kernel.py`); (2) pull the target of a position whose burst is
still alive at the coin's own p50 HOLD time (the Kaplan-Meier median of the time to exit of the coin's EARLIER v2 fills, walk-forward, `wick_only.own_timeout` q = 0.5), not the p75 fade.
The verifier's finding on H1 is fixed here: the block / the stack are CARRIED across the windows of a coin (H1 reset them at each window start; variant 6 keeps that behaviour only to reconcile with the stored H1 run).
One fade reference everywhere = the code default (the coin's own MEDIAN of the 10-s notional over the 1 800 s that ended 60 s before; `H1_REF` is not set).
Seven variants on the SAME windows / frozen variant / selector / tape as v2 (stage `run` of `wick_only.py`): 0 = v2 rule a (reconciled to the stored v2 fills), 1 = H1 (a + b p75 fade) with the state carried, 2 = pull at p50 hold only (no block),
3 = under-water block only (no pull), 4 = H1b = under-water block + p50 pull, 5 = H1b-age = as 4 but the block needs the oldest open position to be older than the coin's own p50 hold, 6 = H1 as stored (state reset per window; reconciled to the stored median-ref run).
Seen days only (2025-12-12 .. 2026-11-13), a description, nothing registered, no critic record.
  PYTHONPATH=<code> python wick_h1b.py run <attrs> <events> <watch> <wo-out-dir with frozen.npz and stats/> <out-dir> [nproc]"""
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
import wick_h1 as h1
import wick_h1b_kernel as hb
from coin_fit import AI, MINKNOWN, STEP, WARM, ladder_of, tick_of, grid_filter, known_mask

LAT = wo.LAT
CAP = 100_000
# (variant, block mode, pull kind, reset the state per window): block 0 none, 1 = H1 (until the fade), 2 = under water + alive, 3 = + oldest open position older than the coin's p50 hold; pull 0 none, 1 = p75 fade (H1), 2 = p50 hold
VAR = ((0, 0, 0, False), (1, 1, 1, False), (2, 0, 2, False), (3, 2, 0, False), (4, 2, 2, False), (5, 3, 2, False), (6, 1, 1, True))
SETTING = {0: 4, 1: 111, 2: 112, 3: 113, 4: 114, 5: 115, 6: 103}                     # setting ids written to the fills (4 = the v2 headline row, 103 = H1 of the stored run)
NAMES = {0: "v2 (rule a)", 1: "H1 (state carried)", 2: "pull at p50 hold only", 3: "under-water block only", 4: "H1b = under-water block + p50 pull", 5: "H1b-age = block after the p50 hold + p50 pull", 6: "H1 as stored (state reset per window)"}
FCOLS = wo.FCOLS + ("fade_ms", "tpull_ms", "n_open", "stack_ret_bps")
REF_KIND = h1.REF_KIND
PCAP = 50_000


def coin_job(job):
    sym, coin, A, ev, rank_c, wins, bs = job
    tape = wo.Tape(sym)
    t_first, t_last, depth, cls = A[:, AI["t_first"]], A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    buf = np.zeros((CAP, 15))
    NV = len(VAR)
    bst = [np.zeros(4) for _ in range(NV)]
    stk = [tuple(np.zeros(PCAP) for _ in range(5)) for _ in range(NV)]
    sti = [np.zeros(2, np.int64) for _ in range(NV)]
    st = wo.SETTINGS[wo.headline_id(0)]
    prm = st["prm"]
    lat, turn = float(prm[0]), float(prm[3])
    twait = 600_000.0 if prm[lv.P_NEW] > 0 else float(prm[lv.P_TIMEOUT])
    F, Wr = [], []
    h_tin, h_fade, h_tout, h_how = [], [], [], []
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
        tp, nh, ne = h1.own_fade(h_tin, h_fade, D)
        t50, nh5, ne5 = wo.own_timeout(h_tin, h_tout, h_how, D, 0.5)
        wrow[18], wrow[19], wrow[20] = nh, ne, tp
        wrow[21] = t50                                     # to90_ms of WCOLS2 is not used here: the coin's own p50 hold (ms) of this window
        if not act.any():
            Wr.append(wrow)
            continue
        send, smin, smax = lv.second_arrays(t, p, float(w0), LAT, len(c))
        fstat, fthr = h1.tape_arrays(t, nv, w0, len(c))
        lad = np.array(st["lad"][1], dtype=np.float64)
        mode, fi = wo.VARIANT[vf]
        f = st["fs"][fi]
        for var, block, pull, reset in VAR:
            tpv = tp if pull == 1 else (t50 if pull == 2 else np.nan)
            ps = stk[var]
            si = sti[var]
            ns0 = int(si[0])                                     # drop the positions closed before this window starts (they can never be open at a decision of this window)
            keep = ps[3][:ns0] > D
            kn_ = int(keep.sum())
            for a_ in ps:
                a_[:kn_] = a_[:ns0][keep]
            si[0] = kn_
            if reset:
                bst[var][:] = 0.0                                # variant 6 = H1 as stored: the block starts empty in every window
            n = hb.machines6(t, p, i0, i1, w0, y, c, sg, act, send, smin, smax, lad, tick, mode, f, vf, lat, turn, twait, block, -1.0, t50, tpv, fstat, fthr, bst[var], ps[0], ps[1], ps[2], ps[3], ps[4], si, buf, 0)
            if si[1]:
                raise RuntimeError(f"position buffer overflow {int(si[1])}")
            if not reset:
                bst[var][2:4] = np.minimum(bst[var][2:4], float(t[-1]) + lat)       # a burst not faded by the end of the tape of the window is taken as ended there
            if n > CAP:
                raise RuntimeError(f"row buffer overflow {n}")
            if not n:
                continue
            r = buf[:n]
            rows = np.column_stack([np.full(n, coin), np.full(n, D), np.full(n, SETTING[var]), r[:, 0], r[:, 1], r[:, 2], lad[r[:, 2].astype(int)], r[:, 3:11], r[:, 11], r[:, 12], r[:, 13], r[:, 14]])
            F.append(rows)
            if var == 0:
                h_tin.extend(r[:, 3].tolist())
                h_fade.extend(r[:, 11].tolist())
                h_tout.extend(r[:, 5].tolist())
                h_how.extend(r[:, 7].tolist())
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
    wcols = list(wo.WCOLS2)
    wcols[20], wcols[21] = "fade_p75_ms", "hold_p50_ms"
    np.savez_compressed(f"{outd}/run.npz", F=F, W=Wr, fcols=np.array(FCOLS), wcols=np.array(wcols), asyms=np.array([str(a) for a in asyms]))
    print(f"run: coins {len(jobs)}, windows {len(Wr)}, fills {len(F)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        print(f"fade reference: {REF_KIND}", flush=True)
        stage_run(*sys.argv[2:7], nproc=int(sys.argv[7]) if len(sys.argv) > 7 else 3)
    else:
        raise SystemExit(f"unknown command {cmd}")
