#!/usr/bin/env python3
"""TK-1125 K8 / K4 / switch on h6c: a first maker take at 1-2 leg speeds above the entry, an insurance stop, and a per-coin switch between them and the far target, decided in the moment. Run stage.
Owner: «Мпп мпу и все все если есть с графиками то отдавай» · «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «лимитки следуют за ценой» · «помнишь что главное турбо скорость везде всегда?»
Thesis (brief): a first maker take at 1-2 leg speeds (V10) above the entry, plus an insurance stop at 2 x the entry-to-centre distance, both switched per coin in the moment from the coin's own earlier fills, removes the UAI-type giveback
(16 of 18 losers were in profit first) without cutting BR, BULLA or AGT.
Variants on the SAME windows / frozen variant / selector / tape as h6c (the setting 13 ladder of `wick_h6.py`), one pass; every fixed rule is its own REAL run (a freed rung can fill again in the same leg), the switch runs are real runs too:
  0 far target = h6c (reconciled fill by fill to `h6-fills.csv.gz`) | 1 take 1 V | 2 take 2 V | 3 stop 2 x dist | 4 take 1 V + stop | 5 take 2 V + stop | 6 switch, all earlier resolved fills | 7 switch, the 20 latest resolved fills.
Setting ids written to the fills: 180 .. 187. Seen days only (2025-12-12 .. 2026-11-13), a description, nothing registered.
  PYTHONPATH=<code> python wick_k8.py run <attrs> <events> <watch> <out dir (frozen.npz)> [nproc]   |   python wick_k8.py agg <out dir> <kb dir> <h6 kb dir>"""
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
from coin_fit import AI, MINKNOWN, STEP, WARM, grid_filter, known_mask, ladder_of, tick_of

CAP = 100_000
LCAP = 30_000
RTAKE = np.array([0.0, 1.0, 2.0, 0.0, 1.0, 2.0])               # the take in multiples of V10 (0 = off)
RSTOP = np.array([0.0, 0.0, 0.0, 2.0, 2.0, 2.0])               # the stop in multiples of the entry-to-centre distance (0 = off)
RULE_NAMES = ("far", "take1V", "take2V", "stop2d", "take1V+stop", "take2V+stop")
GUARD = int(os.environ.get("K8_GUARD", "1"))                       # 1 = ONE ORDER PER PRICE (rungs of a side that land on one tick are one order); 0 = h6c as it was (the reconcile run)
NMIN = 10                                                      # the switch needs this many fills resolved under every rule
SWN = 20                                                       # variant 7: the latest resolved fills
# (variant, fixed rule, swmode)
VAR = ((0, 0, 0), (1, 1, 0), (2, 2, 0), (3, 3, 0), (4, 4, 0), (5, 5, 0), (6, 0, 1), (7, 0, 2))
SETTING = {v: 180 + v for v in range(8)}
NAMES = {0: "h6c (far target)", 1: "take 1 V", 2: "take 2 V", 3: "stop 2 x dist", 4: "take 1 V + stop", 5: "take 2 V + stop", 6: "switch (all resolved fills)", 7: "switch (20 latest resolved fills)"}
FCOLS = wb.FCOLS3 + ("rule", "mfe", "mae", "t_res", "nmsg")
WCOLS = ("coin", "D", "wend", "vf", "nk", "n_sel", "status", "tape_end_ms", "variant", "fills", "n_act", "n_amend")
S13 = h6.S13


def ladder_amends(act, lb, lu, dfl, c, sg, lad, tick, guard=0):
    """Order messages of the ladder (the critic's A9 counted 20 rungs x every gate-active second): the rung orders that EXIST in a second (gate active, finite positive unit, not under the coin's floor) and whose level differs from the previous
    second's or that were not resting in it = a place / amend. The same for every variant (the ladder is the same). Only the entry-side orders; a rung inside a position sends nothing (ignored: an upper bound)."""
    tot = 0
    for sdi, sd in ((0, 1.0), (1, -1.0)):
        base, unit = lb[sdi], lu[sdi]
        okb = act.astype(bool) & np.isfinite(base) & np.isfinite(unit) & (unit > 0) & np.isfinite(sg)
        Ls = []
        for d_ in lad:
            raw = np.where(okb, base - sd * d_ * unit, 0.0)
            L = np.floor(raw / tick + 1e-9) * tick if sd > 0 else np.ceil(raw / tick - 1e-9) * tick
            alive = okb & ((sd * (c - L)) >= dfl * sg)
            if guard:                                              # one order per price: a rung on the level of a nearer rung has no order
                for L2 in Ls:
                    alive = alive & ~(L2 == L)
                Ls.append(L)
            prev_alive = np.concatenate([[False], alive[:-1]])
            prev_L = np.concatenate([[0.0], L[:-1]])
            tot += int((alive & ~(prev_alive & (prev_L == L))).sum())
    return tot


def coin_job(job):
    sym, coin, A, ev, rank_c, wins = job
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    buf = np.zeros((CAP, 18))
    NV = len(VAR)
    lt = [np.zeros(LCAP) for _ in range(NV)]
    lnet = [np.zeros((LCAP, len(RTAKE))) for _ in range(NV)]
    lst = [np.zeros(2, np.int64) for _ in range(NV)]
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
        Wr.append(wrow + [-1, 0, int(act.sum()), ladder_amends(act, lb, lu, dfl, c, sg, lad, tick, GUARD)])
        for var, rule, swm in VAR:
            n = kk.machines8(t, p, i0, i1, w0, y, c, sg, lb, lu, dfl, act, send, smin, smax, lad, tick, mode, 1.0, vf, prm, RTAKE, RSTOP, rule, swm, SWN, NMIN, GUARD, lt[var], lnet[var], lst[var], buf, 0)
            if lst[var][1]:
                raise RuntimeError(f"switch log overflow {int(lst[var][1])}")
            if n > CAP:
                raise RuntimeError(f"row buffer overflow {n}")
            Wr.append(wrow[:8] + [var, n, 0, 0])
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
    np.savez_compressed(f"{outd}/run.npz", F=F, W=Wr, fcols=np.array(FCOLS), wcols=np.array(WCOLS), names=np.array([NAMES[v] for v, _, _ in VAR]), syms=np.array([str(s) for s in asyms]))
    print(f"run: coins {len(jobs)}, windows {len(Wr)}, fills {len(F)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:6], nproc=int(sys.argv[6]) if len(sys.argv) > 6 else 4)
    elif cmd == "agg":
        import wick_k8_agg
        wick_k8_agg.main(sys.argv[2:])
    else:
        raise SystemExit(f"unknown command {cmd}")
