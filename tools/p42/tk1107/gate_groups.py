#!/usr/bin/env python3
"""TK-1107 gate, part 2: the TK-989 «raw top vs last print» statistic (round3 item 5) taken apart by group.

Same sets as TK-989 round 3 item 5 (groups t >= A, book readable, t - tb <= L_B, no E filter; legs.csv + anch.csv + cause.csv), same sign (+ = book worse for us).
Prints per class x size: the mean TK-989 printed (the number under test, labelled), the median, the counts of groups above +20 / below -20 bps, and the same counts by (a) the age of the print the book is compared
with (t - e_a_t), (b) t - tb, (c) t - A.  A clock offset between the vendor stamp and the tape would be flat in (a) and grow with nothing; a stale-print artefact grows with (a).

  gate_groups.py <legsdir> <cause.csv> <out.md>      (needs tools/p42/tk989 on sys.path: report989, lib989)
"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk989"))
import report989 as R  # noqa: E402
from report989 import CLS, KEY, dev  # noqa: E402


def bucket(x, edges):
    return pd.cut(x, edges, right=True)


def main(legsdir, cause, out):
    legs, anch = R.load(legsdir)
    var = {c: "a" for c in CLS}
    LB, LE = R.limits(legs)
    a = R.group_errors(anch, legs, var)
    mE, mB, mBp = R.matched(a, LB, LE, var)
    cz = pd.read_csv(cause).drop_duplicates(KEY + ["t"])
    a2 = a.merge(cz, on=KEY + ["t"], how="left")
    a2["raw_top_dev"] = dev(a2.raw_top, a2.e_a, a2.side)
    a2["e_age2"] = a2.t - a2.e_a_t
    a2["t_minus_A"] = a2.dt
    msk = mB & (a2.dt.values >= 0)
    g0 = a2[msk & a2.raw_top_dev.notna().values].copy()
    L = []
    P = L.append
    P("# TK-1107 gate, part 2 — the TK-989 statistic «raw book top at tb vs the last same-side print before t» by group\n")
    P("Set = TK-989 round 3 item 5 (groups t ≥ A, readable book, t − tb ≤ L_B, no E filter). Sign: + = the book top is worse for us than the print, bps. n = groups.\n")
    P("Every cell is a count of groups (k of n) or a median; the one mean is TK-989's printed number, the number under test, with the counts beside it (owner: «в среднем вообще нахуй забудь слово»).\n")
    P("| class | S | groups | TK-989's printed mean (the number under test) | median | groups with dev > +20 bps | groups with dev < −20 bps | groups with dev ≤ 0 |")
    P("|---|---|---|---|---|---|---|---|")
    for cl in CLS:
        for S in (500, 2500):
            g = g0[(g0.cls == cl) & (g0["size"] == S)]
            if len(g) < 10:
                continue
            x = g.raw_top_dev.values
            n = len(g)
            P(f"| {cl} | {S} | {n} | {x.mean():+.1f} | {np.median(x):+.1f} | {int((x > 20).sum())} of {n} | {int((x < -20).sum())} of {n} | {int((x <= 0).sum())} of {n} |")
    for cl in ("rt", "trail", "e1"):
        g = g0[(g0.cls == cl) & (g0["size"] == 500)]
        P(f"\n## {cl}, S 500: the counts and the median of the offset by the age of the print the book is compared with (t − time of the last same-side print), ms\n")
        P("| age of the last print (ms) | groups | dev > +20 bps | dev < −20 bps | median dev bps |")
        P("|---|---|---|---|---|")
        for iv, gg in g.groupby(bucket(g.e_age2, [-1, 0, 10, 100, 1000, 10000, 1e12]), observed=True):
            m = len(gg)
            P(f"| {iv} | {m} ({m / len(g) * 100:.0f} % of {len(g)}) | {int((gg.raw_top_dev > 20).sum())} of {m} | {int((gg.raw_top_dev < -20).sum())} of {m} | {gg.raw_top_dev.median():+.1f} |")
        P("\n| t − tb (ms) | groups | dev > +20 bps | dev < −20 bps | median dev bps |")
        P("|---|---|---|---|---|")
        for iv, gg in g.groupby(bucket(g.t_tb, [-1, 10, 25, 50, 100, 200, 1e12]), observed=True):
            m = len(gg)
            P(f"| {iv} | {m} | {int((gg.raw_top_dev > 20).sum())} of {m} | {int((gg.raw_top_dev < -20).sum())} of {m} | {gg.raw_top_dev.median():+.1f} |")
        P("\n| t − A (ms) | groups | dev > +20 bps | dev < −20 bps | median dev bps |")
        P("|---|---|---|---|---|")
        for iv, gg in g.groupby(bucket(g.dt, [-1, 0, 5, 25, 100, 1000, 1e12]), observed=True):
            m = len(gg)
            P(f"| {iv} | {m} | {int((gg.raw_top_dev > 20).sum())} of {m} | {int((gg.raw_top_dev < -20).sum())} of {m} | {gg.raw_top_dev.median():+.1f} |")
    # the same statistic with the print taken at tb (my leg-level read) vs the TK-989 group read, rt S 500 per leg
    g = g0[(g0.cls == "rt") & (g0["size"] == 500)]
    pl = g.groupby(KEY)["raw_top_dev"].agg(["median", "count"]).reset_index()
    P(f"\nrt S 500, per leg (the median of the leg's groups): legs {len(pl)}, legs whose median dev is > +20 bps {int((pl['median'] > 20).sum())} of {len(pl)}, < −20 bps {int((pl['median'] < -20).sum())} of {len(pl)}, median over legs of the leg median {pl['median'].median():+.1f}")
    open(out, "w", encoding="utf-8").write("\n".join(L) + "\n")
    print("\n".join(L))


if __name__ == "__main__":
    main(*sys.argv[1:4])
