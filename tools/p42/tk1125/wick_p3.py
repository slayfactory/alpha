#!/usr/bin/env python3
"""TK-1125 P3: the mark-to-market column of the grid engine. The run of `wick_r2.py` (grid clock, the same 1 835 armed windows, the same cells syntax) with every open position marked at each 1-s close (`wick_p3_kernel.py`).
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!»
Thesis (brief): on a mark-to-market drawdown with 1-s marks, the largest drawdown of the R2 base reads >= 19.3 %, and the tail coin may change from PTB to AGT (critic round 2, §6 P3).

Nothing of the engine changes: the fills are those of `wick_r2.grid_job` (one order per price across windows, no re-entry, the cap across windows, maker 1.4 / taker 3.5 bps, 4 ms); `wick_r2.MTM_HOOK` hands the window's rows to this module, which adds them to the coin's two second-series
(the marks of the open fills; the realised net at the exit second). Per coin and cell the stored row (MCOLS) is the largest drawdown of the MTM equity and of the realised equity on the SAME 1-s grid (in $; the tables turn them into % of the coin's capital).
Usage: R2_CELLS="10:p15:none,60:2:a0.33@0,10:p15:a0.33@1" R2_TAG=p3 python wick_p3.py run <attrs.npz> <events.npz> <watch.npz> <dir with frozen.npz, skipped.npz> <out dir> [nproc]"""
import os
import sys
import time
import multiprocessing as mp

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_p3_kernel as pk

ENGINE = os.environ.get("P3_ENGINE", "r2")                   # r2 = `wick_r2.py` grid clock (cells W:floor:gate in R2_CELLS); r3 = `wick_r3.py` (cells share:cap:mode:re in R3_CELLS; the gate is in the engine, R0's gate cell)
if ENGINE == "r2":
    import wick_r2 as wr
    NETCOL = 13                                              # net bps in the candidate rows of `gen_candidates_r2`
else:
    import wick_r3 as wr
    NETCOL = 14                                              # net bps in the rows of `wick_r3_kernel.gen_r3`
    wr.LAT = wr.LATV
    wr.CLOCK = "grid"

OFF = 172_800                                                # seconds kept before ms0 in a coin's series (a window's fills may start before the month)
NS = int((wr.MS1 - wr.MS0) // 1000) + 2 * OFF
MCOLS = ("cfg", "coin", "dd_mtm_usd", "t_peak_mtm", "t_trough_mtm", "dd_real_usd", "t_peak_real", "t_trough_real", "eq_min_usd", "float_min_usd", "t_float_min", "end_eq_usd", "n_marks", "n_fills")
FMCOLS = ("cfg", "coin", "t_in", "sd", "rung", "mtm_min_bps")
STATE = {}


def close_ms(i):
    """Millisecond of the close of series index i (second i - OFF from ms0); nan for the start (-1)."""
    return float("nan") if i < 0 else float(wr.MS0 + (i - OFF + 1) * 1000)


def hook(k, t, p, cw):
    st = STATE["coin"]
    fmin = np.empty(len(cw))
    n = pk.mtm_add(t, p, float(wr.MS0), OFF, cw[:, 2].astype(np.int64), cw[:, 11].astype(np.int64), cw[:, 1].astype(np.float64), cw[:, 4].astype(np.float64), cw[:, NETCOL].astype(np.float64), st["u"][k], st["s"][k], fmin)
    st["marks"][k] += n
    st["fm"].append(np.column_stack([np.full(len(cw), k), np.full(len(cw), st["coin"]), cw[:, 3], cw[:, 1], cw[:, 0], fmin]))


def coin_job(job):
    sym, coin = job[0], job[1]
    nc = len(wr.CELLS)
    STATE["coin"] = dict(coin=coin, u=[np.zeros(NS) for _ in range(nc)], s=[np.zeros(NS) for _ in range(nc)], marks=[0] * nc, fm=[])
    if ENGINE == "r2":
        sym, Fa, Wr, fb = wr.grid_job(*job)
    else:
        sym, Fl, Wr, fb = wr.coin_job(job)
        Fa = np.concatenate(Fl) if Fl else np.zeros((0, len(wr.FCOLS)))
    st = STATE.pop("coin")
    M = []
    for k in range(nc):
        real = np.cumsum(st["s"][k])
        eq = real + st["u"][k]
        dm, pm, tm = pk.drawdown(eq)
        dr, pr, tr = pk.drawdown(real)
        j = int(np.argmin(st["u"][k]))
        nfill = int((Fa[:, 0] == k).sum()) if len(Fa) else 0
        M.append([k, coin, dm, close_ms(pm), close_ms(tm), dr, close_ms(pr), close_ms(tr), float(eq.min()), float(st["u"][k][j]), close_ms(j), float(eq[-1]), st["marks"][k], nfill])
    FM = np.concatenate(st["fm"]) if st["fm"] else np.zeros((0, len(FMCOLS)))
    return sym, Fa, Wr, fb, np.array(M, dtype=np.float64).reshape(-1, len(MCOLS)), FM


def warm_up_p3():
    """Compile the P3 kernels in the parent before the pool forks."""
    t = np.arange(0, 5000, 100, dtype=np.int64) + int(wr.MS0)
    p = 100.0 + np.sin(np.arange(len(t)))
    u, s, fm = np.zeros(NS), np.zeros(NS), np.zeros(2)
    pk.mtm_add(t, p, float(wr.MS0), OFF, np.array([1, 3], np.int64), np.array([10, 20], np.int64), np.array([1.0, -1.0]), np.array([100.0, 100.0]), np.array([5.0, -5.0]), u, s, fm)
    pk.drawdown(np.cumsum(u + s))


def stage_run(attrs_path, events_path, watch_path, srcd, outd, nproc=2):
    assert wr.LAT == 4.0, f"latency {wr.LAT}"
    assert wr.CLOCK == "grid", "P3 runs the grid clock"
    if ENGINE == "r2":
        wr.warm_up()
    warm_up_p3()
    wr.MTM_HOOK = hook
    jobs, asyms = wr.build_jobs(attrs_path, events_path, watch_path, srcd)
    nwin = int(sum(len(j[5]) for j in jobs))
    print(f"P3 clock grid, latency {wr.LAT} ms; windows {nwin} on {len(jobs)} coins; cells {[wr.cell_name(c) for c in wr.CELLS]}; series {NS} s per coin and cell", flush=True)
    t0 = time.time()
    Fs, Ws, Ms, FMs, fb = [], [], [], [], 0
    with mp.get_context("fork").Pool(nproc) as pool:
        for i, (sym, Fa, Wr, f, M, FM) in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            Fs.append(Fa)
            Ws.append(Wr)
            Ms.append(M)
            FMs.append(FM)
            fb += f
            print(f"{i + 1} / {len(jobs)} {sym}: windows {len(Wr) // len(wr.CELLS)}, fills {len(Fa)}, {time.time() - t0:.0f} s", flush=True)
    F = np.concatenate(Fs) if Fs else np.zeros((0, len(wr.FCOLS)))
    Wr = np.concatenate(Ws) if Ws else np.zeros((0, len(wr.WCOLS)))
    M = np.concatenate(Ms) if Ms else np.zeros((0, len(MCOLS)))
    FM = np.concatenate(FMs) if FMs else np.zeros((0, len(FMCOLS)))
    os.makedirs(outd, exist_ok=True)
    tag = os.environ.get("R2_TAG", "p3") if ENGINE == "r2" else os.environ.get("R3_TAG", "p3r3")
    np.savez_compressed(f"{outd}/run-grid-{tag}.npz", F=F, W=Wr, M=M, FM=FM, fcols=np.array(wr.FCOLS), wcols=np.array(wr.WCOLS), mcols=np.array(MCOLS), fmcols=np.array(FMCOLS), cfgs=np.array([wr.cell_name(c) for c in wr.CELLS]), syms=np.array([str(s) for s in asyms]), clock=np.array(["grid"]))
    print(f"run: clock grid, cells {len(wr.CELLS)}, coins {len(jobs)}, windows {nwin}, fills {len(F)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:7], nproc=int(sys.argv[7]) if len(sys.argv) > 7 else 2)
    else:
        raise SystemExit(f"unknown command {cmd}")
