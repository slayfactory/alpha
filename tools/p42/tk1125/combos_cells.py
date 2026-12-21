#!/usr/bin/env python3
"""TK-1125 MACD + stop combos, the cells generator (pre-registration `kb/task/TK-1125/macd-exit.md` section «Combos»). GLUE ONLY (В-339): it appends the exit tail to the host's base and canon columns of run J's
cells-j.tsv and numbers the rows; no number is computed here.

  python3 combos_cells.py <cells-j.tsv> <host H-J|H-H> <phase ms 0|250|500|750> <out dir> <stops> [smoke]

<stops> = the stop tails written BEFORE the run, joined with '|' (each `ihs=<X %>;sr=<w|f|d>;sg=<G s>`), or `-` for none; the levels of G and X come from the impulse-breathing record, they are NOT chosen here.
Rows: id 0 OFF; per stop tail the OFF + stop reference; per setting (best, default) and combo C1..C4 the combo without a stop (the stage-B twin) and with each stop tail.
  C1 = rule R, `Only` (the MACD replaces the Kalman take) + stop; C2 = rule T (the MACD trail), `Only`; C3 = rule R, `OrTake` (the Kalman take races the signal); C4 = rule T, `OrTake`.
`smoke`: OFF, OFF + the first stop, C1 and C4 of the best setting with the first stop (4 rows).
The bucket offset `mo` is paired with the phase (0 / 250 / 500 / 750 ms -> 0 / 62 / 125 / 187)."""
import os
import sys

HOSTS = {"H-J": "0", "H-H": "32"}  # the run J cell ids of the host books
MO = {0: 0, 250: 62, 500: 125, 750: 187}
# the best stage-B cell (closed bars, intrabar 0) per rule and mode by the median-phase net, named from kb/task/TK-1125/macd-exit/stage-b/cells-<host>.tsv before the run: (fast, slow, signal)
BEST = {
    "H-J": {("R", 1): (6, 52, 21), ("T", 1): (6, 52, 21), ("R", 2): (6, 52, 21), ("T", 2): (6, 39, 21)},
    "H-H": {("R", 1): (6, 52, 21), ("T", 1): (6, 52, 21), ("R", 2): (6, 52, 21), ("T", 2): (6, 52, 21)},
}
DEFAULT = (2, 39, 15)
COMBOS = [("C1", "R", 1), ("C2", "T", 1), ("C3", "R", 2), ("C4", "T", 2)]


def rows(host, stops, smoke):
    """(id, role, combo, rule, mode, setting, (f, s, g), stop tail) per cell."""
    st = [] if stops == "-" else [x for x in stops.split("|") if x]
    out = [("off", "-", "-", 0, "-", (0, 0, 0), "")]
    for s in st:
        out.append(("stop", "-", "-", 0, "-", (0, 0, 0), s))
    if smoke:
        out = out[:2]
        for c, r, m in COMBOS:
            if c in ("C1", "C4"):
                out.append(("combo", c, r, m, "best", BEST[host][(r, m)], st[0] if st else ""))
        return list(enumerate(out))
    for setting in ("best", "default"):
        for c, r, m in COMBOS:
            fsg = BEST[host][(r, m)] if setting == "best" else DEFAULT
            for s in [""] + st:
                out.append(("combo" if s else "combo0", c, r, m, setting, fsg, s))
    return list(enumerate(out))


def tail(c, mo):
    role, combo, rule, mode, setting, (f, s, g), stop = c
    t = ";" + stop if stop else ""  # the stop keys first: the order `extras_suffix` prints (ihs, sr, sg, then the MACD keys)
    if role in ("combo", "combo0"):
        t += ";mx=%d;mr=%s;mi=0;mf=%d;ms=%d;mg=%d;mo=%d" % (mode, rule, f, s, g, mo)
    return t


def main():
    src, host, phase, out, stops = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4], sys.argv[5]
    smoke = len(sys.argv) > 6 and sys.argv[6] == "smoke"
    cid, mo = HOSTS[host], MO[phase]
    cells = rows(host, stops, smoke)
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
        fh.write("id\trole\tcombo\trule\tmode\tsetting\tfast\tslow\tsig\tstop\ttail\n")
        for i, c in cells:
            role, combo, rule, mode, setting, (f, s, g), stop = c
            fh.write("%d\t%s\t%s\t%s\t%s\t%s\t%d\t%d\t%d\t%s\t%s\n" % (i, role, combo, rule, mode, setting, f, s, g, stop or "-", tail(c, mo)))
    print("host %s phase %d mo %d: %d rows (%s)" % (host, phase, mo, len(cells), "smoke" if smoke else "grid"))


if __name__ == "__main__":
    main()
