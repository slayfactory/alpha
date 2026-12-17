#!/usr/bin/env python3
"""TK-1125 H6 (turbo-critic record `docs/research/reviews/tk1125-turbo-critic-2026-12-17-hypotheses.md`, H6): the depth of a rung from the SPEED OF THE LIVE LEG, set per coin. Run stage.
Owner: «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «лимиток может быть сколько угодно много» · «помнишь что главное турбо скорость везде всегда?»

The depth of every rung comes from the leg that is running (v3 family V, W = 10 s: the rung sits j x V_10 beyond the 10-s running extreme, V_10 = the fastest 1-s range of the last 10 s, prints before the second only; j = 0.5 1 1.5 2 3 4 6 8 12 16, 10 rungs a side,
all armed at once, as many limits as the ladder has). It does NOT come from the coin's earlier touches (the critic's kill test: the overshoot of earlier touches does not tell the next one).
What is per coin here: (1) the FLOOR - v3 kept one pooled floor, DFLOOR = 15 sigma (the pooled p15 of the earlier-wick depth, the same number for every coin); H6 uses the coin's OWN p15 of the depth of its earlier known wicks
(`depth[known_mask]` at the window start, the same wicks that choose its ladder in the base) - no common number; (2) the multiples j that stay on - `wick_h6_agg.py` (walk-forward, from the coin's own earlier fills of that j only).
Everything else is `wick_burst.py` / `wick_burst_kernel.machines4` unchanged: the same frozen windows, selector, 1-s gate >= 1.5 sigma, 500 $ a position, maker 1.4 / taker 3.5 bps, 4 ms, the exit at the live Kalman centre (rule a, no clock).
Settings (ids as in `wick_burst.py`): 0 = the v2 headline reproduced (equivalence), 9 = V10 with the pooled floor (equivalence with the stored v3 run and the control that tells the effect of the coin's own floor), 13 = H6: V10 with the coin's own floor.
Seen data only (2025-12-12 .. 2026-11-13), a DESCRIPTION, NOT a registered trial. Usage: python wick_h6.py run <attrs.npz> <events.npz> <watch.npz> <out dir (frozen.npz)> [nproc]   |   python wick_h6.py agg ... (wick_h6_agg.py)."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_burst as wb

S0 = wb.SETTINGS[0]
S9 = wb.SETTINGS[9]
assert (S9["id"], S9["fam"], S9["W"], S9["gate"][0]) == (9, "V", 10, "g1"), S9
S13 = dict(S9, id=13, name="H6: burst V, W 10 s, gate g1, the coin's own floor (p15 of its earlier-wick depth), rungs j x V_10 beyond the 10-s extreme, j = " + str(S9["mult"]))
H6_ID = 13


def run_window6(t, p, i0, i1, w0, y, c, sg, sel, tick, vf, r1, r10, buf, feats, settings=None, floor_coin=None):
    """Settings 0 and 9 with the pooled floor (as the stored v3 run) and setting 13 with the coin's own floor -> (rows as run_window3, gate cache)."""
    b, cache = wb.run_window3(t, p, i0, i1, w0, y, c, sg, sel, tick, vf, r1, r10, buf, feats, settings=[S13], dfloor=float(floor_coin))
    if os.environ.get("H6_ONLY13") == "1":                          # the re-run after the floor fix: settings 0 / 9 do not use the coin's floor and are kept from the first run (run-pooled.npz)
        return b, cache
    a, cache = wb.run_window3(t, p, i0, i1, w0, y, c, sg, sel, tick, vf, r1, r10, buf, feats, settings=[S0, S9])
    return (np.concatenate([a, b]) if len(b) else a), cache


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        wb.RUN_WINDOW = run_window6
        wb.stage_run(*sys.argv[2:6], nproc=int(sys.argv[6]) if len(sys.argv) > 6 else 3)
    elif cmd == "agg":
        import wick_h6_agg
        wick_h6_agg.main(sys.argv[2:])
    else:
        raise SystemExit(f"unknown command {cmd}")
