#!/usr/bin/env python3
"""TK-1125 H5 (turbo-critic record `docs/research/reviews/tk1125-turbo-critic-2026-12-17-hypotheses.md`, H5): ONLY A WICK MAY FILL - the rungs hang off a FAST centre.
Owner: «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «свобода выбора индикатора. калман или что угодно. натр или что угодно. лимитки виртуальные или реальные. реакция или без и как угодно».

Mechanism (H5): a crawl reaches a v2 rung only because the live Kalman centre lags the price (gain 0.05, ~20 s); with the rung levels built on a FASTER centre a crawl carries the rungs away and only a jump (a wick) reaches them.
Base machinery = the v2 headline (`wick_only.py`: ladder A = 40 / 55 / 80 sigma below / above a centre, armed while the 1-s range >= 1.5 live sigma inside the selector window, the target is the live Kalman centre
re-pegged every second, NO time-out, 4 ms latency, 500 $ a position, maker 1.4 / taker 3.5 bps), the same frozen windows, the same tape cache, the same grid; ONE thing changes: the centre the rung levels are built on.
Rows (fixed before any H5 money was seen; the same for every coin, nothing is fitted on money):
  0  control   rung levels on the live Kalman centre (gcf = gc) = the v2 headline, reconciled against the stored v2 fills (the kernel output must equal them row for row)
  1  fast3     rung levels on an exponential average of the per-second last print, alpha 1/3 (~3 s memory; the Kalman is ~20 s)
  2  fast10    the same with alpha 1/10 (~10 s memory)
The exit is unchanged in all rows (a maker at the LIVE Kalman centre). The fast centre at second s uses the prints before u_s only (y[s] = the last print before u_s).
Seen data only (2025-12-12 .. 2026-11-13), a DESCRIPTION, NOT a registered trial; 2 variants = the trials of this run.
Usage: python wick_h5.py run <attrs.npz> <events.npz> <watch.npz> <out dir (holds frozen.npz)> [nproc]"""
import os
import sys
import time
import multiprocessing as mp

import numba
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_h3 as h3
import wick_kernel_h5 as wk5
import wick_only as wo
from coin_fit import AI, MINKNOWN, STEP, WARM, ladder_of, tick_of, grid_filter, known_mask

ALPHAS = (None, 1.0 / 3.0, 1.0 / 10.0)                    # the memory of the centre the rung levels hang off: None = the live Kalman centre (control = v2)
NAMES = ("v2 control: rung levels on the live Kalman centre", "H5 fast3: rung levels on a ~3 s centre (EMA alpha 1/3)", "H5 fast10: rung levels on a ~10 s centre (EMA alpha 1/10)")


def build_settings():
    live = next(s for s in wo.SETTINGS if s["exit"] == 0 and s["fam"] == "live" and s["lad"] == ("live", wo.LIVE_LADDER_A) and s["gate"] == ("live", 1, wo.LIVE_K1[0]))
    return [dict(id=i, v2_id=live["id"], name=NAMES[i], alpha=ALPHAS[i], lad=live["lad"], gate=live["gate"], prm=live["prm"], fs=live["fs"]) for i in range(len(ALPHAS))]


SETTINGS = build_settings()
ID_V2, ID_F3, ID_F10 = 0, 1, 2


@numba.njit(cache=True)
def ema_series(y, alpha):
    out = np.empty(len(y))
    out[0] = y[0]
    for s in range(1, len(y)):
        out[s] = out[s - 1] + alpha * (y[s] - out[s - 1])
    return out


FCOLS5 = wo.FCOLS + ("fillable",)


def fillable(t, p, nv, rows):
    """1.0 where the notional printed at or through the entry price within 1 s of the entry print is >= the order size (500 $) (`wick_h3.through`, the turbo-critic F7 check), else 0.0. rows: (m, 13) as FCOLS without coin / D (sd at column 2, t_in 5, p_in 6)."""
    out = np.zeros(len(rows))
    for q, r in enumerate(rows):
        i = int(np.searchsorted(t, r[5], side="left"))
        if i < len(t):
            out[q] = 1.0 if h3.through(t, p, nv, i, r[2], r[6]) >= wo.POS else 0.0
    return out


def run_window_h5(t, p, nv, i0, i1, w0, y, c, sg, sel, ladder, tick, vf, r1, buf):
    """All H5 settings over one window -> (rows (m, 14) as FCOLS5 without coin / D, armed seconds per setting)."""
    ns1 = len(c)
    send, smin, smax = lv.second_arrays(t, p, float(w0), wo.LAT, ns1)
    mode, fi = wo.VARIANT[vf]
    nofade = np.full(ns1, np.nan)
    okc = sg == sg
    gmask = (sel * (okc & (r1 >= wo.LIVE_K1[0] * np.where(okc, sg, 1.0)))).astype(np.int8)
    arm = np.zeros(len(SETTINGS), np.int64)
    rows = []
    yy = np.ascontiguousarray(y, dtype=np.float64)
    for st in SETTINGS:
        arm[st["id"]] = int(gmask.sum())
        if not gmask.any():
            continue
        gcf = np.ascontiguousarray(c, dtype=np.float64) if st["alpha"] is None else ema_series(yy, st["alpha"])
        lad = np.array(st["lad"][1], dtype=np.float64)
        n = wk5.machines_h5(t, p, i0, i1, w0, y, c, gcf, sg, gmask, send, smin, smax, lad, tick, mode, st["fs"][fi], vf, st["prm"], nofade, nofade, buf, 0)
        if n > wo.CAP:
            raise RuntimeError(f"row buffer overflow: setting {st['id']} {n} rows")
        if n:
            r = buf[:n]
            blk = np.column_stack([np.full(n, st["id"]), r[:, 0], r[:, 1], r[:, 2], lad[r[:, 2].astype(int)], r[:, 3:11]])
            rows.append(np.column_stack([blk, fillable(t, p, nv, blk)]))
    return (np.concatenate(rows) if rows else np.zeros((0, 14))), arm


WCOLS = ("coin", "D", "wend", "vf", "nk", "status", "n_sel", "tape_end_ms") + tuple(f"arm_{s['id']}" for s in SETTINGS)


def coin_job(job):
    sym, coin, A, ev, rank_c, wins = job
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    buf = np.zeros((wo.CAP, 11))
    F, Wr = [], []
    for D, wend, vf, nk0 in wins:
        D, wend, vf = float(D), float(wend), int(vf)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        ladder = ladder_of(depth[kn]) if nk >= 2 else None
        wrow = [coin, D, wend, vf, nk, 0, 0, np.nan] + [-1] * len(SETTINGS)
        if ladder is None or nk < MINKNOWN:
            wrow[5] = 4
            Wr.append(wrow)
            continue
        w0 = ((int(D - WARM)) // STEP) * STEP
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            wrow[5] = 1 if not ok else 2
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
        rows, arm = run_window_h5(t, p, nv, i0, i1, w0, y, c, sg, sel, ladder, tick, vf, r1, buf)
        wrow[6] = int(sel.sum())
        wrow[8:] = arm.tolist()
        Wr.append(wrow)
        if len(rows):
            F.append(np.column_stack([np.full(len(rows), coin), np.full(len(rows), D), rows]))
    Fa = np.concatenate(F) if F else np.zeros((0, len(FCOLS5)))
    return sym, Fa, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS)), tape.fallback


def stage_run(attrs_path, events_path, watch_path, outd, nproc=3):
    """outd holds frozen.npz (copied from the v2 run); writes run.npz (the fills of every setting, the window rows)."""
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    Wf = np.load(f"{outd}/frozen.npz")["Wf"]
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
    F = np.concatenate(Fs) if Fs else np.zeros((0, len(FCOLS5)))
    Wr = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS)))
    np.savez_compressed(f"{outd}/run.npz", F=F, W=Wr, fcols=np.array(FCOLS5), wcols=np.array(WCOLS), settings=np.array([s["name"] for s in SETTINGS]))
    print(f"run: coins {len(jobs)}, windows {len(Wr)}, fills {len(F)}, settings {len(SETTINGS)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:6], nproc=int(sys.argv[6]) if len(sys.argv) > 6 else 3)
    else:
        raise SystemExit(f"unknown command {cmd}")
