#!/usr/bin/env python3
"""TK-1125 R3: the stack cap and the re-entry on the E1 composed base (1-s grid clock), per coin, month 14.10-13.11.2026. Run stage (tables: `wick_r3_agg.py`).
Owner: «повторный вход - запрещен пока не придумана такая гипотеза обоснованная» · «повторный вход - не знаю» · «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!»
Thesis: stack size (the cap) and re-entry titrated JOINTLY on a gated base give a smaller largest drawdown at >= 90 % of the ex-UAI money than either alone (critic record §4 R3).

The windows, the selector, the coin's own floor, the ladder, the tape slice, the 4 ms, the centre exit are `wick_e1.py`'s (the same 1 835 armed windows of the month); the engine state (gate, one price, cap, re-entry) is `wick_r3_kernel.gen_r3`.
A CELL = (gate share_min, cap_n, cap_mode, reentry); the ledger of the coin's open positions is one per cell and is carried across the coin's windows. Cells are given in env R3_CELLS = "share:cap:mode:re,..." (default: the 22 cells of the record).
Re-entry stays a test reading (owner: forbidden until a grounded hypothesis): it is a column, never a default.
Usage: R3_CELLS=... R3_TAG=main python wick_r3.py run <attrs.npz> <events.npz> <watch.npz> <dir with frozen.npz, skipped.npz> <out dir> [nproc]"""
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
import wick_e1_kernel as ek
import wick_r3_kernel as rk
from coin_fit import AI, MINKNOWN, STEP, WARM, grid_filter, known_mask, ladder_of, tick_of

MS0 = 1_791_936_000_000                                      # 2026-10-14 00:00 UTC
MS1 = 1_794_614_400_000                                      # 2026-11-14 00:00 UTC
LATV = 4.0
PHASE = int(os.environ.get("R3_PHASE", "0"))                 # ms: the grid origin shift w0 + PHASE (TK-1125 round-2 P1, as P1a: 0 / 250 / 500 / 750); 0 = the runs of R3 exactly
S13 = h6.S13
LAD = np.array(S13["mult"], dtype=np.float64)
GATE = 0.33                                                  # R0's best gate: approach share R10 / R60 >= 0.33 (13.7 % largest drawdown, 91 % of the ex-UAI money)
FCOLS = ("cfg", "coin", "D", "src", "rung", "sd", "ie", "t_in", "p_in", "level", "centre", "sigma", "unit", "target", "sec", "kx", "t_out", "how", "net", "mfe", "mae", "nth", "share", "nsame")
WCOLS = ("cfg", "coin", "D", "wend", "src", "status", "n_act", "floor", "n_fills", "rej_target", "rej_gate", "rej_price", "rej_cap")
# status: 0 ran, 1 tape missing, 2 tape short, 4 fewer than MINKNOWN earlier wicks, 5 no armed second   (cfg -1 = a window every cell skips)


def default_cells():
    cells = []
    for g in (0.0, GATE):
        for cap in (0, 6, 4, 2):
            for re_ in (0, 1):
                cells.append((g, cap, 1, re_))                   # cap: refused rung re-armed (the engine)
    for g in (0.0, GATE):
        for cap in (6, 4, 2):
            cells.append((g, cap, 0, 0))                         # cap: refused fill dropped (the flag model of E1 / the critic's cap 4 line), re-entry off
    return cells


def parse_cells(s):
    if not s:
        return default_cells()
    out = []
    for x in s.split(","):
        a = x.split(":")
        out.append((float(a[0]), int(a[1]), int(a[2]), int(a[3])))
    return out


CELLS = parse_cells(os.environ.get("R3_CELLS", ""))
MTM_HOOK = None                                              # TK-1125 P3: a callable (cell k, tape t, p, the window's fill rows) set by `wick_p3.py`; None = off (the R3 run is unchanged)


def cell_name(c):
    g, cap, mode, re_ = c
    s = ("nogate" if g <= 0 else f"gate{g:g}") + "-" + ("capnone" if cap <= 0 else f"cap{cap}") + f"-re{'on' if re_ else 'off'}"
    if cap > 0 and mode == 0:
        s += "-capdrop"
    return s


def coin_job(job):
    sym, coin, A, ev, rank_c, wins = job
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    nC = len(CELLS)
    led = [(np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(1, np.int64)) for _ in range(nC)]
    out = np.zeros((16384, rk.NOUT))
    F, Wr = [], []
    twait = 600_000.0
    for D, wend, vf, src in wins:
        D, wend, vf, src = float(D), float(wend), int(vf), int(src)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        wrow = [-1, coin, D, wend, src, 0, 0, np.nan, 0, 0, 0, 0, 0]
        ladder = ladder_of(depth[kn]) if nk >= 2 else None
        if ladder is None or nk < MINKNOWN:
            wrow[5] = 4
            Wr.append(wrow)
            continue
        w0 = ((int(D - WARM)) // STEP) * STEP + PHASE
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            wrow[5] = 1 if not ok else 2
            Wr.append(wrow)
            continue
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
        act = wo.gate_mask(sel, r1, sg, 1.5)
        dfl = float(wb.coin_floor(depth[kn]))
        wrow[6], wrow[7] = int(act.sum()), dfl
        if not act.any():
            wrow[5] = 5
            Wr.append(wrow)
            continue
        lb, lu = wb.rung_arrays(S13, feats, y, c, sg)
        lb, lu = np.ascontiguousarray(lb), np.ascontiguousarray(lu)
        send, smin, smax = lv.second_arrays(t, p, float(w0), LATV, len(c))
        r10a = np.ascontiguousarray(feats[10][2], dtype=np.float64)
        r60a = np.ascontiguousarray(feats[60][2], dtype=np.float64)
        for k, cl in enumerate(CELLS):
            lt, lp, ls, ln = led[k]
            nrej = np.zeros(4, np.int64)
            nc = rk.gen_r3(t, p, i0, i1, w0, y, c, sg, lb, lu, dfl, act, send, smin, smax, LAD, tick, LATV, 0.25, twait, lt, lp, ls, ln, r10a, r60a, float(cl[0]), int(cl[1]), int(cl[2]), int(cl[3]), out, nrej)
            if nc > out.shape[0]:
                raise RuntimeError(f"fill buffer overflow {nc}")
            Wr.append([k, coin, D, wend, src, 0, int(act.sum()), dfl, int(nc), int(nrej[0]), int(nrej[1]), int(nrej[2]), int(nrej[3])])
            if nc:
                if MTM_HOOK is not None:
                    MTM_HOOK(k, t, p, out[:nc])
                F.append(np.column_stack([np.full(nc, k), np.full(nc, coin), np.full(nc, D), np.full(nc, src), out[:nc]]))
    return sym, F, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS)), tape.fallback


def build_jobs(attrs_path, events_path, watch_path, srcd):
    """The coin jobs of the month (the same windows as E1): -> (jobs, asyms)."""
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    fz = np.load(f"{srcd}/frozen.npz")["Wf"]
    sk = np.load(f"{srcd}/skipped.npz")
    skw, why = sk["Wf"], sk["why"].astype(int)
    U = np.concatenate([np.column_stack([fz[:, 1], fz[:, 2], fz[:, 3], fz[:, 4], np.zeros(len(fz))]),
                        np.column_stack([skw[:, 1], skw[:, 2], skw[:, 3], skw[:, 4], 1 + why])])
    assert len(np.unique(U[:, [0, 1]], axis=0)) == len(U), "a window is in both sets"
    U = U[(U[:, 2] > MS0) & (U[:, 1] < MS1)]
    only = set(os.environ.get("R3_ONLY", "").split(",")) - {""}
    jobs = []
    for c in np.unique(U[:, 0]).astype(int):
        sym = str(asyms[c])
        if only and sym not in only:
            continue
        A = M[M[:, AI["coin"]] == c]
        g = df[df["sym"] == sym].sort_values("tx_ms")
        ev = dict(tk=((g["minute"].to_numpy().astype(np.int64) + 1) * 60_000).astype(np.int64), tx=g["tx_ms"].to_numpy().astype(np.int64), half=g["half_s"].to_numpy().astype(np.float64), side=g["side"].to_numpy().astype(np.int64))
        order = np.argsort(ev["tk"], kind="stable")
        ev = {k: v[order] for k, v in ev.items()}
        w = U[U[:, 0] == c]
        w = w[np.argsort(w[:, 1])]
        jobs.append((sym, c, A, ev, rank[:, widx[sym]] if sym in widx else np.zeros(lv.NH, np.int16), w[:, [1, 2, 3, 4]]))
    jobs.sort(key=lambda j: -len(j[5]))
    return jobs, asyms


def stage_run(attrs_path, events_path, watch_path, srcd, outd, nproc=6):
    jobs, asyms = build_jobs(attrs_path, events_path, watch_path, srcd)
    t0 = time.time()
    Fs, Ws, fb = [], [], 0
    with mp.Pool(nproc) as pool:
        for k, (sym, F, Wr, f) in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            if F:
                Fs.append(np.concatenate(F))
            Ws.append(Wr)
            fb += f
            print(f"{k + 1} / {len(jobs)} {sym}: windows {len(Wr)}, fills {sum(len(x) for x in F)}, {time.time() - t0:.0f} s", flush=True)
    Fa = np.concatenate(Fs) if Fs else np.zeros((0, len(FCOLS)))
    Wa = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS)))
    os.makedirs(outd, exist_ok=True)
    tag = os.environ.get("R3_TAG", "main")
    np.savez_compressed(f"{outd}/run-{tag}.npz", F=Fa, W=Wa, syms=np.array([str(s) for s in asyms]), fcols=np.array(FCOLS), wcols=np.array(WCOLS),
                        cells=np.array(CELLS, dtype=np.float64), cfgs=np.array([cell_name(c) for c in CELLS]), phase=np.array([PHASE]))
    print(f"run {tag}: coins {len(jobs)}, cells {len(CELLS)}, windows {len(Wa)}, fills {len(Fa)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:7], nproc=int(sys.argv[7]) if len(sys.argv) > 7 else 6)
    else:
        raise SystemExit(f"unknown command {cmd}")
