#!/usr/bin/env python3
"""TK-1125 H6c: is the gain of H6 from the leg-speed rungs, or from the per-coin rung rule? Run stage.
Owner: «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «помнишь что главное турбо скорость везде всегда?»

The depth of every rung is the H6 one (v3 family V, W = 10 s, rung j x V_10 beyond the 10-s extreme, 10 rungs a side, gate 1-s >= 1.5 sigma, exit at the live centre, 500 $, 4 ms) - `wick_h6.py`, `wick_burst.py`, `wick_burst_kernel.machines4` unchanged.
Variants of the verifier's three findings (the coin's own floor beats the pooled one on 11 coins, loses on 15; the rung rule beats h6all on 2 coins, loses on 9):
  h6c  = H6 with the coin's OWN floor and NO rung rule = `h6all` of `wick_h6.py` (setting 13, all rungs on). It is not re-run: its fills are `h6-fills.csv.gz` of the H6 run (every setting-13 fill, `on` ignored); the re-run mode `own` below only reconciles that.
  h6n  = leg-speed depth with NO floor (setting 14: dfloor = 0, the kernel's "0 = no floor"), no rung rule - the only new run.
Env H6C_MODE: `nofloor` (default; setting 14) | `own` (setting 13 again: the reconcile of the run path against `h6-fills.csv.gz`, on the coins of ONLY_SYMS).
Seen data only (2025-12-12 .. 2026-11-13), a DESCRIPTION, NOT a registered trial. Usage: python wick_h6c.py run <attrs.npz> <events.npz> <watch.npz> <out dir (frozen.npz)> [nproc]   |   python wick_h6c.py agg ... (wick_h6c_agg.py)."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_burst as wb
import wick_h6 as h6

S9 = wb.SETTINGS[9]
S14 = dict(S9, id=14, name="H6c: burst V, W 10 s, gate g1, NO floor (dfloor 0), rungs j x V_10 beyond the 10-s extreme, j = " + str(S9["mult"]))
H6C_NOFLOOR_ID = 14


def run_window6c(t, p, i0, i1, w0, y, c, sg, sel, tick, vf, r1, r10, buf, feats, settings=None, floor_coin=None):
    """nofloor: setting 14 (dfloor 0) -> (rows as run_window3, gate cache). own: setting 13 with the coin's own floor (the reconcile, = wick_h6.run_window6 with H6_ONLY13)."""
    if os.environ.get("H6C_MODE", "nofloor") == "own":
        return wb.run_window3(t, p, i0, i1, w0, y, c, sg, sel, tick, vf, r1, r10, buf, feats, settings=[h6.S13], dfloor=float(floor_coin))
    return wb.run_window3(t, p, i0, i1, w0, y, c, sg, sel, tick, vf, r1, r10, buf, feats, settings=[S14], dfloor=0.0)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        wb.RUN_WINDOW = run_window6c
        wb.stage_run(*sys.argv[2:6], nproc=int(sys.argv[6]) if len(sys.argv) > 6 else 6)
    elif cmd == "agg":
        import wick_h6c_agg
        wick_h6c_agg.main(sys.argv[2:])
    else:
        raise SystemExit(f"unknown command {cmd}")
