#!/usr/bin/env python3
"""TK-1125 retune, run D: independent count over the reducer's files (glue, no engine).

Per stage-2 region: cells, admitted, fails by condition (a)-(h), complete 3^6 = 729 blocks, the best admitted share of a block,
and how many blocks reach 90 % / 85 %. Reads `<stage>/cells.tsv` (V_ columns) and the reducer's `cells-scored.tsv`.
usage: region_blocks.py <retune root> <reducer out dir> <stage:cells.tsv> ...   e.g. s2 s2r3
The block of a cell = itself +-1 rank on each of the six axes (the rank = the dense rank of the value among the distinct values of
its region, as the reducer does); a block is complete when all 729 cells exist and the cell is interior on every axis.
"""
import csv, itertools, sys, collections

AX = ["E11", "E2", "E1", "E3", "E9", "E13"]
root, red, stages = sys.argv[1].rstrip("/") + "/", sys.argv[2].rstrip("/") + "/", sys.argv[3:]
cells = {}
for st in stages:
    for r in csv.DictReader(open(root + st + "/cells.tsv"), delimiter="\t"):
        cells[st + ":" + r["cell"]] = r
sc = {r["cell"]: r for r in csv.DictReader(open(red + "cells-scored.tsv"), delimiter="\t")}
reg = collections.defaultdict(list)
for k, r in cells.items():
    reg[r["group"]].append(k)

def num(x):
    try:
        return float(x)
    except ValueError:
        return None

print("region\tcells\tadmitted\tfail_a\tfail_b\tfail_c\tfail_d\tfail_e\tfail_h\tfail_p\tlevels\tcomplete_blocks\tbest_share_pct\tbest_cell\tblocks_ge90\tblocks_ge85")
for g, ks in sorted(reg.items()):
    vals = {a: sorted({num(cells[k]["V_" + a]) if num(cells[k]["V_" + a]) is not None else cells[k]["V_" + a] for k in ks},
                      key=lambda x: (isinstance(x, str), x)) for a in AX}
    rank = {a: {v: i for i, v in enumerate(vals[a])} for a in AX}
    coord = {k: tuple(rank[a][num(cells[k]["V_" + a]) if num(cells[k]["V_" + a]) is not None else cells[k]["V_" + a]] for a in AX) for k in ks}
    inv = {c: k for k, c in coord.items()}
    nl = [len(vals[a]) for a in AX]
    adm = lambda k: sc[k]["admitted"] == "1"
    shares = []
    for k in ks:
        c = coord[k]
        if not all(0 < c[i] < nl[i] - 1 for i in range(6)):
            continue
        hit = tot = 0
        for d in itertools.product((-1, 0, 1), repeat=6):
            kk = inv.get(tuple(c[i] + d[i] for i in range(6)))
            if kk is not None:
                tot += 1
                hit += adm(kk)
        if tot == 729:
            shares.append((hit / 729.0, k))
    shares.sort(reverse=True)
    f = {x: sum(1 for k in ks if sc[k][x] == "0") for x in "abcdehp"}
    best = shares[0] if shares else (float("nan"), "")
    print("\t".join(map(str, [g, len(ks), sum(adm(k) for k in ks), f["a"], f["b"], f["c"], f["d"], f["e"], f["h"], f["p"],
                              "/".join(map(str, nl)), len(shares), round(100 * best[0], 1), best[1],
                              sum(1 for s in shares if s[0] >= 0.9), sum(1 for s in shares if s[0] >= 0.85)])))
