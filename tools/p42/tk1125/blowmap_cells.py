#!/usr/bin/env python3
"""TK-1125 the map of the blow (size x window) under the two candidate stops of the shorts: the cell files, 64 rows a grid, from rows q0.25 and a1.5-p0.05 of the pause run. Glue only.
usage: blowmap_cells.py <pause cells-p0.tsv> <out dir>"""
import pathlib, sys
src, out = sys.argv[1:3]
L = open(src).read().split("\n")
head, src_rows = L[0], {l.split("\t")[6]: l.split("\t") for l in L[1:] if l}
q, a = src_rows["q0.25"], src_rows["a1.5-p0.05"]
for r in (q, a):
    assert r[2].count("be=4;bb=2;bf=50;") == 1 and r[2].count("mo=125") == 1 and "bw=" not in r[2] and r[2].count("mf=12;ms=104;mg=42") == 1
rows = []
for nm, r in (("q", q), ("a", a)):
    for be in (2.5, 3, 4, 5, 6, 8):
        for bw in (250, 500, 1000, 2000, 5000):
            if be == 8 and bw < 1000:
                continue  # under 40 trades a grid
            rows.append(("%s-be%g-w%d" % (nm, be, bw), r, be, be / 2, bw))
rows += [("q-be%g-w%d-bb2" % x, q, x[0], 2, x[1]) for x in ((2.5, 1000), (3, 500), (3, 1000), (3, 2000), (5, 500), (5, 1000), (5, 2000), (6, 1000))]
assert len(rows) == 64 and len({x[0] for x in rows}) == 64
ids = {x[0]: i for i, x in enumerate(rows)}
for p, mo in ((0, 125), (250, 187), (500, 0), (750, 62)):
    T = [head]
    for i, (n, r, be, bb, bw) in enumerate(rows):
        s = r[2].replace("be=4;bb=2;bf=50;", "be=%g;bb=%g;%sbf=50;" % (be, bb, "" if bw == 1000 else "bw=%d;" % bw)).replace("mo=125", "mo=%d" % mo)
        T.append("\t".join([str(i), "blowmap", s, s, "-1", "-1", n] + r[7:]))
        assert T[-1].count("\t") == head.count("\t")
    pathlib.Path(out, "cells-p%d.tsv" % p).write_bytes(("\n".join(T) + "\n").encode())
C = ["cell\tname\tbase\ttwin"]
for i, (n, *_) in enumerate(rows):
    b = n[0] + "-be4-w1000"
    C.append("%d\t%s\t%s\t-" % (i, n, "-" if n == b else ids[b]))
pathlib.Path(out, "cells-read.tsv").write_bytes(("\n".join(C) + "\n").encode())
