#!/usr/bin/env python3
"""TK-979 latency table (Fable audit D3): on the same events, taker 4 / 50 / 250 ms — slip mean / median and the net of bracket P and
«take at L» per fill model (print; book = minus the G1 bias of the same latency by event type). One position per coin, fresh coin-days.

  lat.py <out2 dir> <dst.md> [cd977] [bysrc.npz]
"""
import datetime as dt
import os
import sys

import numpy as np

import read as R

ROWS = ((0, "approach (V2 primary)"), (1, "burst at X* (V1t primary)"))
CELLS_ = ((0, "P: take L + 1 NATR, stop 0,5 NATR, 5 min"), (1, "take at L, stop 0,5 NATR, 5 min"))


def main(src, dst, cd977="/data/tk979/tk977-cd.txt", bysrc="/data/tk979/fills4-bysrc.npz"):
    if os.path.exists(bysrc):
        z = np.load(bysrc)
        R.BYSRC.update({k: z[k] for k in z.files})
    excl = set(open(cd977).read().split()) if os.path.exists(cd977) else set()
    out = ["# TK-979 latency table — the same events at taker 4 / 50 / 250 ms (audit D3; fresh coin-days, one position per coin)\n",
           "| event | exit rule | entry | trades | slip mean / median bps | net bps print [95 %] | net bps book (event type) [95 %] | Σ net $ print |",
           "|---|---|---|---|---|---|---|---|"]
    res = {}
    for k in (2, 1, 0):
        R.ENT, R.ENT_BOOK, R.LIMIT, R.FEE_IN = k, k, False, R.TAKER
        A, syms, _ = R.load(src)
        sym_a = np.array(syms)
        days = np.array([str(dt.date(1970, 1, 1) + dt.timedelta(int(d))) for d in A["day"]])
        fresh = ~np.isin(np.char.add(np.char.add(sym_a[A["coin"]], "/"), days), list(excl))
        A["_mon"] = R.month_of(A["day"])
        A["_yr"] = np.array([x[:4] for x in A["_mon"]])
        hv = A["natr"] >= 1.0
        masks = {0: (A["src"] == 0) & (A["w"] == 60) & (A["zx"] == 100) & hv & fresh,
                 1: (A["src"] == 1) & (A["zx"] == R.XS.index(12500.0)) & fresh}
        A["_tick_edges"] = np.percentile(A["tick_bps"][masks[1]], [33.3, 66.7]) if masks[1].any() else np.array([1.0, 2.0])
        rng = np.random.default_rng(979)
        for sc, _ in ROWS:
            for c, _ in CELLS_:
                mm = R.one_pos(A, masks[sc], c)
                r = R.stats(A, mm, c, rng)
                bk = R.book_ci(r["mean"], r["lo"], r["hi"], R.book_shift(A, mm, c, sc, ent=k)) if r.get("n") else None
                sl = A["slip"][mm]
                res[(sc, c, k)] = (r, bk, sl)
    for sc, en in ROWS:
        for c, cn in CELLS_:
            for k in (2, 1, 0):
                r, bk, sl = res[(sc, c, k)]
                if not r.get("n"):
                    out.append(f"| {en} | {cn} | {R.ENTS[k]} | 0 | | | | |")
                    continue
                out.append(f"| {en} | {cn} | {R.ENTS[k]} | {r['n']} | {np.mean(sl):+.1f} / {np.median(sl):+.1f} | "
                           f"{R.fm(r['mean'])} [{R.fm(r['lo'])}; {R.fm(r['hi'])}] | "
                           + (f"{R.fm(bk[0])} [{R.fm(bk[1])}; {R.fm(bk[2])}] (measured {bk[3]} moments / {bk[4]} coin-days)" if bk else "not measured")
                           + f" | {r['usd']:+,.0f} |")
    out.append("\nThe trades of one row differ a little between latencies (one position per coin is sequenced on each entry's own exits).")
    open(dst, "w").write("\n".join(out) + "\n")
    print("\n".join(out))


if __name__ == "__main__":
    a = sys.argv
    main(a[1], a[2], *a[3:5])
