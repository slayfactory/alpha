#!/usr/bin/env python3
"""TK-1125 K1: h6c on EVERY armed window, then the coin's own book decides when to stand aside. Run stage (the book rule is in `wick_k1_agg.py`).
Owner: «Сделки все есть? Можно отдавать супер критику на разьеб и допил?» · «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «помнишь что главное турбо скорость везде всегда?»
Thesis: h6c run on every armed window, standing aside per coin only when that coin's own earlier h6c fills (at least 10) sum to a loss, beats the inherited base-ladder stand-aside rule per coin.

Why: the stored h6c (`wick_only.stage_frozen`) keeps a window only when `levers_agg.decide` on the BASE ladder's money says «trade»: 5 713 of the 11 689 armed windows of the main selector (5 841 stood aside, 135 not decided) - turbo-critic record
`docs/research/reviews/tk1125-turbo-critic-2026-12-18-h6c.md` A1, K1. Here every one of the 11 689 windows is paper-traded by h6c: setting 13 of `wick_h6.py` (leg-speed depth V_10, W 10 s, 10 rungs a side, the coin's OWN floor, no rung rule, gate 1-s >= 1.5 sigma,
exit at the live centre, 500 $, 4 ms), entry mode FORCED to the maker (no frozen mode exists on the windows the base rule did not keep; on the stored windows the frozen exit-variant index `vf` is kept, as in the critic's probe `mk`). Same kernel `wick_burst_kernel.machines4`,
same tape, same selector, same gate. Every window is independent (no state crosses windows), so the run is one pass over the union of two window sets: the stored 5 713 (`frozen.npz`, src 0) and the 5 976 the base rule did not keep (`skipped.npz`, src 1 stood aside, src 2 not decided).
Seen days only (2025-12-12 .. 2026-11-13), a DESCRIPTION, NOT a registered trial.
  PYTHONPATH=<code> python wick_k1.py run <attrs.npz> <events.npz> <watch.npz> <out dir (frozen.npz, skipped.npz)> [nproc]   |   python wick_k1.py agg <out dir> <kb dir> <h6 kb dir> [<critic dir>]"""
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
MAKER = 0                                              # the forced entry mode (wick_only.VARIANT: mode 0 = maker, 1 = reaction)
SETTING = 13
FCOLS = ("coin", "D", "src", "vid", "sd", "rung", "t_in", "p_in", "t_out", "p_out", "how", "net", "level", "centre", "sigma", "unit")
WCOLS = ("coin", "D", "wend", "vf", "src", "n_sel", "n_act", "floor", "status", "fills")
# status: 0 ran (>= 1 armed second or none: fills may be 0), 1 tape missing, 2 tape short, 4 fewer than MINKNOWN earlier wicks (no ladder)


def coin_job(job):
    sym, coin, A, ev, rank_c, wins = job
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    buf = np.zeros((wb.CAP, 13))
    prm = wo._prm()
    F, Wr = [], []
    for D, wend, vf, src in wins:
        D, wend, vf, src = float(D), float(wend), int(vf), int(src)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        wrow = [coin, D, wend, vf, src, 0, 0, np.nan, 0, 0]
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
        act = wo.gate_mask(sel, r1, sg, 1.5)
        dfl = float(wb.coin_floor(depth[kn]))
        wrow[5], wrow[6], wrow[7] = int(sel.sum()), int(act.sum()), dfl
        if not act.any():
            Wr.append(wrow)
            continue
        lb, lu = wb.rung_arrays(S13, feats, y, c, sg)
        lb, lu = np.ascontiguousarray(lb), np.ascontiguousarray(lu)
        ns1 = len(c)
        send, smin, smax = lv.second_arrays(t, p, float(w0), wb.LAT, ns1)
        nofade = np.full(ns1, np.nan)
        n = bk.machines4(t, p, i0, i1, w0, y, c, sg, lb, lu, dfl, act, send, smin, smax, LAD, tick, MAKER, 1.0, vf, prm, nofade, nofade, buf, 0)
        if n > wb.CAP:
            raise RuntimeError(f"row buffer overflow {n}")
        wrow[9] = int(n)
        Wr.append(wrow)
        if n:
            r = buf[:n]
            F.append(np.column_stack([np.full(n, coin), np.full(n, D), np.full(n, src), r]))
    Fa = np.concatenate(F) if F else np.zeros((0, len(FCOLS)))
    return sym, Fa, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS)), tape.fallback


def stage_run(attrs_path, events_path, watch_path, outd, nproc=3):
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    fz = np.load(f"{outd}/frozen.npz")["Wf"]
    sk = np.load(f"{outd}/skipped.npz")
    skw, why = sk["Wf"], sk["why"].astype(int)
    # the union in the layout [coin, D, wend, vf, src]; src 0 = stored run window, 1 = the base rule stood aside, 2 = the base rule had not decided
    U = np.concatenate([np.column_stack([fz[:, 1], fz[:, 2], fz[:, 3], fz[:, 4], np.zeros(len(fz))]),
                        np.column_stack([skw[:, 1], skw[:, 2], skw[:, 3], skw[:, 4], 1 + why])])
    assert len(np.unique(U[:, [0, 1]], axis=0)) == len(U), "a window is in both sets"
    only = set(os.environ.get("ONLY_SYMS", "").split(",")) - {""}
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
    np.savez_compressed(f"{outd}/run.npz", F=F, W=Wr, fcols=np.array(FCOLS), wcols=np.array(WCOLS), syms=np.array([str(s) for s in asyms]))
    print(f"run: coins {len(jobs)}, windows {len(Wr)} (src 0 / 1 / 2: {[int((Wr[:, 4] == s).sum()) for s in (0, 1, 2)]}), fills {len(F)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:6], nproc=int(sys.argv[6]) if len(sys.argv) > 6 else 3)
    elif cmd == "agg":
        import wick_k1_agg
        wick_k1_agg.main(sys.argv[2:])
    else:
        raise SystemExit(f"unknown command {cmd}")
