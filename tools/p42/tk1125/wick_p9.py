#!/usr/bin/env python3
"""TK-1125 round-2 P9 (turbo-critic record spec v3 §6, row P9): R6's selector «top N by the H-h NATR, re-ranked every hour, NO wick memory» on R0's GATE cell (approach share R10 / R60 >= 0.33, the E1 centre exit, live), at the four grid phases (+0 / +250 / +500 / +750 ms), with P3's 1-s marks. Run stage (tables: `wick_p9_agg.py`).
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!»
Thesis (brief): R6's selector was tested on the ungated base and was not different; on R0's gate cell the selector may lower the tail, or show that the gate already does the selector's work.

What runs. R6's five selector cells (`wick_r6.py`, its parameters, no new grid: top 20 / 3 h = the asked cell, top 10 / 3 h, top 40 / 3 h, top 20 / 1 h, top 20 / 6 h), the list windows of `wick_r6.list_windows` (the same rank tables, `rank-natr{1,3,6}h.npz`), the E1 ladder (W10 s, the coin's own p15 floor with the pooled 15 sigma under 2 known depths), the 1-s grid clock shifted by the phase, 4 ms,
maker 0.014 % / taker 0.035 %, one order per price across the coin's windows of the cell (one ledger per cell and phase), no cap, no re-entry, the live centre exit; the engine is `wick_p7_kernel.gen_p7` with rp = 0 (= `wick_r3_kernel.gen_r3` fill by fill, the unit test of `test_wick_p7.py`). The marks are P3's (every open position marked at each 1-s close).
A CELL = (phase, selector (N, H), gate share_min): gate 0.33 = R0's gate cell on the selector's list; gate 0 = the SAME list ungated, the reference of the record's §1.2 null (a random refusal of the ungated fills at the gated cell's own fill share). Both gates of one window share the tape slice, the grid filter, the features and the rung arrays (they differ only in the kernel call); the four phases of one window share the tape slice (one decode).
Control: the ungated cell at phase 0 is R6's stored cell fill by fill (`test_wick_p9.py`, `wick_p9_agg.py`).
Usage: P9_PHASES=0,250,500,750 P9_SELS=20:3,10:3,40:3,20:1,20:6 R3_TAG=p9 python wick_p9.py run <attrs.npz> <events.npz> <watch.npz> <unused dir> <out dir> [nproc]"""
import os
import sys

os.environ["P3_ENGINE"] = "r3"                               # wick_p3 reads it at import: the R3 driver's window rows and the gen_r3 row layout (NETCOL 14)
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_r3 as wr
import wick_r6 as r6
import wick_p7_kernel as pk7
import wick_p3 as p3

cf, lv, wo, wb, ek = wr.cf, wr.lv, wr.wo, wr.wb, wr.ek
GATE = 0.33                                                  # R0's gate cell: approach share R10 / R60 >= 0.33 (`wick_r3.GATE`)
SHARES = (GATE, 0.0)                                         # per selector and phase: k = 0 gated, k = 1 the same list ungated
GNAME = {GATE: f"gate{GATE:g}", 0.0: "nogate"}
WCOLS = ("cfg", "coin", "D", "wend", "src", "status", "n_act", "floor", "n_fills", "rej_target", "rej_gate", "rej_price", "rej_cap", "nk", "fl_src", "fallback")
# status: 0 ran, 1 tape missing, 2 tape short, 5 no armed second   (nk = known wicks at D, fl_src 1 = the coin's own floor, 0 = pooled DFLOOR)


def parse_sels(s):
    out = []
    for x in (s or "20:3,10:3,40:3,20:1,20:6").split(","):
        n, h = x.split(":")
        out.append((int(n), int(h)))
    return out


def parse_phases(s):
    return [int(x) for x in (s or "0,250,500,750").split(",")]


SELS = parse_sels(os.environ.get("P9_SELS", ""))
PHASES = parse_phases(os.environ.get("P9_PHASES", ""))
RANKDIR = os.environ.get("P9_RANKDIR", "/data/tk1125/wick-p9/ranks")


def flat(pi, s, g):
    """The cell index of (phase index, selector index, gate index 0 = gated / 1 = ungated)."""
    return (pi * len(SELS) + s) * 2 + g


def make_cells():
    return [(ph, N, H, SHARES[g]) for ph in PHASES for (N, H) in SELS for g in (0, 1)]


def cell_name(c):
    ph, N, H, share = c
    return f"ph{int(ph)}|top{int(N)}-natr{int(H)}h-{GNAME[float(share)]}"


CELLS = make_cells()


def coin_job(job):
    """`wick_r6.coin_job` (list mode) with the gate, the phase and P3's marks: per window (selector s, D, E) one tape decode, then per phase one grid filter / feature pass and two kernel calls (gated, ungated)."""
    sym, coin, A, _ev, rank_by_sel, wins = job
    tape = wo.Tape(sym)
    t_last, depth = A[:, wr.AI["t_last"]], A[:, wr.AI["depth_sig"]]
    nS, nP = len(SELS), len(PHASES)
    led = [(np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(1, np.int64)) for _ in range(len(CELLS))]
    out = np.zeros((16384, pk7.NOUT))
    F, Wr = [], []
    twait = 600_000.0
    rp0 = np.zeros(16)                                       # the live centre exit
    sel_new = [dict(name="", n=N, k=0, w=lv.H24, extra="") for N, _H in SELS]
    for s, D, wend, src in wins:                             # (selector index, D, wend, src) in time order
        s, D, wend, src = int(s), float(D), float(wend), int(src)
        kn = wr.known_mask(t_last, D)
        nk = int(kn.sum())
        dep = depth[kn]
        dep = dep[np.isfinite(dep) & (dep > 0)]
        if len(dep) >= r6.MINDEP:
            dfl, fl_src = float(wb.coin_floor(depth[kn])), 1
        else:
            dfl, fl_src = float(wb.DFLOOR), 0
        wbase = ((int(D - wr.WARM)) // wr.STEP) * wr.STEP
        fb0 = tape.fallback
        t, pe8, nv, ok = tape.slice2(D - wr.WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        fbd = tape.fallback - fb0
        if not ok or len(t) < 1000:
            for pi in range(nP):
                for g in (0, 1):
                    Wr.append([flat(pi, s, g), coin, D, wend, src, 1 if not ok else 2, 0, np.nan, 0, 0, 0, 0, 0, nk, fl_src, fbd])
            continue
        p = pe8.astype(np.float64) / 1e8
        i0 = int(np.searchsorted(t, D, side="left"))
        i1 = int(np.searchsorted(t, wend, side="right"))
        tick = wr.tick_of(pe8[i0:])
        for pi, ph in enumerate(PHASES):
            w0 = wbase + ph
            ns = (int(t[-1]) - w0) // wr.STEP + 1
            y, c, sg = wr.grid_filter(t, p, w0, ns)
            us = w0 + np.arange(ns + 1, dtype=np.int64) * wr.STEP
            lo, hi = int(np.searchsorted(us, D)), int(np.searchsorted(us, wend, side="right"))
            sel = np.zeros(ns + 1, np.int8)
            sel[lo:hi] = lv.gate_masks(us[lo:hi], np.zeros(0, np.int64), None, None, rank_by_sel[s], sel_new[s], False)
            r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
            act = wo.gate_mask(sel, r1, sg, 1.5)
            if not act.any():
                for g in (0, 1):
                    Wr.append([flat(pi, s, g), coin, D, wend, src, 5, 0, dfl, 0, 0, 0, 0, 0, nk, fl_src, fbd])
                continue
            feats = wb.burst_features(t, p, w0, ns + 1, y, c)
            lb, lu = wb.rung_arrays(wr.S13, feats, y, c, sg)
            lb, lu = np.ascontiguousarray(lb), np.ascontiguousarray(lu)
            send, smin, smax = lv.second_arrays(t, p, float(w0), wr.LATV, len(c))
            r10a = np.ascontiguousarray(feats[10][2], dtype=np.float64)
            r60a = np.ascontiguousarray(feats[60][2], dtype=np.float64)
            for g in (0, 1):
                k = flat(pi, s, g)
                lt, lp, ls, ln = led[k]
                nrej = np.zeros(4, np.int64)
                nc = pk7.gen_p7(t, p, i0, i1, w0, y, c, sg, lb, lu, dfl, act, send, smin, smax, wr.LAD, tick, wr.LATV, 0.25, twait, lt, lp, ls, ln, r10a, r60a, float(SHARES[g]), 0, 1, 0, rp0, out, nrej)
                if nc > out.shape[0]:
                    raise RuntimeError(f"fill buffer overflow {nc}")
                Wr.append([k, coin, D, wend, src, 0, int(act.sum()), dfl, int(nc), int(nrej[0]), int(nrej[1]), int(nrej[2]), int(nrej[3]), nk, fl_src, fbd])
                if nc:
                    if wr.MTM_HOOK is not None:
                        wr.MTM_HOOK(k, t, p, out[:nc])
                    F.append(np.column_stack([np.full(nc, k), np.full(nc, coin), np.full(nc, D), np.full(nc, src), out[:nc]]))
    return sym, F, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS)), tape.fallback


def build_jobs(attrs_path, events_path, watch_path, srcd):
    """The coin jobs: (sym, coin id = the watch name index, A, None, [rank column per selector], wins [(selector index, D, E, 0)]) -> (jobs, names). The rank tables are R6's (cached in P9_RANKDIR; 3 h = the stored watch.npz)."""
    z = np.load(attrs_path, allow_pickle=True)
    M, asyms = z["M"], [str(s) for s in z["syms"]]
    names, ranks, info = r6.get_ranks(watch_path, [h for _, h in SELS], RANKDIR, 4)
    widx = {s: i for i, s in enumerate(names)}
    aidx = {s: i for i, s in enumerate(asyms)}
    only = set(os.environ.get("P9_ONLY", "").split(",")) - {""}
    jobs = []
    for sym in names:
        if only and sym not in only:
            continue
        wins = []
        for s, (N, H) in enumerate(SELS):
            for D, E in r6.list_windows(ranks[H][:, widx[sym]], N, lv.T_END):
                wins.append((s, D, E, 0))
        if not wins:
            continue
        wins.sort(key=lambda x: (x[1], x[0]))
        c = aidx.get(sym, -1)
        A = M[M[:, wr.AI["coin"]] == c] if c >= 0 else np.zeros((0, M.shape[1]))
        jobs.append((sym, widx[sym], A, None, [ranks[H][:, widx[sym]] for (N, H) in SELS], wins))
    jobs.sort(key=lambda j: -len(j[5]))
    return jobs, names


wr.CELLS = CELLS                                             # wick_p3.stage_run reads the cells, their names, the window columns and the coin job from `wick_r3`
wr.cell_name = cell_name
wr.coin_job = coin_job
wr.build_jobs = build_jobs
wr.WCOLS = WCOLS

if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        p3.stage_run(*sys.argv[2:7], nproc=int(sys.argv[7]) if len(sys.argv) > 7 else 4)
    else:
        raise SystemExit(f"unknown command {cmd}")
