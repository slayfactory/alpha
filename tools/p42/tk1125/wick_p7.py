#!/usr/bin/env python3
"""TK-1125 round-2 P7 (turbo-critic record spec v3 §6, row P7): R3's cap and the arm A3 on the FROZEN-CENTRE base, at the four grid phases, with the mark-to-market column of P3. Run stage (tables: `wick_p7_agg.py`).
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!» · «повторный вход - не знаю» (re-entry is a measured column only, never a recommended cell).
Thesis (brief): on the frozen-centre base, R3's cap and arm A3 change the tail rather than only adding money, read against the critic's §1.2 null across 4 grid phases.

What runs. The same 1 835 armed windows, the E1 ladder (W10 s, the coin's own p15 floor), the 1-s grid clock shifted by R3_PHASE ms, 4 ms, maker 0.014 % / taker 0.035 %, one order per price across windows, as `wick_r3.py`; the engine state is `wick_p7_kernel.gen_p7`
(= `wick_r3_kernel.gen_r3` with the exit as a parameter). The marks are P3's (`wick_p3.py` with `P3_ENGINE=r3`: every open position marked at each 1-s close, the largest drawdown of the marked equity and of the realised equity on the same grid).
A CELL = (gate share_min on 10 / 60 s, cap_n, cap_mode, re-entry, frozen-centre lag L s (0 = the live centre exit), arm window minutes, arm wick count k):
  exit   L = 0  the E1 centre exit (the control cells L0 / L1: fill by fill the stored E1 base and R0's gate cell of that phase);  L > 0  the centre frozen at the leg start, L seconds before the decision second (E2's ctrfrzLs, the family that was «different» in E2), no stop, no time-out, closed at the tape end otherwise
  cap    n same-side positions of the coin open at the entry ms, over the open ledger of the coin ACROSS windows; the refused rung is re-armed at the next decision second (mode 1, the engine: a standing order waits for a free slot)
  re     re-entry (a): after a centre exit (how 0) the same rung is re-armed at the next print; a measured column only
  arm    A3 as the selector's own knob: `levers.SELECTORS[MAIN_SEL]` («top 20, armed 24 h», k = 1 wick) with the window w and the count k changed; the stored windows cover the 24-h arms and the 72-h arms of the list, so 3 / 6 / 12 h, 1 h and k = 2 / 3 are subsets and 72 h is the selector's own 72-h row. A5 (>= MINKNOWN earlier wicks) and A1 (top 20 list) stay.
Cells: P7_CELLS = "share:cap:mode:re:lag:armw:armk,..." (default: the list of `default_cells()`). Coins: R3_ONLY. Usage: R3_PHASE=250 R3_TAG=p7-ph250 python wick_p7.py run <attrs.npz> <events.npz> <watch.npz> <dir with frozen.npz, skipped.npz> <out dir> [nproc]"""
import os
import sys

os.environ["P3_ENGINE"] = "r3"                               # wick_p3 reads it at import: the R3 driver's windows and the gen_r3 row layout (NETCOL 14)
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_r3 as wr
import wick_p7_kernel as pk7
import wick_p3 as p3

cf, lv, wo, wb, ek = wr.cf, wr.lv, wr.wo, wr.wb, wr.ek
GATE = 0.33
ARM0 = (1440, 1)                                             # the main selector: armed 24 h after >= 1 known wick
LAGS = (10, 30, 60)                                          # E2's frozen-centre family


def default_cells():
    """(share, cap, mode, re, lag, armw min, armk). L0 / L1 = controls (live centre), F* = the frozen-centre base (lag 30 s) and what R3 / A3 do to it, Z* = the other two lags of the frozen family, alone."""
    L = 30
    c = [(0.0, 0, 1, 0, 0, *ARM0), (GATE, 0, 1, 0, 0, *ARM0)]                              # L0 = E1 base, L1 = R0's gate cell, live centre exit
    c.append((0.0, 0, 1, 0, L, *ARM0))                                                       # F0 = the frozen-centre base
    for cap in (6, 4, 2):
        c.append((0.0, cap, 1, 0, L, *ARM0))                                                 # R3 cap on F0
    for cap in (0, 4, 2):
        c.append((0.0, cap, 1, 1, L, *ARM0))                                                 # re-entry (a): a measured column
    for w, k in ((60, 1), (180, 1), (360, 1), (720, 1), (4320, 1), (1440, 2), (1440, 3)):
        c.append((0.0, 0, 1, 0, L, w, k))                                                    # A3 alone on F0
    for cap in (0, 4, 2):
        c.append((GATE, cap, 1, 0, L, *ARM0))                                                # the frozen centre under R0's gate, alone and with a cap
    for lag in (10, 60):
        c.append((0.0, 0, 1, 0, lag, *ARM0))                                                 # the other frozen lags, alone
    return c


def parse_cells(s):
    if not s:
        return default_cells()
    out = []
    for x in s.split(","):
        a = x.split(":")
        out.append((float(a[0]), int(a[1]), int(a[2]), int(a[3]), int(a[4]), int(a[5]), int(a[6])))
    return out


def cell_name(c):
    g, cap, mode, re_, lag, aw, ak = c
    ex = "live" if lag == 0 else f"frz{lag}"
    s = f"{ex}-" + ("nogate" if g <= 0 else f"gate{g:g}") + "-" + ("capnone" if cap <= 0 else f"cap{cap}") + f"-re{'on' if re_ else 'off'}"
    if cap > 0 and mode == 0:
        s += "-capdrop"
    if (aw, ak) != ARM0:
        s += f"-arm{aw}m{ak}k"
    return s


def rp_of(lag):
    rp = np.zeros(16)
    if lag > 0:
        rp[10] = 1.0
        rp[11] = float(lag)
    return rp


CELLS = parse_cells(os.environ.get("P7_CELLS", ""))


def coin_job(job):
    """`wick_r3.coin_job` with the exit and the arm per cell (everything else is that function's, line by line)."""
    sym, coin, A, ev, rank_c, wins = job
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, wr.AI["t_last"]], A[:, wr.AI["depth_sig"]], A[:, wr.AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    nC = len(CELLS)
    led = [(np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(1, np.int64)) for _ in range(nC)]
    rps = [rp_of(c[4]) for c in CELLS]
    arms = sorted({(c[5], c[6]) for c in CELLS})
    out = np.zeros((16384, pk7.NOUT))
    F, Wr = [], []
    twait = 600_000.0
    for D, wend, vf, src in wins:
        D, wend, vf, src = float(D), float(wend), int(vf), int(src)
        kn = wr.known_mask(t_last, D)
        nk = int(kn.sum())
        wrow = [-1, coin, D, wend, src, 0, 0, np.nan, 0, 0, 0, 0, 0]
        ladder = wr.ladder_of(depth[kn]) if nk >= 2 else None
        if ladder is None or nk < wr.MINKNOWN:
            wrow[5] = 4
            Wr.append(wrow)
            continue
        w0 = ((int(D - wr.WARM)) // wr.STEP) * wr.STEP + wr.PHASE
        t, pe8, nv, ok = tape.slice2(D - wr.WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            wrow[5] = 1 if not ok else 2
            Wr.append(wrow)
            continue
        ns = (int(t[-1]) - w0) // wr.STEP + 1
        p = pe8.astype(np.float64) / 1e8
        i0 = int(np.searchsorted(t, D, side="left"))
        i1 = int(np.searchsorted(t, wend, side="right"))
        tick = wr.tick_of(pe8[i0:])
        y, c, sg = wr.grid_filter(t, p, w0, ns)
        us = w0 + np.arange(ns + 1, dtype=np.int64) * wr.STEP
        lo, hi = int(np.searchsorted(us, D)), int(np.searchsorted(us, wend, side="right"))
        predA = lv.predict_class(cls, t_last, D)[0] == 0
        r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
        acts = {}
        for aw, ak in arms:                                  # the A3 arm: the main selector with the window and the count changed
            sel = np.zeros(ns + 1, np.int8)
            sel[lo:hi] = lv.gate_masks(us[lo:hi], tk, retk, retflag, rank_c, dict(lv.SELECTORS[wo.MAIN_SEL], w=aw, k=ak), predA)
            acts[(aw, ak)] = wo.gate_mask(sel, r1, sg, 1.5)
        dfl = float(wb.coin_floor(depth[kn]))
        if not any(a.any() for a in acts.values()):
            wrow[6], wrow[7], wrow[5] = 0, dfl, 5
            Wr.append(wrow)
            continue
        feats = wb.burst_features(t, p, w0, ns + 1, y, c)
        lb, lu = wb.rung_arrays(wr.S13, feats, y, c, sg)
        lb, lu = np.ascontiguousarray(lb), np.ascontiguousarray(lu)
        send, smin, smax = lv.second_arrays(t, p, float(w0), wr.LATV, len(c))
        r10a = np.ascontiguousarray(feats[10][2], dtype=np.float64)
        r60a = np.ascontiguousarray(feats[60][2], dtype=np.float64)
        for k, cl in enumerate(CELLS):
            act = acts[(cl[5], cl[6])]
            if not act.any():
                Wr.append([k, coin, D, wend, src, 5, 0, dfl, 0, 0, 0, 0, 0])
                continue
            lt, lp, ls, ln = led[k]
            nrej = np.zeros(4, np.int64)
            nc = pk7.gen_p7(t, p, i0, i1, w0, y, c, sg, lb, lu, dfl, act, send, smin, smax, wr.LAD, tick, wr.LATV, 0.25, twait, lt, lp, ls, ln, r10a, r60a, float(cl[0]), int(cl[1]), int(cl[2]), int(cl[3]), rps[k], out, nrej)
            if nc > out.shape[0]:
                raise RuntimeError(f"fill buffer overflow {nc}")
            Wr.append([k, coin, D, wend, src, 0, int(act.sum()), dfl, int(nc), int(nrej[0]), int(nrej[1]), int(nrej[2]), int(nrej[3])])
            if nc:
                if wr.MTM_HOOK is not None:
                    wr.MTM_HOOK(k, t, p, out[:nc])
                F.append(np.column_stack([np.full(nc, k), np.full(nc, coin), np.full(nc, D), np.full(nc, src), out[:nc]]))
    return sym, F, np.array(Wr, dtype=np.float64).reshape(-1, len(wr.WCOLS)), tape.fallback


wr.CELLS = CELLS                                             # wick_p3.stage_run reads the cells, their names and the coin job from `wick_r3`
wr.cell_name = cell_name
wr.coin_job = coin_job

if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        p3.stage_run(*sys.argv[2:7], nproc=int(sys.argv[7]) if len(sys.argv) > 7 else 2)
    else:
        raise SystemExit(f"unknown command {cmd}")
