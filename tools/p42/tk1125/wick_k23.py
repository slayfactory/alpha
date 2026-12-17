#!/usr/bin/env python3
"""TK-1125 K2 + K3: the floor scale and the entry mode of h6c as per-coin switches, decided from the coin's own earlier fills. Run stage.
Owner: «реакцию на возврат» · «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «свобода выбора индикатора … лимитки виртуальные или реальные. реакция или без и как угодно» · «помнишь что главное турбо скорость везде всегда?»
Thesis: picking, per coin and in the moment from its own earlier fills, the floor scale (x 0.5 / x 1 / x 2) and the entry mode (resting maker vs reaction) beats h6c per coin.
What this file does: h6c (leg-speed depth V_10, W 10 s, 10 rungs a side, the coin's OWN floor, no rung rule = setting 13 of `wick_h6.py`) is re-run on the SAME frozen windows / frozen variant / selector / tape under a grid of
floor scale (x 0.5, x 1, x 2 of the coin's own floor p15) x entry mode (the window's frozen mode | forced maker | forced reaction) = 9 cells, one pass per window (the decoded tape and every feature built once). Cell 0 (x 1, frozen) = h6c and is
reconciled fill by fill to `h6-fills.csv.gz`. The switches themselves (walk-forward picks from the fills that had closed before the window) are made in `wick_k23_agg.py` from these fills: a fill of a cell the switch did not pick is a virtual one (paper).
Setting ids written to the fills: 150 .. 158 (cell order of CELLS). 4 ms delay, tape up to the decision only (the floor and the ladder come from the coin's earlier armed hours: `known_mask`).
Seen days only (2025-12-12 .. 2026-11-13), a description, nothing registered.
  PYTHONPATH=<code> python wick_k23.py run <attrs> <events> <watch> <out dir (frozen.npz)> [nproc]   |   python wick_k23_agg.py <out dir> <kb dir> <h6 kb dir>"""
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
import wick_burst_kernel as bk
import wick_h6 as h6
from coin_fit import AI, MINKNOWN, STEP, WARM, grid_filter, known_mask, ladder_of, tick_of

S13 = h6.S13
LAD = np.array(S13["mult"], dtype=np.float64)
LATMS = 4.0
# cell = (name, floor scale, mode: -1 = the window's frozen mode, 0 = resting maker, 1 = reaction)
CELLS = (("h6c", 1.0, -1), ("f0.5", 0.5, -1), ("f2", 2.0, -1), ("maker", 1.0, 0), ("react", 1.0, 1), ("f0.5-maker", 0.5, 0), ("f0.5-react", 0.5, 1), ("f2-maker", 2.0, 0), ("f2-react", 2.0, 1))
SETTING = {i: 150 + i for i in range(len(CELLS))}
FCOLS = ("coin", "D", "setting", "vid", "sd", "rung", "mult", "t_in", "p_in", "t_out", "p_out", "how", "net", "level", "centre", "sigma", "unit")
WCOLS = ("coin", "D", "wend", "vf", "nk", "n_sel", "n_act", "floor", "status")


def run_cell(t, p, i0, i1, w0, y, c, sg, act, lb, lu, tick, vf, buf, dfl, fmode, send, smin, smax):
    mode, fi = wo.VARIANT[vf]
    if fmode >= 0:
        mode = fmode
    prm = wo._prm()
    prm[lv.P_LAT] = LATMS
    nofade = np.full(len(c), np.nan)
    n = bk.machines4(t, p, i0, i1, w0, y, c, sg, lb, lu, dfl, act, send, smin, smax, LAD, tick, mode, 1.0, vf, prm, nofade, nofade, buf, 0)
    if n > len(buf):
        raise RuntimeError(f"row buffer overflow {n}")
    return buf[:n]


def coin_job(job):
    sym, coin, A, ev, rank_c, wins = job
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    buf = np.zeros((wb.CAP, 13))
    F, Wr = [], []
    name, w, k = S13["gate"]
    for D, wend, vf, nk0 in wins:
        D, wend, vf = float(D), float(wend), int(vf)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        wrow = [coin, D, wend, vf, nk, 0, 0, np.nan, 0]
        ladder = ladder_of(depth[kn]) if nk >= 2 else None
        if ladder is None or nk < MINKNOWN:
            wrow[8] = 4
            Wr.append(wrow)
            continue
        w0 = ((int(D - WARM)) // STEP) * STEP
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            wrow[8] = 1 if not ok else 2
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
        act = wo.gate_mask(sel, r1 if w == 1 else r10, sg, k)
        fl = float(wb.coin_floor(depth[kn]))
        wrow[5], wrow[6], wrow[7] = int(sel.sum()), int(act.sum()), fl
        Wr.append(wrow)
        if not act.any():
            continue
        lb, lu = wb.rung_arrays(S13, feats, y, c, sg)
        lb, lu = np.ascontiguousarray(lb), np.ascontiguousarray(lu)
        send, smin, smax = lv.second_arrays(t, p, float(w0), LATMS, len(c))
        for ci, (cname, scale, fmode) in enumerate(CELLS):
            r = run_cell(t, p, i0, i1, w0, y, c, sg, act, lb, lu, tick, vf, buf, fl * scale, fmode, send, smin, smax)
            n = len(r)
            if not n:
                continue
            F.append(np.column_stack([np.full(n, coin), np.full(n, D), np.full(n, SETTING[ci]), r[:, 0], r[:, 1], r[:, 2], LAD[r[:, 2].astype(int)], r[:, 3:13]]))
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
    tag = os.environ.get("RUN_TAG", "run")
    np.savez_compressed(f"{outd}/{tag}.npz", F=F, W=Wr, fcols=np.array(FCOLS), wcols=np.array(WCOLS), names=np.array([c[0] for c in CELLS]), syms=np.array([str(s) for s in asyms]))
    print(f"run: coins {len(jobs)}, windows {len(Wr)}, fills {len(F)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:6], nproc=int(sys.argv[6]) if len(sys.argv) > 6 else 4)
    else:
        raise SystemExit(f"unknown command {cmd}")
