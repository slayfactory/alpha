#!/usr/bin/env python3
"""TK-1107 gate, part 4: the book-versus-tape offset at a leg = (book against the tape AT tb) + (the tape move from tb to the trigger A).

dev(A)  = side * (top(tb) - last same-side print <= A) / that print           (what a replay at A sees; the TK-989 statistic is this, on the group time t >= A)
dev(tb) = side * (top(tb) - last same-side print <= tb) / that print           (is the book consistent with the tape at its own stamp?)
move    = side * (print <= tb  -  print <= A) / print <= A                     (the tape between the snapshot and the trigger; + = worse for us than at tb... see sign)
Sign: + = worse for us.  Prints counts of legs above 20 bps (k of n) and medians, no mean, by class x year and, for rt, by the age A - tb.

  gate_decomp.py <legs.csv> <bookdir> <out.md>
"""
import sys

import numpy as np
import pandas as pd


def tape_side(z, kind):
    m = z["tbm"] if kind == "buy" else ~z["tbm"]
    t, p = z["tt"][m], z["tp"][m]
    o = np.argsort(t, kind="stable")
    return t[o], p[o]


def last_px(t, p, when):
    i = int(np.searchsorted(t, when, side="right")) - 1
    return float(p[i]) if i >= 0 else np.nan


def main(legs_csv, bookdir, out):
    legs = pd.read_csv(legs_csv)
    legs = legs[(legs["size"] == 500) & legs.cls.isin(["e1", "e2", "rt", "trail", "stop"])]
    rec = []
    for (sym, sig), g in legs.groupby(["sym", "sig"]):
        z = np.load(f"{bookdir}/b/{sym}-{sig}.npz")
        capidx = {int(x): j for j, x in enumerate(z["cap_t"])}
        ob, oa = z["cap_off_b"], z["cap_off_a"]
        for r in g.itertuples():
            A = int(r.ms)
            i = capidx.get(A)
            if i is None:
                continue
            kind = r.kind
            side = 1.0 if kind == "buy" else -1.0
            lv = z["ap"][oa[i]:oa[i + 1]] if kind == "buy" else z["bp"][ob[i]:ob[i + 1]]
            if len(lv) == 0:
                continue
            top, tb = float(lv[0]), int(z["cap_tb"][i])
            t, p = tape_side(z, kind)
            if len(t) == 0:
                continue
            pa, ptb = last_px(t, p, A), last_px(t, p, tb)
            if not (pa == pa and ptb == ptb):
                continue
            rec.append(dict(cls=r.cls, year=r.day[:4], age=A - tb, dev_A=side * (top - pa) / pa * 1e4, dev_tb=side * (top - ptb) / ptb * 1e4,
                            move=side * (ptb - pa) / pa * 1e4))
    d = pd.DataFrame(rec)
    L = []
    P = L.append
    P("# TK-1107 gate, part 4 — the offset at the trigger = book against the tape at its own stamp + the tape move between the stamp and the trigger\n")
    P("Legs at size 500; sign + = worse for us; bps; every cell is a count of legs (k of n) or a median, no mean (owner: «в среднем вообще нахуй забудь слово»). `dev(A)` = book top at tb against the last same-side print ≤ A (the replay's view at the trigger); `dev(tb)` = the same book against the last print ≤ tb; "
      "`move` = print(tb) against print(A) (the tape between the snapshot and the trigger). dev(A) = dev(tb) + move to a second-order term, read per leg.\n")
    P("| class | year | n | dev(A) > 20 bps | of those, move > 20 bps | of those, move ≤ 20 bps | dev(tb) > 20 bps | move > 20 bps | move < −20 bps (in our favour) | \\|move\\| ≤ 5 bps | median dev(A) | median dev(tb) | median move | median age A − tb ms |")
    P("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for key, g in d.groupby(["cls", "year"]):
        n = len(g)
        da = g.dev_A > 20
        P(f"| {key[0]} | {key[1]} | {n} | {int(da.sum())} of {n} | {int((da & (g.move > 20)).sum())} | {int((da & (g.move <= 20)).sum())} | {int((g.dev_tb > 20).sum())} of {n} | {int((g.move > 20).sum())} of {n} | {int((g.move < -20).sum())} of {n} | {int((g.move.abs() <= 5).sum())} of {n} | {g.dev_A.median():+.1f} | {g.dev_tb.median():+.1f} | {g.move.median():+.1f} | {g.age.median():.0f} |")
    for cl in ("rt", "trail", "e1"):
        P(f"\n## {cl}: by the age of the snapshot (A − tb, ms)\n")
        P("| age ms | n | dev(tb) > 20 bps | move > 20 bps | move < −20 bps | \\|move\\| ≤ 5 bps | median move |")
        P("|---|---|---|---|---|---|---|")
        g0 = d[d.cls == cl]
        for iv, g in g0.groupby(pd.cut(g0.age, [-1, 5, 15, 30, 60, 1e9]), observed=True):
            n = len(g)
            P(f"| {iv} | {n} | {int((g.dev_tb > 20).sum())} of {n} | {int((g.move > 20).sum())} of {n} | {int((g.move < -20).sum())} of {n} | {int((g.move.abs() <= 5).sum())} of {n} | {g.move.median():+.1f} |")
    open(out, "w", encoding="utf-8").write("\n".join(L) + "\n")
    print("\n".join(L))


if __name__ == "__main__":
    main(*sys.argv[1:4])
