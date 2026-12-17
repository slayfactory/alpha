#!/usr/bin/env python3
"""TK-1125 H9: a same-side stack cap on h6c, decided in the moment per coin. Run stage.
Owner: «Какая просадка на каждой монете … Макс убыток … Сколько лоссов подряд» · «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «помнишь что главное турбо скорость везде всегда?»
Thesis: on h6c (leg-speed depth V_10, W 10 s, 10 rungs a side, the coin's OWN floor, no rung rule = setting 13 of `wick_h6.py`), a same-side stack cap cuts the UAI-type drawdown without cutting AIN, BULLA or AGT. The cap is decided per coin in the
moment: H1's block until the tape fades, or a cap on the open rungs of a side (`wick_h9_kernel.py`).
Variants on the SAME windows / frozen variant / selector / tape as h6c, one pass: 0 = h6c reproduced (reconciled fill by fill to `h6-fills.csv.gz`), 1 = h6c + the H1 block (until the fade), 2 / 3 / 4 = h6c + a cap of 2 / 3 / 5 open positions of a side.
Setting ids written to the fills: 130 .. 134. Seen days only (2025-12-12 .. 2026-11-13), a description, nothing registered.
  PYTHONPATH=<code> python wick_h9.py run <attrs> <events> <watch> <out dir (frozen.npz)> [nproc]   |   python wick_h9.py agg <out dir> <kb dir> <h6 kb dir>"""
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
import wick_h1 as h1
import wick_h6 as h6
import wick_h9_kernel as hk
from coin_fit import AI, MINKNOWN, STEP, WARM, grid_filter, known_mask, ladder_of, tick_of

CAP = 100_000
PCAP = 50_000
# (variant, block, cap): block 1 = the H1 rule (until the fade), cap = open positions of a side at which a candidate fill is not taken
VAR = ((0, 0, 0), (1, 1, 0), (2, 0, 2), (3, 0, 3), (4, 0, 5))
SETTING = {0: 130, 1: 131, 2: 132, 3: 133, 4: 134}
NAMES = {0: "h6c (own floor, no rung rule)", 1: "h6c + H1 block (until the tape fades)", 2: "h6c + cap 2 open positions a side", 3: "h6c + cap 3 open positions a side", 4: "h6c + cap 5 open positions a side"}
FCOLS = wb.FCOLS3 + ("n_open",)
WCOLS = ("coin", "D", "wend", "vf", "nk", "n_sel", "status", "tape_end_ms", "variant", "fills", "blocked_fade", "blocked_cap")
S13 = h6.S13


def coin_job(job):
    sym, coin, A, ev, rank_c, wins = job
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    buf = np.zeros((CAP, 14))
    NV = len(VAR)
    cbs = [np.full((2, 3), np.nan) for _ in range(NV)]
    stk = [tuple(np.zeros(PCAP) for _ in range(3)) for _ in range(NV)]
    sti = [np.zeros(4, np.int64) for _ in range(NV)]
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
            Wr.append(wrow + [-1, 0, 0, 0])
            continue
        w0 = ((int(D - WARM)) // STEP) * STEP
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            wrow[6] = 1 if not ok else 2
            Wr.append(wrow + [-1, 0, 0, 0])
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
            Wr.append(wrow + [-1, 0, 0, 0])
            continue
        lb, lu = wb.rung_arrays(S13, feats, y, c, sg)
        lb, lu = np.ascontiguousarray(lb), np.ascontiguousarray(lu)
        dfl = float(wb.coin_floor(depth[kn]))
        nofade = np.full(ns1, np.nan)
        fstat, fthr = h1.tape_arrays(t, nv, w0, ns1)
        Wr.append(wrow + [-1, 0, 0, 0])
        for var, block, capk in VAR:
            ps = stk[var]
            si = sti[var]
            ns0 = int(si[0])                                     # drop the positions closed before this window starts (they can never be open at a decision of this window)
            keep = ps[2][:ns0] > D
            kn_ = int(keep.sum())
            for a_ in ps:
                a_[:kn_] = a_[:ns0][keep]
            si[0] = kn_
            b2, b3 = int(si[2]), int(si[3])
            n = hk.machines7(t, p, i0, i1, w0, y, c, sg, lb, lu, dfl, act, send, smin, smax, lad, tick, mode, 1.0, vf, prm, nofade, block, capk, fstat, fthr, cbs[var], ps[0], ps[1], ps[2], si, buf, 0)
            if si[1]:
                raise RuntimeError(f"position buffer overflow {int(si[1])}")
            if n > CAP:
                raise RuntimeError(f"row buffer overflow {n}")
            Wr.append(wrow[:8] + [var, n, int(si[2]) - b2, int(si[3]) - b3])
            if not n:
                continue
            r = buf[:n]
            rows = np.column_stack([np.full(n, coin), np.full(n, D), np.full(n, SETTING[var]), r[:, 0], r[:, 1], r[:, 2], lad[r[:, 2].astype(int)], r[:, 3:14]])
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
    np.savez_compressed(f"{outd}/run.npz", F=F, W=Wr, fcols=np.array(FCOLS), wcols=np.array(WCOLS), names=np.array([NAMES[v] for v, _, _ in VAR]), syms=np.array([str(s) for s in asyms]))
    print(f"run: coins {len(jobs)}, windows {len(Wr)}, fills {len(F)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:6], nproc=int(sys.argv[6]) if len(sys.argv) > 6 else 4)
    elif cmd == "agg":
        import wick_h9_agg
        wick_h9_agg.main(sys.argv[2:])
    else:
        raise SystemExit(f"unknown command {cmd}")
