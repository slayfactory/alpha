#!/usr/bin/env python3
"""TK-1125 the pause of the stop on the blow entry: the cell files (41 rows a grid) from the row without a stop (id 299 of the risk run). Glue only.
usage: pause_cells.py <cells-rr-p0.tsv> <out dir>"""
import pathlib, sys
src, out = sys.argv[1:3]
L = open(src).read().split("\n")
head, tail = L[0], None
for l in L[1:]:
    f = l.split("\t")
    if f[0] == "299":
        base, tail = f[2], f[7:]
assert tail is not None and base.count("ln=10;mx=1") == 1 and base.count("mo=125") == 1 and "ihs" not in base and "mf=12;ms=104;mg=42" in base
rows = [("none", "", "-")]
for st in (1, 1.5, 2):
    for sg in (0.05, 0, 0.25, 1, 3):
        rows.append(("a%g-p%g" % (st, sg), "ihs=%g;sr=a;sg=%g;" % (st, sg), "a%g-p0" % st))
for st in (0.1, 0.3, 0.5, 1):
    for sg in (0.05, 0.25, 1, 3):
        rows.append(("w%g-p%g" % (st, sg), "ihs=%g;sg=%g;" % (st, sg), "a1-p0,w0.5-p0.05" if (st, sg) == (0.5, 1) else "a1-p0"))
rows += [("a0.5-p0", "ihs=0.5;sr=a;sg=0;", "-"), ("a0.5-p0.25", "ihs=0.5;sr=a;sg=0.25;", "a0.5-p0"), ("a0.5-p1", "ihs=0.5;sr=a;sg=1;", "a0.5-p0"), ("a1-p2", "ihs=1;sr=a;sg=2;", "a1-p0"), ("w0.5-p2", "ihs=0.5;sg=2;", "a1-p0")]
rows += [("q%g" % q, q, "-" if q == 0.25 else "q0.25") for q in (0.15, 0.2, 0.25, 0.3)]  # the stop as a share of the blow, the neighbours of X3 (PS-1471)
assert len(rows) == 41 and len({r[0] for r in rows}) == 41
ids = {n: i for i, (n, _, _) in enumerate(rows)}
for p, mo in ((0, 125), (250, 187), (500, 0), (750, 62)):
    T = [head]
    for i, (n, k, _) in enumerate(rows):
        s = (base + ";rs=%g;rx=b;rq=1" % k if n[0] == "q" else base.replace("ln=10;mx=1", "ln=10;" + k + "mx=1")).replace("mo=125", "mo=%d" % mo)
        T.append("\t".join([str(i), "pause", s, s, "-1", "-1", n] + tail))
        assert T[-1].count("\t") == head.count("\t")
    pathlib.Path(out, "cells-p%d.tsv" % p).write_bytes(("\n".join(T) + "\n").encode())
C = ["cell\tname\tbase\ttwin"] + ["%d\t%s\t%s\t-" % (i, n, "-" if b in ("-", n) else ",".join(str(ids[x]) for x in b.split(","))) for i, (n, _, b) in enumerate(rows)]
pathlib.Path(out, "cells-read.tsv").write_bytes(("\n".join(C) + "\n").encode())
