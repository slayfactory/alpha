#!/usr/bin/env python3
"""TK-979 gate 3 (critic B7): truncation test — the tape trigger and the decision features computed on prints cut right after the
decision print equal the full-data values (no look-ahead). ≥ 1 000 random triggers at X*, seeded coin-days with NATR(30) ≥ 1 %.

  trunc.py <x_star $> <n events> <out.txt>
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import v2 as V  # noqa: E402
from ticks import Ticks  # noqa: E402


def main(x_star, n_ev, out):
    rng = np.random.default_rng(9791)
    syms = open("/data/tk979/syms.txt").read().split()
    xi = V.XS.index(x_star)
    done, bad_trig, bad_feat, cds = 0, 0, 0, 0
    lines = []
    while done < n_ev:
        sym = syms[rng.integers(len(syms))]
        try:
            m0, o, h, l, c, ok, nat, LV, m_lo, m_hi = V.prep(sym)
        except Exception:  # noqa: BLE001
            continue
        CM = V.cand_minutes(h, l, ok, nat, LV, m_lo, m_hi)
        days = np.unique((np.flatnonzero(CM[1] | CM[-1]) + m0) // V.D)
        if not len(days):
            continue
        a = int(days[rng.integers(len(days))])
        v = Ticks(sym, keep=1).day(a)
        if v is None:
            continue
        t, p, ag, usd, _ = v
        cds += 1
        for d in (1, -1):
            q = p * d
            agd = (ag * d).astype(np.int8)
            ks = V.tape(t, q, agd, usd, V.XS[xi], V.TAPE_WIN, V.TAPE_GAP)
            for k in ks[rng.permutation(len(ks))[:60]]:
                kt = V.tape(t[:k + 1], q[:k + 1], agd[:k + 1], usd[:k + 1], V.XS[xi], V.TAPE_WIN, V.TAPE_GAP)
                if not len(kt) or kt[-1] != k:
                    bad_trig += 1
                i0 = int(np.searchsorted(t, t[k], "left"))
                f_full = V.feat(t, q, agd, usd, i0)
                f_cut = V.feat(t[:i0 + 1], q[:i0 + 1], agd[:i0 + 1], usd[:i0 + 1], i0)
                if f_full != f_cut:
                    bad_feat += 1
                done += 1
        lines.append(f"{sym} {np.datetime64(a, 'D')}: done {done}")
    res = f"truncation test X* {x_star:,.0f} $: events {done} on {cds} coin-days; trigger mismatches {bad_trig}; feature mismatches {bad_feat}"
    open(out, "w").write("\n".join(lines + [res]) + "\n")
    print(res)


if __name__ == "__main__":
    main(float(sys.argv[1]), int(sys.argv[2]), sys.argv[3])
