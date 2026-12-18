#!/usr/bin/env python3
"""TK-1125 gaps 1 / 2 / 8: the cell list of the Rust stack walker (`alpha-wick walk --cells`) for the R2 base and the P8 W120 cell: the owner's exits alone and crossed.
Owner: «по отдельности и вместе» · «я писал всё в раст». Glue only (Python): it writes parameter vectors, nothing is computed here; the vector layout is `src/wickwalk/kernel.rs` `P_*` (every distance in PERCENT).

  cells <out cells.tsv>      one line per cell: name, tau, natf, p0..p17

Names follow `wick_r5.py` where the cell exists there (stk-stoppx1 = a stack stop 1 % beyond the stack's average price; stk-stopcap2 = the stack's loss reaching 2 % of the coin's capital; stk-takepx1; stk-takenat0.5 = a take at 0.5 NATR;
stk-rr-px1-1 = stop 1 %, take 1 x 1 %; stk-mem<tau> = the exit target is the centre with memory tau s, tau 20 = the control; stk-frozen = the centre frozen at the decision second; tti1 = trailing take (i) 1 %)."""
import sys

NAMES = ("stopcap", "stoppx", "stopnat", "takepx", "takenat", "rr", "avgarm", "avgoff", "cutk", "cutf", "bea", "tsa", "tsb", "ttk", "cmode", "far", "rgk", "rgx")
NATR_KEYS = ("takenat", "stopnat")


def sp(**kw):
    v = [0.0] * len(NAMES)
    for k, x in kw.items():
        v[NAMES.index(k)] = float(x)
    return v


def g(x):
    return f"{x:g}"


def cells():
    out = [("ctrl-live", 0.0, sp())]
    for x in (1, 2, 4):
        out.append((f"stk-stoppx{g(x)}", 0.0, sp(stoppx=x)))
    for x in (1, 2, 4):
        out.append((f"stk-stopcap{g(x)}", 0.0, sp(stopcap=x)))
    for x in (0.5, 1, 2, 4):
        out.append((f"stk-takepx{g(x)}", 0.0, sp(takepx=x)))
    out.append(("stk-rr-px1-1", 0.0, sp(stoppx=1, rr=1)))
    for x in (0.25, 0.5):
        out.append((f"stk-takenat{g(x)}", 0.0, sp(takenat=x)))
    for tau in (5, 20, 80):
        out.append((f"stk-mem{g(tau)}", float(tau), sp()))
    out.append(("stk-frozen", 0.0, sp(cmode=1)))
    # crossed: the NATR take x a 2 % stack stop x the trailing take (i) 1 %, both readings of the 2 % stop; and the % take beside them
    for nt in (0.25, 0.5):
        out.append((f"tog-takenat{g(nt)}+tti1", 0.0, sp(takenat=nt, ttk=1)))
        for st, kw in (("stopcap2", dict(stopcap=2)), ("stoppx2", dict(stoppx=2))):
            out.append((f"tog-{st}+takenat{g(nt)}", 0.0, sp(takenat=nt, **kw)))
            out.append((f"tog-{st}+takenat{g(nt)}+tti1", 0.0, sp(takenat=nt, ttk=1, **kw)))
    for st, kw in (("stopcap2", dict(stopcap=2)), ("stoppx2", dict(stoppx=2))):
        out.append((f"tog-{st}+takepx1", 0.0, sp(takepx=1, **kw)))
        out.append((f"tog-{st}+takepx1+tti1", 0.0, sp(takepx=1, ttk=1, **kw)))
    out.append(("tog-takepx1+tti1", 0.0, sp(takepx=1, ttk=1)))
    return out


def write(path):
    cs = cells()
    names = [c[0] for c in cs]
    assert len(set(names)) == len(names), "duplicate cell names"
    lines = ["# name\ttau\tnatf\tp0..p17 (kernel::P_*), TK-1125 G128: the owner's exits alone and crossed"]
    for name, tau, par in cs:
        natf = 1 if any(par[NAMES.index(k)] > 0 for k in NATR_KEYS) else 0
        lines.append("\t".join([name, repr(float(tau)), str(natf)] + [repr(float(x)) for x in par]))
    with open(path, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(lines) + "\n")
    print(f"cells {path}: {len(cs)}")


if __name__ == "__main__":
    if sys.argv[1] == "cells":
        write(sys.argv[2])
    else:
        raise SystemExit(f"unknown command {sys.argv[1]}")
