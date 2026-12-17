#!/usr/bin/env python3
"""TK-1125 H8: the pieces that worked on some coins STACKED in one kernel, per coin, walk-forward (executor, 17.12.2026). Run stage.

Owner: «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» ·
«помнишь что главное турбо скорость везде всегда?» · «это должно быть именно подгонкой … важно адаптироваться к ним в моменте на монете свои рисунки».
Thesis (brief): stacking the pieces that worked on some coins makes one kernel that beats v2 on more coins than any single piece: H1's no-re-arm block until the tape fades, H2's buy guard armed only on the FIRST buy of a new
stack (the stack gap of the tables, 600 s), H4's stall entry (a taker after the first 1 s / 3 s with no new extreme; the per-coin choice of the entry mode from the coin's own earlier fills), H6's depth from the speed of the live leg.

Same machinery as v2 for every row (`wick_h8_kernel.machines8`, the event merge of `wick_h1_kernel.machines5` with the rung level of `wick_burst_kernel.machines4`): the frozen windows, selector (top 20 by 3-h NATR, armed 24 h), live Kalman
centre, 1-s range >= 1.5 sigma gate, exit = a maker at the live centre re-pegged every second (no clock), 500 $ a position, maker 1.4 / taker 3.5 bps, 4 ms order delay; the tape only up to the decision. The same rule on every coin.
Kernel rows (id: block / first-buy guard / depth):
  0 v2 (reconcile)            1 H1a = block only (reconcile with the stored H1 variant `h1a`)       2 FG = the first-buy guard alone (control: what H1's block adds in 3)
  3 S1 = H1a + FG              (the H4 overlay on 1 -> S2 = H1a + H4, on 3 -> S3 = H1a + FG + H4: `OV` table, see `wick_h4.py`: paired on the kernel fills, the entry is a virtual taker after a stall, the exit is the kernel's)
  H6 rows (depth rung j x V10 beyond the 10-s extreme, the coin's own floor, 10 rungs a side; `wick_h6.py`): 4 H6all (reconcile with the stored H6 run), 5 H6 = 4 + the per-coin rung rule (a rung is off at the window start when
  the coin's own earlier paper fills of that rung, >= 3 closed, lost in sum), 6 / 7 = H6all / H6 + H1a block, 8 / 9 = H6all / H6 + H1a + FG. The rung rule of a row reads the paper fills (all rungs on) of the SAME kernel row.
Seen data only (2025-12-12 .. 2026-11-13), a DESCRIPTION, not a registered trial.
Usage: PYTHONPATH=<code> python wick_h8.py run <attrs> <events> <watch> <wo-out-dir with frozen.npz> <out-dir> [nproc]   |   python wick_h8.py agg ... (wick_h8_agg.py)
Env: ONLY_SYMS=A,B (smoke), H8_VARS=0,1,2,3,6,7,8,9 (kernel rows to run; default all but the reconcile-only 4 / 5)."""
import os
import sys
import time
import multiprocessing as mp

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_burst as wb
import wick_h1 as h1
import wick_h2 as h2
import wick_h4 as h4
import wick_h8_kernel as k8
import wick_only as wo
from coin_fit import AI, MINKNOWN, STEP, WARM, ladder_of, tick_of, grid_filter, known_mask

LAT = wo.LAT
CAP = 400_000
GAP_MS = 600_000.0                    # the stack gap of the tables: entries of one side within 600 s = one stack (one break / burst)
RULE_MIN = 3                          # H6 rung rule: >= 3 earlier closed paper fills of the rung
S9 = wb.SETTINGS[9]
assert (S9["id"], S9["fam"], S9["W"], S9["gate"][0]) == (9, "V", 10, "g1"), S9
H6_LAD = np.array(S9["mult"], dtype=np.float64)

# id: (name, depth kind, block, first-buy guard, paper row the rung rule reads (None = no rule: all rungs on))
KROWS = {0: ("v2", "v2", 0, 0, None), 1: ("H1a", "v2", 1, 0, None), 2: ("FG", "v2", 0, 1, None), 3: ("H1a+FG", "v2", 1, 1, None),
         4: ("H6all", "h6", 0, 0, None), 5: ("H6", "h6", 0, 0, 4),
         6: ("H6all+H1a", "h6", 1, 0, None), 7: ("H6+H1a", "h6", 1, 0, 6),
         8: ("H6all+H1a+FG", "h6", 1, 1, None), 9: ("H6+H1a+FG", "h6", 1, 1, 8)}
SETTING = {k: 200 + k for k in KROWS}                          # the setting ids written to the fills
OVERLAY = {220: 1, 221: 3}                                     # H4 overlay setting -> the kernel row it sits on (S2 = 220 on H1a, S3 = 221 on H1a+FG)
FCOLS = ("coin", "D", "setting", "vid", "sd", "rung", "mult", "t_in", "p_in", "t_out", "p_out", "how", "net", "level", "centre", "fade_ms", "unit")
OVCOLS = ("coin", "D", "ov", "sd", "rung", "t_in", "p_in", "t_out", "how", "net_src", "n_hist", "mode", "taken", "t_e", "p_e", "net_h4") + tuple(f"ent{m}" for m in range(5)) + tuple(f"n{m}" for m in range(5))
WCOLS = wo.WCOLS2


def coin_floor(depth_known, q=15.0):
    """H6: the coin's own floor (sigma) = the q-quantile of the finite positive depths of its earlier known wicks (as `wick_h6` / `wick_burst.coin_floor` of the H6 branch; needs >= 1 such depth)."""
    d = depth_known[np.isfinite(depth_known) & (depth_known > 0)]
    return float(np.percentile(d, q))


def rule_on(hist, D, nr):
    """H6 rung rule: bool (2 x nr), a rung r (both sides) is OFF when the coin's earlier paper fills of r (t_out < D) number >= RULE_MIN and lost in sum. hist rows = (rung, t_out, net)."""
    on = np.ones(2 * nr, bool)
    if not hist:
        return on
    h = np.asarray(hist, dtype=np.float64)
    m = h[:, 1] < D
    if m.sum() < RULE_MIN:
        return on
    h = h[m]
    for r in range(nr):
        x = h[h[:, 0] == r]
        if len(x) >= RULE_MIN and x[:, 2].sum() < 0:
            on[r] = False
            on[nr + r] = False
    return on


def coin_job(job):
    sym, coin, A, ev, rank_c, wins = job
    only = [int(v) for v in os.environ.get("H8_VARS", "0,1,2,3,6,7,8,9").split(",") if v != ""]
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    buf = np.zeros((CAP, 13))
    st = wo.SETTINGS[wo.headline_id(0)]
    prm = st["prm"]
    lat2, turn2 = float(prm[0]), float(prm[3])
    twait2 = 600_000.0 if prm[lv.P_NEW] > 0 else float(prm[lv.P_TIMEOUT])
    prm6 = wo._prm()
    lat6, turn6 = float(prm6[0]), float(prm6[3])
    twait6 = 600_000.0 if prm6[10] > 0 else float(prm6[1])
    F, Wr, OV = [], [], []
    cbs = {k: np.full((2, 3), np.nan) for k in KROWS}                  # block state per kernel row, carried across the coin's windows
    lbs = {k: np.full(1, np.nan) for k in KROWS}                       # time of the last accepted buy fill per row (the stack test of the first-buy guard)
    hist = {k: [] for k in KROWS}                                      # (rung, t_out, net) of every fill of the row (the paper rows feed the rung rule of the ruled rows)
    diverged = {k: False for k in KROWS}                               # a ruled row has left its paper row (a rung was off in some window)
    h4hist = {s: [] for s in OVERLAY}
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
        if not act.any():
            Wr.append(wrow)
            continue
        send, smin, smax = lv.second_arrays(t, p, float(w0), LAT, len(c))
        fstat, fthr = h1.tape_arrays(t, nv, w0, len(c))
        g1 = h2.guard_state(y, *h2.G1)
        mode, fi = wo.VARIANT[vf]
        f2 = st["fs"][fi]
        lad2 = np.array(st["lad"][1], dtype=np.float64)
        lb2 = (np.vstack([c, c]), np.vstack([sg, sg]))
        if any(KROWS[k][1] == "h6" for k in only):
            feats = wb.burst_features(t, p, w0, ns + 1, y, c)
            lb6 = tuple(np.ascontiguousarray(a) for a in wb.rung_arrays(S9, feats, y, c, sg))
            try:
                floor6 = coin_floor(depth[kn])
            except Exception:
                floor6 = 0.0
        snap_cb = {k: cbs[k].copy() for k in KROWS}
        snap_lb = {k: lbs[k].copy() for k in KROWS}
        rows_of = {}
        for k in sorted(only):
            name, kind, block, gmode, rule_from = KROWS[k]
            if rule_from is not None and rule_from not in only:
                continue
            if kind == "v2":
                lbase, lunit = lb2
                lad, dfl, ff, lat, turn, twait = lad2, 0.0, f2, lat2, turn2, twait2
            else:
                lbase, lunit = lb6
                lad, dfl, ff, lat, turn, twait = H6_LAD, float(floor6), 1.0, lat6, turn6, twait6
            nr = len(lad)
            on = np.ones(2 * nr, bool) if rule_from is None else rule_on(hist[rule_from], D, nr)
            if rule_from is not None and not diverged[k] and on.all():           # the ruled row still equals its paper row: share the rows and the paper's new state
                rows_of[k] = rows_of[rule_from]
                cbs[k] = cbs[rule_from].copy()
                lbs[k] = lbs[rule_from].copy()
                continue
            if rule_from is not None and not diverged[k]:                       # the first window with an off rung: the row starts from the paper row's state AT THE WINDOW START
                cbs[k] = snap_cb[rule_from].copy()
                lbs[k] = snap_lb[rule_from].copy()
                diverged[k] = True
            n = k8.machines8(t, p, i0, i1, w0, y, c, sg, lbase, lunit, dfl, act, send, smin, smax, lad, on, tick, mode, ff, vf, lat, turn, twait, 1 if kind == "h6" else 0, block, gmode, g1, GAP_MS, fstat, fthr, cbs[k], lbs[k], buf, 0)
            if n > CAP:
                raise RuntimeError(f"row buffer overflow {n}")
            rows_of[k] = buf[:n].copy() if n else None
        for k, r in rows_of.items():
            if r is None:
                continue
            lad_k = lad2 if KROWS[k][1] == "v2" else H6_LAD
            F.append(np.column_stack([np.full(len(r), coin), np.full(len(r), D), np.full(len(r), SETTING[k]), r[:, 0], r[:, 1], r[:, 2], lad_k[r[:, 2].astype(int)], r[:, 3:13]]))
            hist[k].extend(zip(r[:, 2].tolist(), r[:, 5].tolist(), r[:, 8].tolist()))
        for ov, src in OVERLAY.items():                                           # H4: the per-coin entry mode on the fills of the kernel row `src`
            r = rows_of.get(src)
            if r is None:
                continue
            m_pick, nh = h4.pick(h4hist[ov], D)
            new = []
            for q in r:
                fo = MK_F if int(q[7]) in (0, 7) else TK_F
                fd = dict(sd=float(q[1]), p_in=float(q[4]), t_in=float(q[3]), p_out=float(q[6]), t_out=float(q[5]), fee_out=fo)
                ent, net, te, pe = h4.sim_fill(t, p, nv, fd)
                taken = bool(ent[m_pick])
                net_h4 = float(net[m_pick]) if taken else 0.0
                OV.append([coin, D, ov, q[1], q[2], q[3], q[4], q[5], q[7], q[8], nh, m_pick, float(taken), float(te[m_pick]) if taken else np.nan, float(pe[m_pick]) if taken else np.nan, net_h4]
                          + [float(x) for x in ent] + [float(x) for x in net])
                new.append(dict(t_out=fd["t_out"], net=net))
                if taken:
                    lad_k = lad2 if KROWS[src][1] == "v2" else H6_LAD
                    F.append(np.array([[coin, D, ov, q[0], q[1], q[2], lad_k[int(q[2])], float(te[m_pick]), float(pe[m_pick]), q[5], q[6], q[7], net_h4, q[9], q[10], q[11], q[12]]]))
            h4hist[ov].extend(new)
        Wr.append(wrow)
    Fa = np.concatenate(F) if F else np.zeros((0, len(FCOLS)))
    return sym, Fa, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS)), np.array(OV, dtype=np.float64).reshape(-1, len(OVCOLS)), tape.fallback


MK_F, TK_F = cf.MK, cf.TK


def stage_run(attrs_path, events_path, watch_path, wod, outd, nproc=8):
    os.makedirs(outd, exist_ok=True)
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    Wf = np.load(f"{wod}/frozen.npz")["Wf"]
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
    Fs, Ws, Os, fb = [], [], [], 0
    with mp.Pool(nproc) as pool:
        for k, (sym, Fa, Wr, Ov, f) in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            Fs.append(Fa)
            Ws.append(Wr)
            Os.append(Ov)
            fb += f
            print(f"{k + 1} / {len(jobs)} {sym}: windows {len(Wr)}, fills {len(Fa)}, {time.time() - t0:.0f} s", flush=True)
    F = np.concatenate(Fs) if Fs else np.zeros((0, len(FCOLS)))
    Wr = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS)))
    Ov = np.concatenate(Os) if Os else np.zeros((0, len(OVCOLS)))
    np.savez_compressed(f"{outd}/run.npz", F=F, W=Wr, OV=Ov, fcols=np.array(FCOLS), wcols=np.array(WCOLS), ovcols=np.array(OVCOLS), asyms=np.array([str(a) for a in asyms]))
    print(f"run: coins {len(jobs)}, windows {len(Wr)}, fills {len(F)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:7], nproc=int(sys.argv[7]) if len(sys.argv) > 7 else 8)
    elif cmd == "agg":
        import wick_h8_agg
        wick_h8_agg.main(sys.argv[2:])
    else:
        raise SystemExit(f"unknown command {cmd}")
