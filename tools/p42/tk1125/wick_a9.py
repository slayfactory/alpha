#!/usr/bin/env python3
"""TK-1125 A9: order flow of h6c and the re-peg rule. Run stage.
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «причем тут 9 месяцев если я говорил вообще про один?» · «помнишь что главное турбо скорость везде всегда?»
Thesis: re-pegging a rung only when its target price moves by at least one tick (or a coin-own minimum step), with the rungs far from the price kept resting, cuts the order messages by an order of magnitude with the same fills per coin.
What this file does: h6c (leg-speed depth V_10, W 10 s, 10 rungs a side, the coin's OWN floor, no rung rule = setting 13 of `wick_h6.py`, the window's frozen entry mode) is re-run on the SAME frozen windows - only those that touch the month
14.10 .. 13.11.2026 - with `wick_a9_kernel.machines_a9`: the resting maker rungs are real orders with a state, amended only when the target moved by at least a step (cells = steps, see CELLS), and every order message is counted per grid second.
Cell 0 (step = 1 tick) is the h6c of `h6-fills.csv.gz` fill by fill (the reconcile in `wick_a9_agg.py`) and the messages h6c needs as it is. Setting ids written to the fills: 160 + cell. 4 ms delay, tape up to the decision only.
A9_SET = diag-step | diag-grace (grids on a few coins, messages + fills: where the messages are and how the step reacts) | final (the cells reported on every coin). Seen days only, a description, nothing registered.
  PYTHONPATH=<code> python wick_a9.py run <attrs> <events> <watch> <out dir (frozen.npz)> [nproc]   |   python wick_a9_agg.py <out dir> <kb dir> <h6 kb dir>"""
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
from coin_fit import AI, MINKNOWN, STEP, WARM, grid_filter, known_mask, ladder_of, tick_of
from wick_a9_kernel import machines_a9

S13 = h6.S13
LAD = np.array(S13["mult"], dtype=np.float64)
LATMS = 4.0
MONTH = (1_760_400_000_000, 1_763_078_400_000 + 86_400_000)      # 2026-10-14 00:00 UTC .. 2026-11-14 00:00 UTC (ms); fixed below from the UTC dates
# cell = (name, k_tick, k_sig, k_dist, grace s, merge 0 / 1): step = max(k_tick x tick, k_sig x sigma, k_dist x distance of the level from the last price); grace = seconds an unwanted order keeps resting before its cancel
SETS = {
    # diag-step: the steps (sigma and distance families) on a few coins - only to see the amend side; diag-grace: the grace; final: the cells reported on every coin of the month
    "diag-step": (("1tick", 1, 0, 0, 0), ("s0.05", 1, 0.05, 0, 0), ("s0.1", 1, 0.1, 0, 0), ("s0.25", 1, 0.25, 0, 0), ("s0.5", 1, 0.5, 0, 0), ("d0.02", 1, 0, 0.02, 0), ("d0.05", 1, 0, 0.05, 0), ("d0.1", 1, 0, 0.1, 0), ("d0.2", 1, 0, 0.2, 0)),
    "diag-grace": (("1tick", 1, 0, 0, 0), ("d0.05", 1, 0, 0.05, 0), ("d0.2", 1, 0, 0.2, 0), ("g2", 1, 0, 0, 2), ("g5", 1, 0, 0, 5), ("g15", 1, 0, 0, 15), ("d0.05-g5", 1, 0, 0.05, 5), ("d0.2-g5", 1, 0, 0.2, 5), ("d0.2-g15", 1, 0, 0.2, 15)),
    "final": (("1tick", 1, 0, 0, 0), ("d0.05", 1, 0, 0.05, 0), ("d0.2", 1, 0, 0.2, 0), ("g5", 1, 0, 0, 5), ("d0.2-g5", 1, 0, 0.2, 5),
              ("1tick-m", 1, 0, 0, 0, 1), ("d0.05-m", 1, 0, 0.05, 0, 1), ("d0.2-m", 1, 0, 0.2, 0, 1), ("g5-m", 1, 0, 0, 5, 1), ("d0.2-g5-m", 1, 0, 0.2, 5, 1)),     # -m = rungs at the same price are ONE order (owner: «почему некоторые сделки задвоены некоторые затроены?»)
}
CELLS = tuple(c + (0,) * (6 - len(c)) for c in SETS[os.environ.get("A9_SET", "final")])
SETTING = {i: 160 + i for i in range(len(CELLS))}
FCOLS = ("coin", "D", "setting", "vid", "sd", "rung", "mult", "t_in", "p_in", "t_out", "p_out", "how", "net", "level", "centre", "sigma", "unit")
WCOLS = ("coin", "D", "wend", "vf", "nk", "n_sel", "n_act", "floor", "status")
MCOLS = ("coin", "cell", "t", "place", "amend", "cancel", "taker", "xplace", "xamend", "xclose", "rungsec", "c_gate", "c_nan", "c_floor", "c_price", "c_merge")


def utc_ms(y, m, d):
    import datetime
    return int(datetime.datetime(y, m, d, tzinfo=datetime.timezone.utc).timestamp() * 1000)


MONTH = (utc_ms(2026, 10, 14), utc_ms(2026, 11, 14))


def coin_job(job):
    sym, coin, A, ev, rank_c, wins = job
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    buf = np.zeros((wb.CAP, 13))
    F, Wr, M = [], [], []
    name, w, k = S13["gate"]
    prm = wo._prm()
    prm[lv.P_LAT] = LATMS
    nofade = None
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
        if nofade is None or len(nofade) != len(c):
            nofade = np.full(len(c), np.nan)
        mode, fi = wo.VARIANT[vf]
        for ci, (cname, k1, k2, k3, k4, k5) in enumerate(CELLS):
            msg = np.zeros((len(c), 13), np.int32)
            rest = np.full((2, len(LAD), len(c)), np.nan)
            fired = np.zeros((2, 4096, 2), np.int64)
            nfired = np.zeros(2, np.int64)
            stp = np.array([k1, k2, k3, k4, k5], dtype=np.float64)
            n = machines_a9(t, p, i0, i1, w0, y, c, sg, lb, lu, fl, act, send, smin, smax, LAD, tick, mode, 1.0, vf, prm, nofade, nofade, stp, buf, 0, msg, rest, fired, nfired)
            if n > len(buf):
                raise RuntimeError(f"row buffer overflow {n}")
            r = buf[:n]
            if n:
                F.append(np.column_stack([np.full(n, coin), np.full(n, D), np.full(n, SETTING[ci]), r[:, 0], r[:, 1], r[:, 2], LAD[r[:, 2].astype(int)], r[:, 3:13]]))
            nz = np.nonzero(msg.any(axis=1))[0]
            if len(nz):
                M.append(np.column_stack([np.full(len(nz), coin), np.full(len(nz), ci), w0 + nz.astype(np.int64) * STEP, msg[nz]]).astype(np.float64))
    Fa = np.concatenate(F) if F else np.zeros((0, len(FCOLS)))
    Ma = np.concatenate(M) if M else np.zeros((0, len(MCOLS)))
    return sym, Fa, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS)), Ma, tape.fallback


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
        w = w[(w[:, 3] >= MONTH[0]) & (w[:, 2] < MONTH[1])]               # the windows that touch the month 14.10 .. 13.11 (columns D = 2, wend = 3)
        if not len(w):
            continue
        jobs.append((sym, c, A, ev, rank[:, widx[sym]] if sym in widx else np.zeros(lv.NH, np.int16), w[:, [2, 3, 4, 5]]))
    jobs.sort(key=lambda j: -len(j[5]))
    t0 = time.time()
    Fs, Ws, Ms, fb = [], [], [], 0
    with mp.Pool(nproc) as pool:
        for k, (sym, Fa, Wr, Ma, f) in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            Fs.append(Fa)
            Ws.append(Wr)
            Ms.append(Ma)
            fb += f
            print(f"{k + 1} / {len(jobs)} {sym}: windows {len(Wr)}, fills {len(Fa)}, msg rows {len(Ma)}, {time.time() - t0:.0f} s", flush=True)
    F = np.concatenate(Fs) if Fs else np.zeros((0, len(FCOLS)))
    Wr = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS)))
    Mm = np.concatenate(Ms) if Ms else np.zeros((0, len(MCOLS)))
    tag = os.environ.get("RUN_TAG", "run")
    np.savez_compressed(f"{outd}/{tag}.npz", F=F, W=Wr, M=Mm, fcols=np.array(FCOLS), wcols=np.array(WCOLS), mcols=np.array(MCOLS), names=np.array([c[0] for c in CELLS]), steps=np.array([c[1:] for c in CELLS], dtype=np.float64), syms=np.array([str(s) for s in asyms]))
    print(f"run: coins {len(jobs)}, windows {len(Wr)}, fills {len(F)}, msg rows {len(Mm)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:6], nproc=int(sys.argv[6]) if len(sys.argv) > 6 else 4)
    else:
        raise SystemExit(f"unknown command {cmd}")
