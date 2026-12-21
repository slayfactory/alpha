#!/usr/bin/env python3
"""TK-1125 engine speed-up: a deterministic sample of a cells file, spread over every axis level (glue; no arithmetic on results).

  python3 sample_cells.py <cells.tsv> <N> <out.tsv>

Keeps the header and the original `cell` ids (the book rows of the sample are compared by id with the full run). The sample holds cells 0, 1, 4, then, for every level of every axis
(cap = the 5th field of the base, ls, lk, ln, lr, ihs, with `-` for a key a cell does not carry), the first two cells that carry it (in file order, spread by a stride), then every cell at an even stride up to N."""
import csv
import sys

src, n, out = sys.argv[1], int(sys.argv[2]), sys.argv[3]
rows = list(csv.reader(open(src, newline=""), delimiter="\t"))
head, body = rows[0], rows[1:]
ci, bi = head.index("canon"), head.index("base")


def levels(r):
    kv = dict(x.split("=", 1) for x in r[ci].split(";")[1:] if "=" in x)
    base = r[bi].split(";")[0].split(":")
    d = {"cap": base[5] if len(base) > 5 else "-"}
    for k in ("ls", "lk", "ln", "lr", "ihs"):
        d[k] = kv.get(k, "-")
    return d


chosen = [i for i in (0, 1, 4) if i < len(body)]
seen = {}
for i, r in enumerate(body):
    for k, v in levels(r).items():
        seen.setdefault((k, v), []).append(i)
for key in sorted(seen):
    idx = seen[key]
    for j in (0, len(idx) // 2):
        if idx[j] not in chosen:
            chosen.append(idx[j])
step = max(1, len(body) // max(1, n - len(chosen)))
i = 0
while len(chosen) < n and i < len(body):
    if i not in chosen:
        chosen.append(i)
    i += step
chosen = sorted(set(chosen))[:n] if len(chosen) > n else sorted(set(chosen))
with open(out, "w", newline="") as f:
    w = csv.writer(f, delimiter="\t", lineterminator="\n")
    w.writerow(head)
    for i in chosen:
        w.writerow(body[i])
print(f"sample {len(chosen)} of {len(body)} cells -> {out}; levels covered {len(seen)}")
