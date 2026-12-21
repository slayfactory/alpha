#!/usr/bin/env python3
"""TK-1125 retune run M, cells: the ladder past the edges of run L (more rungs than 12 - lk, a same-side cap that binds) around run J's best book (`edge:0` of run J).
Glue only: the ladder axes (E6 `ls` = the first rung d1 at `lk` 1, E8 `lk`, E7 `ln`, E14 cap) come from `alpha-wickentry retune gen --kind joint --ln-wide` (`ln` is NOT clipped to 12 - lk); this script only
(1) appends `;lr=<r>` to the base string of every grid row (a wide ladder is valid only with `lr`), (2) drops exact duplicate base strings (the first row of a base string wins), (3) adds the reference rows
(run L cells 183, 245, 371, 373 from `cells-l.tsv`, run K cell 2874 from `cells-k.tsv`; a reference already in the grid is not repeated and is named in the counts), (4) numbers the rows from 0. Row 0 = the centre re-run
(the equality control against run J's `edge:0`). It also finds every row whose base string was already run in run K or run L (the equality controls against the old engine; these are not new trials).
usage: cells_m.py <cells-lad.tsv (joint --ln-wide, row 0 = centre)> <run K cells-k.tsv> <run L cells-l.tsv> <out cells-m.tsv> <out counts.json> <out eq-old.txt>
"""
import csv, json, sys

LR = ["1.1", "1.15", "1.2", "1.25"]            # geometric spacing levels (`lr` = the ratio of the next multiple to the one before)
REF_L = [183, 245, 371, 373]                    # run L: the best by S with the bars (373), its runner-up (183), the best by S_own (245), the best by S without the bars (371)
REF_K = [2874]                                  # run K: the best by S


def rd(path):
    with open(path, newline="", encoding="utf-8") as f:
        lines = [ln for ln in f if not ln.startswith("#")]
    return list(csv.reader(lines, delimiter="\t"))


lad, kcells, lcells = rd(sys.argv[1]), rd(sys.argv[2]), rd(sys.argv[3])
hdr = lad[0]
assert kcells[0] == hdr and lcells[0] == hdr, "the cell files have different headers"
ib, ic, ig = hdr.index("base"), hdr.index("canon"), hdr.index("group")
kid = {r[ib]: r[0] for r in kcells[1:]}         # run K: base string -> cell id
lid = {r[ib]: r[0] for r in lcells[1:]}         # run L: base string -> cell id
centre = lad[1]
group = centre[ig]
out, seen, where = [], set(), {}


def add(row, lr, tag):
    r = list(row)
    r[ig] = group
    if lr:
        r[ib], r[ic] = row[ib] + ";lr=" + lr, row[ic] + ";lr=" + lr
    if r[ib] in seen:
        return False
    seen.add(r[ib])
    where[r[ib]] = len(out)
    out.append(r)
    return True


add(centre, "", "centre")
n_grid = 0
for row in lad[2:]:
    for lr in LR:
        n_grid += add(row, lr, "grid")
# the references: the exact base string of the old cell; if the grid already holds it, the grid row is the reference
refs = []
for src, ids in ((lcells, REF_L), (kcells, REF_K)):
    byid = {r[0]: r for r in src[1:]}
    for i in ids:
        row = byid[str(i)]
        was = row[ib] in seen
        add(row, "", "ref")
        refs.append({"source": "L" if src is lcells else "K", "id": i, "row": where[row[ib]], "in_grid": was})
eq_l, eq_k = [], []
with open(sys.argv[4], "w", newline="", encoding="utf-8") as f:
    f.write("\t".join(hdr) + "\n")
    for i, r in enumerate(out):
        r = list(r)
        r[0] = str(i)
        if r[ib] in lid:
            eq_l.append((i, lid[r[ib]]))
        if r[ib] in kid:
            eq_k.append((i, kid[r[ib]]))
        f.write("\t".join(r) + "\n")
old = {r[ib] for r in out} & (set(kid) | set(lid))
counts = {"rows": len(out), "centre": 1, "grid_distinct": n_grid, "lad_rows_in": len(lad) - 2, "levels_lr": len(LR),
          "refs": refs, "distinct_base": len(seen), "already_run_in_run_l": len(eq_l), "already_run_in_run_k": len(eq_k),
          "already_run_any": len(old), "new": len(out) - len(old), "centre_base_in_run_l": centre[ib] in lid}
print(json.dumps(counts))
json.dump(counts, open(sys.argv[5], "w"))
with open(sys.argv[6], "w") as f:
    f.write("L " + ",".join(f"{a}={b}" for a, b in eq_l) + "\n")
    f.write("K " + ",".join(f"{a}={b}" for a, b in eq_k) + "\n")
