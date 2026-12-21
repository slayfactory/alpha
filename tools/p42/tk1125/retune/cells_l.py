#!/usr/bin/env python3
"""TK-1125 retune run L, cells: the joint ladder grid past the edges of run K (`ls` up, `lr` down) around run J's best book (`edge:0` of run J), crossed with the spacing key `lr` (geometric levels only; the stop `ihs` stays off).
Glue only: the ladder axes (E6 `ls`, E8 `lk`, E7 `ln`, E14 cap) come from `alpha-wickentry retune gen --kind joint` (the engine clips `ln` to 12 - `lk` in the base string, so two requested pairs can give one book); this script only
(1) appends `;lr=<r>` to the base string, (2) drops exact duplicate base strings (the first row of a base string wins), (3) numbers the rows from 0. Row 0 = the centre re-run (the equality control against run J's `edge:0`).
It also finds the rows whose base string was already run in run K (`cells-k.tsv`): these are the second equality control (run L cell = run K cell, same base string) and are not new trials.
usage: cells_l.py <cells-lad.tsv (joint, row 0 = centre)> <run K cells-k.tsv> <out cells-l.tsv> <out counts.json> <out eq-k.txt>
"""
import csv, json, sys

LR = ["1.1", "1.15", "1.2", "1.25", "1.3"]   # geometric spacing levels (`lr` = the ratio of the next multiple to the one before)


def rd(path):
    with open(path, newline="", encoding="utf-8") as f:
        lines = [ln for ln in f if not ln.startswith("#")]
    return list(csv.reader(lines, delimiter="\t"))


lad, kcells = rd(sys.argv[1]), rd(sys.argv[2])
hdr = lad[0]
ib, ic = hdr.index("base"), hdr.index("canon")
kb = kcells[0].index("base")
kid = {r[kb]: r[0] for r in kcells[1:]}          # run K: base string -> cell id
centre = lad[1]
out, seen = [], set()


def add(row, lr):
    r = list(row)
    if lr:
        r[ib], r[ic] = row[ib] + ";lr=" + lr, row[ic] + ";lr=" + lr
    if r[ib] in seen:
        return False
    seen.add(r[ib])
    out.append(r)
    return True


add(centre, "")
n_grid = 0
for row in lad[2:]:
    for lr in LR:
        n_grid += add(row, lr)
eq_k = []
with open(sys.argv[3], "w", newline="", encoding="utf-8") as f:
    f.write("\t".join(hdr) + "\n")
    for i, r in enumerate(out):
        r = list(r)
        r[0] = str(i)
        if r[ib] in kid:
            eq_k.append((i, kid[r[ib]]))
        f.write("\t".join(r) + "\n")
counts = {"rows": len(out), "centre": 1, "grid": n_grid, "lad_rows_in": len(lad) - 2, "distinct_base": len(seen),
          "already_run_in_run_k": len(eq_k), "new": len(out) - len(eq_k), "centre_base_in_run_k": centre[ib] in kid}
print(json.dumps(counts))
json.dump(counts, open(sys.argv[4], "w"))
with open(sys.argv[5], "w") as f:
    f.write(",".join(f"{a}={b}" for a, b in eq_k) + "\n")
