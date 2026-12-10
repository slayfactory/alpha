#!/usr/bin/env python3
"""TK-979 event read, addendum (critic review 12c): МПП of the no-burst POOL rows beside the E1 МПП (the reader prints the МПП of the burst cells only).

  mpp_pool.py <ev_dir> <out.md> [bysrc.npz] [tk977-cd.txt]

Same selection as the pool base of read_ev.py § 2 (read period, fresh, causal «no burst in the last 10 s» at X*, taker 4 ms, E1 exits, every pool moment a sample,
NO one-position) and, like-for-like, ALL E1 full-trigger 4-ms bursts of the same period / freshness without the one-position stream (so the burst row here differs from
the cell row of read-ev.md § 1, which is sequenced). Descriptive: gross bps from the fill (the МПП), no fees, no money verdict.
"""
import sys

import numpy as np

import read_ev as R


def fmt(m):
    if not m or not m["x"]:
        return "— | — | — | —"
    x, c = m["x"], m["c"]
    return (f"{x['mean']:+.1f} · {x['best']:+.0f} | {' / '.join(f'{s:.0f}' for s in x['saw'])} | "
            f"{c['mean']:+.1f} · {c['best']:+.0f} | {' / '.join(f'{s:.0f}' for s in c['saw'])} | {m['adv']:+.1f}")


def main(src, dst, bysrc="/data/tk979/fills4-bysrc.npz", cd="/data/tk979/tk977-cd.txt"):
    A, syms, _lost = R.load(src)
    BY = R.load_by(bysrc)
    fresh = R.fresh_mask(A, syms, cd)
    GF = R.Grp(A, 1, R.XFULL, 4, (1, 2), fresh, BY, True)
    GH = R.Grp(A, 1, R.XHALF, 4, (3, 4), fresh, BY, False)
    PL = R.Grp(A, 2, None, 4, (1, 2), fresh, BY, True)
    for g in (GF, GH, PL):
        g.sel = g.fresh & (g.t0 >= R.P0) & (g.t0 < R.P1)
    PL.nb_full = PL.dprev[:, 1] > 10_000
    out = ["# TK-979 event read — МПП of the no-burst pool rows beside the burst rows (critic review 12c)\n",
           f"Source `{src}`; read period 01.07 – 06.12.2026 GMT+4, fresh only, taker 4 ms, E1 exits. МПП = the best favourable excursion in bps from the fill (gross, no fees); "
           "mean · best; «of 100 saw» = share of rows whose МПП reached ≥ +0,25 / 0,5 / 1 N (N = NATR(30) of the row); «until exit» = prints up to the row's own exit, «until cancel» = "
           "up to the first print ≤ P* − stop distance (cap 30 min); adverse = mean lowest print before the МПП. **No one-position stream here (every moment / burst a sample), "
           "so the burst row differs from the sequenced cell row of read-ev.md § 1.** Descriptive, not a verdict.\n",
           "| rows | n | МПП until exit: mean · best bps | of 100 saw ≥ +0,25 / 0,5 / 1 N | МПП until cancel: mean · best bps | of 100 saw ≥ +0,25 / 0,5 / 1 N | adverse before the МПП, mean bps |",
           "|---|---|---|---|---|---|---|"]
    rows = []
    ix = np.flatnonzero(GF.sel & GF.R[0]["tr"])
    rows.append(("E1 bursts (full trigger X*, every burst, no one-position)", len(ix), R.mpp_stats(GF.R[0], ix, GF.natr)))
    ip = np.flatnonzero(PL.sel & PL.nb_full & PL.R[0]["tr"])
    rows.append(("E1 pool moments (no burst in the last 10 s, taker 4 ms, the same exits)", len(ip), R.mpp_stats(PL.R[0], ip, PL.natr)))
    ih = np.flatnonzero(GH.sel & GH.R[0]["tr"])
    rows.append(("E3 IOC at P* (half trigger, filled only; not like-for-like — another entry, K1)", len(ih), R.mpp_stats(GH.R[0], ih, GH.natr)))
    for nm, n, m in rows:
        out.append(f"| {nm} | {n} | {fmt(m)} |")
    # by the NATR tercile of the burst rows? no — same moment mix is not claimed; the pool is the coins' own moments.
    out.append("\nThe pool rows are the same coins' moments inside the −100 … +5 bps zone of L(60) with NATR(30) ≥ 1 % (v2 pool), so the pool is the like-for-like base for the E1 rows; "
               "the tape-burst rows are not matched on NATR / level distance here (the matched comparison is the race table of read-ev.md § 5).")
    open(dst, "w").write("\n".join(out) + "\n")
    print("\n".join(out), flush=True)


if __name__ == "__main__":
    a = sys.argv
    main(a[1], a[2], *a[3:5])
