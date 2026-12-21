#!/usr/bin/env python3
"""TK-1125 retune run K, cells: the joint ladder grid around run J's best book (`edge:0` of run J), crossed with the spacing key `lr` and the impulse-extreme stop key `ihs`.
Glue only: the ladder axes (E6 `ls`, E8 `lk`, E7 `ln`, E14 cap) come from `alpha-wickentry retune gen` (the engine clips `ln` to 12 - `lk` in the base string, so two requested pairs can give one book); this script only
(1) appends `;lr=<r>` / `;ihs=<h>` to the base string (`lr` 0 = the stored list, `ihs` 0 = off: nothing is appended, the base string is run J's),
(2) drops exact duplicate base strings (the first row of a base string wins), (3) numbers the rows from 0. Row 0 = the centre re-run (the equality control against run J's `edge:0`).
usage: cells_k.py <cells-lad.tsv (joint, row 0 = centre)> <cells-cross.tsv (edge, row 0 = centre)> <out cells-k.tsv> [counts.json]
"""
import csv, json, sys

LR = ["", "1.25", "1.4", "1.6", "2"]      # '' = the stored LAD_WIDE list
IHS = ["", "0.1", "0.2"]                  # '' = off


def rd(path):
    with open(path, newline="", encoding="utf-8") as f:
        lines = [ln for ln in f if not ln.startswith("#")]
    return list(csv.reader(lines, delimiter="\t"))


def ext(base, lr, ihs):
    return base + (";lr=" + lr if lr else "") + (";ihs=" + ihs if ihs else "")


lad, cross = rd(sys.argv[1]), rd(sys.argv[2])
hdr = lad[0]
ib, ic, ig = hdr.index("base"), hdr.index("canon"), hdr.index("group")
assert cross[0] == hdr, "the two cell files have different headers"
centre = lad[1]
out, seen = [], set()


def add(row, lr, ihs, tag):
    r = list(row)
    r[ib], r[ic] = ext(row[ib], lr, ihs), ext(row[ic], lr, ihs)
    if r[ib] in seen:
        return False
    seen.add(r[ib])
    out.append((r, tag))
    return True


add(centre, "", "", "centre")
n_cross = 0
# the one-axis cross at the centre (cap 10 = the centre's own): the centre row of the edge file is the centre itself, the others move one ladder axis; every one is also taken with each stop level; the spacing levels at the centre ladder
for row in cross[1:]:
    if row[ib] == centre[ib]:
        continue
    for ihs in IHS:
        n_cross += add(row, "", ihs, "cross")
for lr in LR:
    for ihs in IHS:
        n_cross += add(centre, lr, ihs, "cross")
n_grid = 0
for row in lad[2:]:
    for lr in LR:
        for ihs in IHS:
            n_grid += add(row, lr, ihs, "grid")
with open(sys.argv[3], "w", newline="", encoding="utf-8") as f:
    f.write("\t".join(hdr) + "\n")
    for i, (r, _) in enumerate(out):
        r = list(r)
        r[0] = str(i)
        f.write("\t".join(r) + "\n")
counts = {"rows": len(out), "centre": 1, "cross": n_cross, "grid": n_grid, "lad_rows_in": len(lad) - 2, "cross_rows_in": len(cross) - 2,
          "distinct_base": len(seen)}
print(json.dumps(counts))
if len(sys.argv) > 4:
    json.dump(counts, open(sys.argv[4], "w"))
