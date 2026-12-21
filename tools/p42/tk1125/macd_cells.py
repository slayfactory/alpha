#!/usr/bin/env python3
"""TK-1125 MACD exit, the cells generator of the pre-registered grid (L-1058, kb/task/TK-1125/macd-exit/prereg-draft.md § 2 - 3). GLUE ONLY (В-339): it appends the exit tail to the host's
base and canon columns of run J's cells-j.tsv and numbers the rows; no number is computed here.

  python3 macd_cells.py <cells-j.tsv> <host H-J|H-H> <phase ms 0|250|500|750> <out dir> [pilot]

Writes <out dir>/cells.tsv (the header + OFF + the 384 cells, or OFF + the 12 pre-named cells for `pilot`) and <out dir>/cellmap.tsv (id, role, kind, rule, mode, intrabar, fast, slow, signal, timer_k, target_pct, pre, tail).
The bucket offset `mo` is paired with the phase: phase 0 / 250 / 500 / 750 ms -> mo 0 / 62 / 125 / 187. Cell ids are the same in every phase of a host (the id names the exit setting, not the offset).
Count (by the draft): lattice 27 x 12 = 324 + textbook 12/26/9 x 12 = 12 + unions at 2/39/15 = 16 -> 352 exit cells; baselines 24 timers + 2 first-lower-close + 6 targets = 32; OFF = id 0; 385 rows."""
import itertools
import os
import sys

HOSTS = {"H-J": "0", "H-H": "32"}  # the run J cell ids of the host books
MO = {0: 0, 250: 62, 500: 125, 750: 187}
RULES = ["R", "G", "T"]
UNIONS = ["RG", "RT", "GT", "RGT"]
MODES = [1, 2]
READS = [0, 1]
FAST, SLOW, SIG = [2, 3, 6], [26, 39, 52], [9, 15, 21]
DEF = (2, 39, 15)
TIMERS = [0, 1, 2, 3, 4, 6, 8, 10, 20, 40, 120, 240]
TARGETS = ["0.5", "1", "2"]


def rows():
    """(role, kind, rule, mode, intrabar, fast, slow, sig, timer_k, tgt, pre) per cell, in the id order."""
    out = [("off", "-", "-", 0, 0, 0, 0, 0, -1, "-", 0)]
    for f, s, g in itertools.product(FAST, SLOW, SIG):
        for r, m, i in itertools.product(RULES, MODES, READS):
            pre = 1 if (f, s, g) == DEF else 0
            out.append(("lattice", "m", r, m, i, f, s, g, -1, "-", pre))
    for r, m, i in itertools.product(RULES, MODES, READS):
        out.append(("textbook", "m", r, m, i, 12, 26, 9, -1, "-", 0))
    for r, m, i in itertools.product(UNIONS, MODES, READS):
        out.append(("union", "m", r, m, i, DEF[0], DEF[1], DEF[2], -1, "-", 0))
    for m in MODES:
        for k in TIMERS:
            out.append(("timer", "t", "-", m, 0, 0, 0, 0, k, "-", 0))
    for m in MODES:
        out.append(("lower", "d", "-", m, 0, 0, 0, 0, -1, "-", 0))
    for m in MODES:
        for p in TARGETS:
            out.append(("target", "p", "-", m, 0, 0, 0, 0, -1, p, 0))
    return out


def tail(c, mo):
    role, kind, rule, mode, intra, f, s, g, k, p, _ = c
    if role == "off":
        return ""
    t = ";mx=%d" % mode
    if kind == "m":
        t += ";mr=%s;mi=%d;mf=%d;ms=%d;mg=%d" % (rule, intra, f, s, g)
    elif kind == "t":
        t += ";mk=t;mn=%d" % k
    elif kind == "d":
        t += ";mk=d"
    else:
        t += ";mk=p;mp=%s" % p
    return t + ";mo=%d" % mo


def main():
    src, host, phase, out = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]
    pilot = len(sys.argv) > 5 and sys.argv[5] == "pilot"
    cid = HOSTS[host]
    mo = MO[phase]
    allr = rows()
    cells = list(enumerate(allr))
    if pilot:
        cells = [(i, c) for i, c in cells if c[0] == "off" or c[10] == 1]
    with open(src, encoding="utf-8") as fh:
        lines = fh.read().rstrip("\n").split("\n")
    head, base = lines[0], None
    for ln in lines[1:]:
        f = ln.split("\t")
        if f[0] == cid:
            base = f
    assert base is not None, "host cell %s not in %s" % (cid, src)
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, "cells.tsv"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write(head + "\n")
        for i, c in cells:
            f = list(base)
            t = tail(c, mo)
            f[0] = str(i)
            f[2] = f[2] + t
            f[3] = f[3] + t
            fh.write("\t".join(f) + "\n")
    with open(os.path.join(out, "cellmap.tsv"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("id\trole\tkind\trule\tmode\tintrabar\tfast\tslow\tsig\ttimer_k\ttarget_pct\tpre\ttail\n")
        for i, c in cells:
            fh.write("%d\t%s\t%s\t%s\t%d\t%d\t%d\t%d\t%d\t%d\t%s\t%d\t%s\n" % (i, c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], c[8], c[9], c[10], tail(c, mo)))
    n = len(cells)
    print("host %s phase %d mo %d: %d rows (%s)" % (host, phase, mo, n, "pilot" if pilot else "stage B: OFF + %d" % (n - 1)))


if __name__ == "__main__":
    main()
