#!/usr/bin/env python3
"""TK-1107 gate, part 3: the same-side tape price around the leg time A, by class, and the book top at tb against it.

The TK-989 offset (book top at tb 37 .. 66 bps worse than the last print before the real takers' group) is a statement about a window of tens of ms after A.  This prints the
profile of the tape around A so the offset can be read as a price move inside the window or as a level shift between two clocks:
  price(A + x) against price(A), x = -100 .. +100 ms: the last same-side print <= A + x, bps, + = worse for us (a buy exit: higher; a sell entry: lower);
  the book top at tb against price(A + x) for the same x.
A clock offset between book and tape = the book top equals the tape at x = tau* != 0 in every class; a micro-spike / reversal around the trigger = the tape profile peaks at x = 0.
Controls: e1 (the entry trigger), and the same coin 10 s before A (a random time, no trigger).

  gate_profile.py <legs.csv> <bookdir> <out.md>
"""
import sys

import numpy as np
import pandas as pd

XS = np.array([-100, -50, -25, -10, -5, 0, 5, 10, 25, 50, 100])


def tape_side(z, kind):
    m = z["tbm"] if kind == "buy" else ~z["tbm"]
    t, p = z["tt"][m], z["tp"][m]
    o = np.argsort(t, kind="stable")
    return t[o], p[o]


def px_at(t, p, when):
    i = np.searchsorted(t, when, side="right") - 1
    return np.where(i >= 0, p[np.clip(i, 0, None)], np.nan).astype(float)


def cell(c):
    c = c[~np.isnan(c)]
    return f"{int((c > 20).sum())} / {int((c < -20).sum())} / {np.median(c):+.1f}"


def main(legs_csv, bookdir, out):
    legs = pd.read_csv(legs_csv)
    legs = legs[(legs["size"] == 500) & legs.cls.isin(["e1", "e2", "rt", "trail", "stop"])]
    R = {}
    for (sym, sig), g in legs.groupby(["sym", "sig"]):
        z = np.load(f"{bookdir}/b/{sym}-{sig}.npz")
        capidx = {int(x): j for j, x in enumerate(z["cap_t"])}
        ob, oa = z["cap_off_b"], z["cap_off_a"]
        for r in g.itertuples():
            kind = r.kind
            side = 1.0 if kind == "buy" else -1.0
            t, p = tape_side(z, kind)
            if len(t) == 0:
                continue
            A = int(r.ms)
            i = capidx.get(A)
            if i is None:
                continue
            lv = (z["ap"][oa[i]:oa[i + 1]] if kind == "buy" else z["bp"][ob[i]:ob[i + 1]])
            if len(lv) == 0:
                continue
            top, tb = float(lv[0]), int(z["cap_tb"][i])
            for ctrl, shift in (("trigger", 0), ("random -10 s", -10000)):
                a0 = A + shift
                pa = px_at(t, p, np.array([a0]))[0]
                if not pa == pa:
                    continue
                prof = side * (px_at(t, p, a0 + XS) - pa) / pa * 1e4
                topdev = side * (top - px_at(t, p, a0 + XS)) / px_at(t, p, a0 + XS) * 1e4 if ctrl == "trigger" else np.full(len(XS), np.nan)
                R.setdefault((r.cls, r.day[:4], ctrl), []).append((prof, topdev))
    L = []
    P = L.append
    P("# TK-1107 gate, part 3 — the same-side tape around the leg time A, and the vendor book top at tb\n")
    P("Legs at size 500 (TK-989 legs.csv, TK-984 captured books). price(A + x) − price(A), bps, + = worse for us (buy exit: higher; sell entry: lower); last same-side print ≤ A + x. Each cell: legs more than 20 bps worse / legs more than 20 bps better / median (counts, no mean).\n")
    hdr = "| class · year · time | n | " + " | ".join(f"x={x}" for x in XS) + " |"
    P(hdr)
    P("|" + "---|" * (len(XS) + 2))
    for key in sorted(R):
        v = np.array([a for a, _ in R[key]])
        P(f"| {key[0]} · {key[1]} · {key[2]} | {len(v)} | " + " | ".join(cell(v[:, k]) for k in range(len(XS))) + " |")
    P("\nBook top at tb against the tape price at A + x, bps, + = book worse for us; each cell: legs more than 20 bps worse / better / median (trigger rows only):\n")
    P(hdr)
    P("|" + "---|" * (len(XS) + 2))
    for key in sorted(R):
        if key[2] != "trigger":
            continue
        v = np.array([b for _, b in R[key]])
        P(f"| {key[0]} · {key[1]} | {len(v)} | " + " | ".join(cell(v[:, k]) for k in range(len(XS))) + " |")
    open(out, "w", encoding="utf-8").write("\n".join(L) + "\n")
    print("\n".join(L))


if __name__ == "__main__":
    main(*sys.argv[1:4])
