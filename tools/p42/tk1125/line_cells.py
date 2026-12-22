#!/usr/bin/env python3
"""TK-1125 the working line, one rule at a time (PS-1482, `macd-exit/line-check-prereg.md` § 4): the cell files, 15 rows a grid, from the
stored rows of the map of the blow (cells 12 `q-be4-w1000` and 61 `q-be5-w1000-bb2`), one key changed a row. Glue only.
usage: line_cells.py <dir with blow-map cells-p*.tsv> <out dir>"""
import pathlib, sys

src, out = map(pathlib.Path, sys.argv[1:3])
M, L = "61", "12"
# id, name, source row, (old, new) edits of the stored string
CELLS = [
    (61, "M0", M, []),
    (101, "S1-ml50", M, [("ml=100", "ml=50")]),
    (102, "S2-ml250", M, [("ml=100", "ml=250")]),
    (103, "S3-ml500", M, [("ml=100", "ml=500")]),
    (104, "Q1-bq15000", M, [("bf=50", "bq=15000;bf=50")]),
    (105, "Q2-bq5000", M, [("bf=50", "bq=5000;bf=50")]),
    (106, "Q3-bq1000", M, [("bf=50", "bq=1000;bf=50")]),
    (107, "W1-wave12", M, [("bl=w", "bl=w;wf=12;ws=104;wg=42")]),
    (108, "R1-rs02", M, [("rs=0.25", "rs=0.2")]),
    (109, "R2-rs03", M, [("rs=0.25", "rs=0.3")]),
    (110, "R3-rs035", M, [("rs=0.25", "rs=0.35")]),
    (111, "B1-bb1", M, [("bb=2", "bb=1")]),
    (112, "B2-bb3", M, [("bb=2", "bb=3")]),
    (12, "L0", L, []),
    (113, "LQ3-bq1000", L, [("bf=50", "bq=1000;bf=50")]),
]
NAMES = {M: "q-be5-w1000-bb2", L: "q-be4-w1000"}
out.mkdir(parents=True, exist_ok=True)
for p in (0, 250, 500, 750):
    lines = (src / f"cells-p{p}.tsv").read_text().split("\n")
    head = lines[0]
    rows = {l.split("\t")[0]: l.split("\t") for l in lines[1:] if l}
    table = [head]
    for cell, name, at, edits in CELLS:
        row = rows[at]
        assert row[6] == NAMES[at] and row[2] == row[3], (p, at, row[6])
        s = row[2]
        for old, new in edits:
            assert s.count(";%s;" % old) == 1, (name, old)
            s = s.replace(";%s;" % old, ";%s;" % new)
        table.append("\t".join([str(cell), "line", s, s] + row[4:6] + [name] + row[7:]))
        assert table[-1].count("\t") == head.count("\t")
    (out / f"cells-p{p}.tsv").write_bytes(("\n".join(table) + "\n").encode())
names = ["cell\tname\tbase\ttwin"]
names += [f"{c}\t{n}\t{'-' if not e else int(at)}\t-" for c, n, at, e in CELLS]
(out / "cells-read.tsv").write_bytes(("\n".join(names) + "\n").encode())
