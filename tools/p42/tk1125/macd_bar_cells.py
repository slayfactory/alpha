#!/usr/bin/env python3
"""TK-1125 MACD on 0.1-s bars against 0.25-s bars: the cells generator (pre-registration `kb/task/TK-1125/macd-exit/bar100-prereg.md`).
GLUE ONLY (В-339): it appends exit tails to the host's base and canon columns of run J's cells-j.tsv, numbers the rows and writes the table views
(cellmap subsets); no number is computed here.

  python macd_bar_cells.py <cells-j.tsv> <out root>

Writes, per pass <host>-p<phase>: cells.tsv (57 rows), cellmap.tsv (all rows, with the cost row and the bar) and views/<view>.tsv (the cellmap of one
table view); <out root>/views.txt lists the 6 views. Rows per cost row (c0, c1, c2), 19 each: OFF; per combo (the owner's setting, no stop) C1 = R Only,
C2 = P Only, C3 = R OrTake, C4 = P OrTake (decision В-354: «трейл макди» is the peak rule P), and the reference rows of the old reading C2T = T Only,
C4T = T OrTake, the three bars: (c) 250 ms at 2 / 39 / 15 (today), (a) 100 ms at 2 / 39 / 15 (the owner's «faster»), (b) 100 ms at 5 / 98 / 38 (the same span in time).
The OFF row of c0 is id 0 (the combos gate compares cell 0 with run J's book).
Views (one cost row, one reference): `<cost>-vs250` = OFF (role off), (c) as the no-stop twin (role combo0), (a) and (b) as role combo with the bar in
the stop slot (`mw100`, `mw100x2.5`): `retune combos-tables` gives (a) and (b) their bands against OFF (`off_*`) and against (c) (`twin_*`);
`<cost>-ab` = OFF, (b) as combo0, (a) as combo `mw100`: (a) against (b), the period effect at one bar.
"""
import os
import sys

HOSTS = {"H-J": "0", "H-H": "32"}  # run J cell ids of the host books (as combos_cells.py)
PHASES = [0, 250, 500, 750]
# the bucket offset paired with the phase: the same quarter of the bar (combos grid: 0 / 62 / 125 / 187 on 250 ms; 0 / 25 / 50 / 75 on 100 ms)
MO = {250: {0: 0, 250: 62, 500: 125, 750: 187}, 100: {0: 0, 250: 25, 500: 50, 750: 75}}
# (combo, rule, mode): В-354 - C2 / C4 run the peak rule P; C2T / C4T keep rule T as the reference «old reading» (the stored combos grid's C2 / C4)
COMBOS = [("C1", "R", 1), ("C2", "P", 1), ("C3", "R", 2), ("C4", "P", 2), ("C2T", "T", 1), ("C4T", "T", 2)]
# (name in the stop slot of the views, bar ms, periods)
BARS = [("-", 250, (2, 39, 15)), ("mw100", 100, (2, 39, 15)), ("mw100x2.5", 100, (5, 98, 38))]
# the cost rows (as offstop_cells.py c0 - c2): ml = exit order delay ms (-1 = stored), mt = ticks against the position on a taker exit
COSTS = [("c0", ""), ("c1", "ml=100;mt=2"), ("c2", "ml=250;mt=2")]


def rows():
    """(cost, role, combo, rule, mode, bar name, bar ms, (f, s, g)) per cell, in id order."""
    out = []
    for cost, _ in COSTS:
        out.append((cost, "off", "-", "-", 0, "-", 0, (0, 0, 0)))
        for combo, rule, mode in COMBOS:
            for name, w, fsg in BARS:
                out.append((cost, "combo0" if name == "-" else "combo", combo, rule, mode, name, w, fsg))
    return out


def tail(c, phase):
    cost, role, combo, rule, mode, name, w, (f, s, g) = c
    t = ""
    if role != "off":
        t += ";mx=%d;mr=%s;mi=0;mf=%d;ms=%d;mg=%d;mo=%d" % (mode, rule, f, s, g, MO[w][phase])
        if w != 250:
            t += ";mw=%d" % w
    ct = dict(COSTS)[cost]
    if ct:
        t += ";" + ct
    return t


MAP_HEAD = "id\tcost\trole\tcombo\trule\tmode\tsetting\tfast\tslow\tsig\tstop\tbar_ms\ttail\n"


def map_line(i, c, phase, role=None, stop=None):
    cost, r, combo, rule, mode, name, w, (f, s, g) = c
    return "%d\t%s\t%s\t%s\t%s\t%s\t%s\t%d\t%d\t%d\t%s\t%d\t%s\n" % (
        i, cost, role or r, combo, rule, mode, "-" if r == "off" else "default", f, s, g, stop if stop is not None else name, w, tail(c, phase))


def views(cells, phase):
    """{view: [cellmap lines]}."""
    out = {}
    for cost, _ in COSTS:
        vs, ab = [MAP_HEAD], [MAP_HEAD]
        for i, c in cells:
            if c[0] != cost:
                continue
            role, name = c[1], c[5]
            if role == "off":
                vs.append(map_line(i, c, phase))
                ab.append(map_line(i, c, phase))
                continue
            vs.append(map_line(i, c, phase))
            if name == "mw100x2.5":
                ab.append(map_line(i, c, phase, role="combo0", stop="-"))
            elif name == "mw100":
                ab.append(map_line(i, c, phase))
        out["%s-vs250" % cost] = vs
        out["%s-ab" % cost] = ab
    return out


def main():
    src, root = sys.argv[1], sys.argv[2]
    with open(src, encoding="utf-8") as fh:
        lines = fh.read().rstrip("\n").split("\n")
    head = lines[0]
    cells = list(enumerate(rows()))
    names = None
    for host, cid in HOSTS.items():
        base = None
        for ln in lines[1:]:
            f = ln.split("\t")
            if f[0] == cid:
                base = f
        assert base is not None, "host cell %s not in %s" % (cid, src)
        for ph in PHASES:
            d = os.path.join(root, "%s-p%d" % (host, ph))
            os.makedirs(os.path.join(d, "views"), exist_ok=True)
            with open(os.path.join(d, "cells.tsv"), "w", encoding="utf-8", newline="\n") as fh:
                fh.write(head + "\n")
                for i, c in cells:
                    f = list(base)
                    t = tail(c, ph)
                    f[0] = str(i)
                    f[2] = f[2] + t
                    f[3] = f[3] + t
                    fh.write("\t".join(f) + "\n")
            with open(os.path.join(d, "cellmap.tsv"), "w", encoding="utf-8", newline="\n") as fh:
                fh.write(MAP_HEAD)
                for i, c in cells:
                    fh.write(map_line(i, c, ph))
            vw = views(cells, ph)
            names = list(vw)
            for v, ls in vw.items():
                with open(os.path.join(d, "views", v + ".tsv"), "w", encoding="utf-8", newline="\n") as fh:
                    fh.write("".join(ls))
    with open(os.path.join(root, "views.txt"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(names) + "\n")
    print("cells: %d rows a pass, 8 passes; views: %s" % (len(cells), " ".join(names)))


if __name__ == "__main__":
    main()
