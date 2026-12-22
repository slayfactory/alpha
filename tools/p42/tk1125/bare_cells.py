#!/usr/bin/env python3
"""TK-1125 spec v6: the cell files of the bare-spec run (17 rows a grid) from the page kb/task/TK-1125/spec-v6-draft.md. Glue only."""
import re, sys, pathlib
page, tmpl, out = sys.argv[1:4]
t = pathlib.Path(page).read_text(encoding="utf-8")
K = dict(re.findall(r"^(X\d+|167|4350)\t(r2:\S+)$", t, re.M))
assert len(K) == 14, sorted(K)
assert "bq=" not in K["167"]
K["X13"] = K["X5"].replace("topn=25", "topn=20").replace("bl=w;", "bl=w;wf=12;ws=104;wg=42;")
K["X14"] = K["X13"].replace("ihs=1;sr=a;sg=0;", "rs=0.25;")
K["X12"] = K["4350"].replace("topn=25", "topn=20").replace("rg=1.75", "rg=0")  # keeps the stop of A (critic, edit 1): the page's X12 mixed in a new stop
K["X15"] = K["X10"].replace("ihs=1;", "ihs=3;")
assert K["X12"].count("ihs=0.1;sg=10") == 1 and K["X15"] != K["X10"]
assert K["X13"] != K["X5"] and "rs=0.25" in K["X14"] and "ihs" not in K["X14"]
rows = [("B", "167"), ("A", "4350")] + [("X%d" % i, "X%d" % i) for i in range(1, 16)]
head = open(tmpl).readline().rstrip("\n")
n = len(head.split("\t"))
for p, mo in ((0, 125), (250, 187), (500, 0), (750, 62)):
    L = [head]
    for i, (name, k) in enumerate(rows):
        s = K[k]; assert s.count("mo=125") == 1
        s = s.replace("mo=125", "mo=%d" % mo)
        L.append("\t".join([str(i), "spec6", s, s, "-1", "-1", name] + open(tmpl).read().split("\n")[1].split("\t")[7:]))
        assert len(L[-1].split("\t")) == n, (len(L[-1].split("\t")), n)
    pathlib.Path(out, "cells-p%d.tsv" % p).write_bytes(("\n".join(L) + "\n").encode())
B = {"B": "-", "A": "-"}
C = ["cell\tname\tbase\ttwin"] + ["%d\t%s\t%s\t-" % (i, nm, B.get(nm) or ("1" if nm in ("X9", "X10", "X11", "X12", "X15") else "14" if nm == "X14" else "0")) for i, (nm, _) in enumerate(rows)]
pathlib.Path(out, "cells-read.tsv").write_bytes(("\n".join(C) + "\n").encode())
