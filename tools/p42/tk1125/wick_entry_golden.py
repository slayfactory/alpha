#!/usr/bin/env python3
"""TK-1125 Rust entry engines (`src/wickentry/`): the golden fixture of the unit tests. A synthetic tape built by an integer generator (the Rust test rebuilds the SAME tape), run through the REAL numba kernels and grid
helpers of the Python research code (`wick_p5.coin_job`'s steps for ENGINE r3 / r2); the expected arrays and fills go to `src/wickentry/testdata/golden.txt`. Computing code is Rust (В-339): this script is the reference
the Rust port is held to until the port is the only path; it is glue around the old kernels, nothing new is computed here.
Owner: «я не писал переделываем в раст. я писал всё в раст».
Run on srv (numba): PYTHONPATH=<a copy of tools/p42/tk1125> /data/tk592/venv/bin/python wick_entry_golden.py <out golden.txt>"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
os.environ.setdefault("R2_CLOCK", "grid")
os.environ.setdefault("R2_CELLS", "10:p15:a0.33@1")
import coin_fit as cf
import levers as lv
import wick_only as wo
import wick_burst as wb
import wick_e1_kernel as ek
import wick_r2 as wr2                                                  # sets wb.WINDOWS_S to the seven windows
import wick_r2_kernel as k2
import wick_r3 as wr3
import wick_r3_kernel as rk
from coin_fit import STEP, WARM, grid_filter

MASK = (1 << 64) - 1
T0 = 1_790_000_000_000
N = 150_000
TICK = 0.01
LAT = 4.0
WIN1 = (T0 + 3 * 3_600_000, T0 + 4 * 3_600_000)
WIN2 = (T0 + 4 * 3_600_000, T0 + 5 * 3_600_000 + 1_800_000)
DFL = 3.0
PHASES = (0, 250)
GRID_EVERY = 41


def synth_tape(n=N, seed=11):
    """The integer generator the Rust test repeats: a walk of +-2 ticks per print with a wick (a ramp of 4 ticks a print up to 56, then back by 3) every 2500 prints, alternating down / up."""
    s = seed
    t = np.empty(n, np.int64)
    p = np.empty(n)
    tt, pp = T0, 10_000
    for k in range(n):
        s = (s * 6364136223846793005 + 1442695040888963407) & MASK
        dt = 50 + ((s >> 33) % 300)
        s = (s * 6364136223846793005 + 1442695040888963407) & MASK
        st = ((s >> 33) % 5) - 2
        tt += dt
        pp += st
        m, j = divmod(k, 2500)
        bump = 0
        if 100 <= j < 140:
            u = j - 100
            mag = 4 * u if u < 15 else max(0, 56 - 3 * (u - 15))
            bump = -mag if m % 2 == 0 else mag
        t[k] = tt
        p[k] = (pp + bump) / 100.0
    return t, p


def ctx_arrays():
    """The selector inputs: one known wick one hour into the tape, the hour rank 5 (armed) except the hour of T0 + 4 h + 20 min (rank 25: off)."""
    tk = np.array([T0 + 3_600_000], np.int64)
    rank = np.full(lv.NH, 5, np.int16)
    h_off = (T0 + 4 * 3_600_000 + 20 * 60_000 - lv.T0_MS) // 3_600_000
    rank[h_off] = 25
    return tk, rank


def fl(x):
    return repr(float(x))


def window(t, p, tick, D, wend, phase, tk, rank, base, led, dump_grid):
    """One window of one base at one phase: the steps of `wick_p5.coin_job`. -> (status, n_act, n_cand, rows (m, 21): rung sd ie t_in p_in level centre sigma unit target sec kx t_out p_out how net mfe mae nth share nsame)."""
    n = len(t)
    w0 = ((int(D - WARM)) // STEP) * STEP + phase
    ns = (int(t[-1]) - w0) // STEP + 1
    i0 = int(np.searchsorted(t, D, side="left"))
    i1 = int(np.searchsorted(t, wend, side="right"))
    y, c, sg = grid_filter(t, p, w0, ns)
    us = w0 + np.arange(ns + 1, dtype=np.int64) * STEP
    lo, hi = int(np.searchsorted(us, D)), int(np.searchsorted(us, wend, side="right"))
    sel = np.zeros(ns + 1, np.int8)
    sel[lo:hi] = lv.gate_masks(us[lo:hi], tk, np.zeros(0), np.zeros(0, bool), rank, lv.SELECTORS[wo.MAIN_SEL], True)
    r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
    feats = wb.burst_features(t, p, w0, ns + 1, y, c)
    act = wo.gate_mask(sel, r1, sg, 1.5)
    ns1 = len(c)
    send, smin, smax = lv.second_arrays(t, p, float(w0), LAT, ns1)
    if dump_grid is not None:
        for s in list(range(0, 6)) + list(range(0, ns1, GRID_EVERY)):
            dump_grid.append("\t".join([str(s), fl(y[s]), fl(c[s]), fl(sg[s]), fl(r1[s]), fl(feats[10][0][s]), fl(feats[10][1][s]), fl(feats[10][2][s]), fl(feats[10][3][s]), fl(feats[60][2][s]), str(int(sel[s])), str(int(act[s]))]))
    n_act = int(act.sum())
    if n_act == 0:
        return 5, n_act, 0, np.zeros((0, 21))
    lad = wr3.LAD
    if base[0] in ("r2", "g2"):
        if base[0] == "r2":                                                # the E1 family and the R2 base of record: approach-share gate, own p15 floor or (5th item) a floor in % of the price (wick_r2.py: dfloor 1, gs = fpct / 100 x the centre)
            W, flr, g = base[1], (base[4] if len(base) > 4 else "p15"), ("a", base[3], base[2])
        else:                                                              # the R2 grid cell (wick_r2.grid_job): floor p15 | none | % of the price, gate none | d<v> | a<th>@<q>
            W, flr, g = base[1], base[2], base[3]
        lb, lu = wb.rung_arrays(dict(wr2.S13, W=W), feats, y, c, sg)
        lb, lu = np.ascontiguousarray(lb), np.ascontiguousarray(lu)
        act_c = act
        if g[0] == "a":
            a_, b_ = wr2.SHP[g[2]]
            Rb = feats[b_][2]
            with np.errstate(invalid="ignore", divide="ignore"):
                share = np.where(Rb > 0, feats[a_][2] / np.where(Rb > 0, Rb, 1.0), np.nan)
                act_c = np.where(share >= g[1], act, 0).astype(act.dtype)
        dmaxv = g[1] if g[0] == "d" else 0.0
        if flr == "p15":
            dfloor, gs = DFL, sg
        elif flr == "none":
            dfloor, gs = 0.0, sg
        else:
            dfloor, gs = 1.0, np.ascontiguousarray(flr / 100.0 * c)
        if not act_c.any():
            return 5, n_act, 0, np.zeros((0, 21))
        cand = np.zeros((4096, len(k2.CAND_COLS)))
        nrej = np.zeros(2, np.int64)
        led_t, led_p, led_s, led_n = led
        nc = k2.gen_candidates_r2(t, p, i0, i1, w0, y, c, gs, lb, lu, dfloor, dmaxv, act_c, send, smin, smax, lad, tick, LAT, led_t, led_p, led_s, led_n, cand, nrej)
        cw = cand[:nc]
        out = np.full((nc, 21), np.nan)
        out[:, :13] = cw[:, :13]                                         # rung sd ie t_in p_in level centre sigma unit target sec kx t_out
        out[:, 13] = cw[:, 17]                                           # p_out
        out[:, 14] = cw[:, 16]                                           # how
        out[:, 15] = cw[:, 13]                                           # net
        out[:, 16] = cw[:, 14]                                           # mfe
        out[:, 17] = cw[:, 15]                                           # mae
        out[:, 18:] = np.nan
    else:
        share_min, cap_n, cap_mode, reentry = base[1], base[2], base[3], base[4]
        lb, lu = wb.rung_arrays(wr3.h6.S13, feats, y, c, sg)
        lb, lu = np.ascontiguousarray(lb), np.ascontiguousarray(lu)
        r10a = np.ascontiguousarray(feats[10][2], dtype=np.float64)
        r60a = np.ascontiguousarray(feats[60][2], dtype=np.float64)
        out3 = np.zeros((16384, rk.NOUT))
        nrej = np.zeros(4, np.int64)
        led_t, led_p, led_s, led_n = led
        nc = rk.gen_r3(t, p, i0, i1, w0, y, c, sg, lb, lu, DFL, act, send, smin, smax, lad, tick, LAT, 0.25, 600_000.0, led_t, led_p, led_s, led_n, r10a, r60a, share_min, cap_n, cap_mode, reentry, out3, nrej)
        o3 = out3[:nc]
        out = np.full((nc, 21), np.nan)
        out[:, :13] = o3[:, :13]                                         # rung .. t_out (gen_r3 columns 0..12)
        out[:, 13] = np.nan                                              # p_out is not in gen_r3's row
        out[:, 14] = o3[:, 13]                                           # how
        out[:, 15] = o3[:, 14]                                           # net
        out[:, 16] = o3[:, 15]                                           # mfe
        out[:, 17] = o3[:, 16]                                           # mae
        out[:, 18] = o3[:, 17]                                           # nth
        out[:, 19] = o3[:, 18]                                           # share
        out[:, 20] = o3[:, 19]                                           # nsame
    if len(out):
        o = np.argsort(out[:, 2], kind="stable")
        out = out[o]
    return 0, n_act, len(out), out


CASES = [
    ("r3:0.33:0:1:0", ("r3", 0.33, 0, 1, 0)),
    ("r2:10:p15:a0.33@1", ("r2", 10, 1, 0.33)),
    ("r3:0:2:1:1", ("r3", 0.0, 2, 1, 1)),
    ("r3:0.33:2:0:0", ("r3", 0.33, 2, 0, 0)),
    ("r2:20:p15:a0.2@2", ("r2", 20, 2, 0.2)),
    ("r2:60:0.45:a0.33@0", ("r2", 60, 0, 0.33, 0.45)),                    # TK-1125 G128: the R2 base of record's form (W60, a floor in % of the price, share 5 / 30 s); 0.45 % drops the second window's fills, 0.6 % all but one
    ("r2:60:0.6:a0.33@0", ("r2", 60, 0, 0.33, 0.6)),
    ("r2:120:p15:a0.33@0", ("r2", 120, 0, 0.33)),                         # W120 (P8)
    ("g2:30:0.3:d10", ("g2", 30, 0.3, ("d", 10.0))),                       # the R2 grid (TK-1125 gap 7): a floor in % of the price + the depth gate
    ("g2:20:none:a0.2@0", ("g2", 20, "none", ("a", 0.2, 0))),
    ("g2:60:0.1:a0.33@2", ("g2", 60, 0.1, ("a", 0.33, 2))),
    ("g2:10:p15:d15", ("g2", 10, "p15", ("d", 15.0))),
    ("g2:10:none:none", ("g2", 10, "none", ("none",))),
]


def main(out_path):
    t, p = synth_tape()
    tk, rank = ctx_arrays()
    tick = TICK
    lines = [f"# golden fixture of the Rust entry engines: synthetic tape N={N} seed=11, T0={T0}, windows {WIN1} {WIN2}, DFL={DFL}, tick {TICK}"]
    for phase in PHASES:
        for name, base in CASES:
            led = (np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(1, np.int64))
            lines.append(f"@case {name} {phase}")
            for wi, (D, wend) in enumerate((WIN1, WIN2)):
                grid = [] if (wi == 0 and name == CASES[0][0]) else None
                st, n_act, nc, rows = window(t, p, tick, D, wend, phase, tk, rank, base, led, grid)
                lines.append(f"@win {D} {wend} {st} {n_act} {nc}")
                if grid is not None:
                    lines.append(f"@grid {phase}")
                    lines.extend(grid)
                    lines.append("@endgrid")
                for r in rows:
                    lines.append("\t".join(fl(x) for x in r))
    open(out_path, "w", encoding="utf-8", newline="\n").write("\n".join(lines) + "\n")
    print(f"golden {out_path}: {len(lines)} lines")


if __name__ == "__main__":
    main(sys.argv[1])
