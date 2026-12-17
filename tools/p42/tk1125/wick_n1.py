#!/usr/bin/env python3
"""TK-1125 N1: three mechanical guards (cap of the same-side stack, no entry whose target is already through + re-arm on the grid, stack stop) on h6c, on the best K8 variant (take 1 V + stop) and on the no-floor ladder h6n (the layer of the owner's IRYS 23.10 case). Run stage.
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «это тоже какая то невменозная хуйня IRYSUSDT · 23.10 23:10» · «по факту ликвидация. че в сделке делаем? UAIUSDT · 08.11 05:20» · «причем тут 9 месяцев если я говорил вообще про один?»
Thesis (brief): the wick strategy does visibly senseless things; each such class can be named, counted per coin, and cut by a mechanical guard, and the cut matters more than $.
Same windows, selector, gate, floor, tape and ladder as K8 (`wick_k8.py`); the kernel is `wick_n1_kernel.machines_n1` (every guard off = `wick_k8_kernel.machines8`). Setting ids written to the fills: 200 .. 225. Seen days only (2025-12-12 .. 2026-11-13), a description, nothing registered.
  PYTHONPATH=<code> python wick_n1.py run <attrs> <events> <watch> <out dir (frozen.npz)> [nproc]   |   python wick_n1.py agg <out dir> <kb dir>"""
import os
import sys
import time
import multiprocessing as mp

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_only as wo
import wick_burst as wb
import wick_h6 as h6
import wick_k8_kernel as kk
import wick_n1_kernel as n1k
from coin_fit import AI, MINKNOWN, STEP, WARM, grid_filter, known_mask, ladder_of, tick_of

CAP = 100_000
LCAP = 30_000
RTAKE = np.array([0.0, 1.0, 2.0, 0.0, 1.0, 2.0])               # the take in multiples of V10 (0 = off), as K8
RSTOP = np.array([0.0, 0.0, 0.0, 2.0, 2.0, 2.0])               # the stop in multiples of the entry-to-centre distance (0 = off), as K8
NMIN = 10
SWN = 20
G_CAP, G_TGT, G_STK, G_DUP = 1, 2, 4, 8
ALL = G_CAP | G_TGT | G_STK | G_DUP
# (variant, label, K8 rule, guard mask, cap, floor: 1 = the coin's own, 0 = none)
VAR = (
    (0, "h6c", 0, 0, 0, 1), (1, "h6c+Ga", 0, G_CAP, 2, 1), (2, "h6c+Gb", 0, G_TGT, 0, 1), (3, "h6c+Gc", 3, G_STK, 0, 1), (4, "h6c+Gd", 0, G_DUP, 0, 1), (5, "h6c+Gall", 3, ALL, 2, 1),
    (6, "h6c+Ga cap1", 0, G_CAP, 1, 1), (7, "h6c+Ga cap3", 0, G_CAP, 3, 1), (8, "h6c+stop", 3, 0, 0, 1),
    (10, "k8b", 4, 0, 0, 1), (11, "k8b+Ga", 4, G_CAP, 2, 1), (12, "k8b+Gb", 4, G_TGT, 0, 1), (13, "k8b+Gc", 4, G_STK, 0, 1), (14, "k8b+Gd", 4, G_DUP, 0, 1), (15, "k8b+Gall", 4, ALL, 2, 1),
    (16, "k8b+Ga cap1", 4, G_CAP, 1, 1), (17, "k8b+Ga cap3", 4, G_CAP, 3, 1),
    (20, "h6n", 0, 0, 0, 0), (21, "h6n+Ga", 0, G_CAP, 2, 0), (22, "h6n+Gb", 0, G_TGT, 0, 0), (23, "h6n+Gc", 3, G_STK, 0, 0), (24, "h6n+Gd", 0, G_DUP, 0, 0), (25, "h6n+Gall", 3, ALL, 2, 0),
)
SETTING = {v[0]: 200 + v[0] for v in VAR}
NAMES = {v[0]: v[1] for v in VAR}
FCOLS = wb.FCOLS3 + ("rule", "mfe", "mae", "t_res", "nmsg")
WCOLS = ("coin", "D", "wend", "vf", "nk", "n_sel", "status", "tape_end_ms", "variant", "fills", "n_ref_cap", "n_ref_tgt", "n_ref_off", "n_ref_dup")
S13 = h6.S13


def coin_job(job):
    sym, coin, A, ev, rank_c, wins = job
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    buf = np.zeros((CAP, 18))
    NV = len(VAR)
    lt = np.zeros(1)
    lnet = np.zeros((1, len(RTAKE)))
    lst = np.zeros(2, np.int64)
    prm = wo._prm()
    F, Wr = [], []
    lad = np.array(S13["mult"], dtype=np.float64)
    for D, wend, vf, nk0 in wins:
        D, wend, vf = float(D), float(wend), int(vf)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        wrow = [coin, D, wend, vf, nk, 0, 0, np.nan]
        ladder = ladder_of(depth[kn]) if nk >= 2 else None
        if ladder is None or nk < MINKNOWN:
            wrow[6] = 4
            Wr.append(wrow + [-1, 0, 0, 0, 0, 0])
            continue
        w0 = ((int(D - WARM)) // STEP) * STEP
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            wrow[6] = 1 if not ok else 2
            Wr.append(wrow + [-1, 0, 0, 0, 0, 0])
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
        feats = wb.burst_features(t, p, w0, ns + 1, y, c)
        wrow[5] = int(sel.sum())
        ns1 = len(c)
        send, smin, smax = lv.second_arrays(t, p, float(w0), wb.LAT, ns1)
        mode, fi = wo.VARIANT[vf]
        name, w, k = S13["gate"]
        act = wo.gate_mask(sel, r1 if w == 1 else r10, sg, k)
        if not act.any():
            Wr.append(wrow + [-1, 0, 0, 0, 0, 0])
            continue
        lb, lu = wb.rung_arrays(S13, feats, y, c, sg)
        lb, lu = np.ascontiguousarray(lb), np.ascontiguousarray(lu)
        dfl = float(wb.coin_floor(depth[kn]))
        for var, label, rule, gm, gcap, own in VAR:
            nrej = np.zeros(4, np.int64)
            n = n1k.machines_n1(t, p, i0, i1, w0, y, c, sg, lb, lu, dfl if own else 0.0, act, send, smin, smax, lad, tick, mode, 1.0, vf, prm, RTAKE, RSTOP, rule, 0, SWN, NMIN, lt, lnet, lst, gm, gcap, buf, 0, nrej)
            if n > CAP:
                raise RuntimeError(f"row buffer overflow {n}")
            Wr.append(wrow[:8] + [var, n, int(nrej[0]), int(nrej[1]), int(nrej[2]), int(nrej[3])])
            if not n:
                continue
            r = buf[:n]
            rows = np.column_stack([np.full(n, coin), np.full(n, D), np.full(n, SETTING[var]), r[:, 0], r[:, 1], r[:, 2], lad[r[:, 2].astype(int)], r[:, 3:18]])
            F.append(rows)
    Fa = np.concatenate(F) if F else np.zeros((0, len(FCOLS)))
    return sym, Fa, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS)), tape.fallback


def stage_run(attrs_path, events_path, watch_path, outd, nproc=4):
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
        for k, (sym, Fa, Wr, f) in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            Fs.append(Fa)
            Ws.append(Wr)
            fb += f
            print(f"{k + 1} / {len(jobs)} {sym}: windows {len(Wr)}, fills {len(Fa)}, {time.time() - t0:.0f} s", flush=True)
    F = np.concatenate(Fs) if Fs else np.zeros((0, len(FCOLS)))
    Wr = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS)))
    np.savez_compressed(f"{outd}/run.npz", F=F, W=Wr, fcols=np.array(FCOLS), wcols=np.array(WCOLS), names=np.array([NAMES[v] for v, *_ in VAR]), vids=np.array([v for v, *_ in VAR]), syms=np.array([str(s) for s in asyms]))
    print(f"run: coins {len(jobs)}, windows {len(Wr)}, fills {len(F)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:6], nproc=int(sys.argv[6]) if len(sys.argv) > 6 else 4)
    elif cmd == "agg":
        import wick_n1_agg
        wick_n1_agg.main(["agg"] + sys.argv[2:])
    else:
        raise SystemExit(f"unknown command {cmd}")
