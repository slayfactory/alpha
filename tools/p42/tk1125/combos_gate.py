#!/usr/bin/env python3
"""TK-1125 combos gate (glue): the OFF row (cell 0) of every pass equals run J's stored book of the host, block by block (n_pos, n_fills, net, dd, fp_in, fp_all as strings).
  python3 combos_gate.py <ref book.tsv> <root with <host>-p<phase>/out/book.tsv> [hosts...]"""
import os
import sys

HOSTCELL = {"H-J": "0", "H-H": "32"}
PHASES = [0, 250, 500, 750]
COLS = ["n_pos", "n_fills", "net", "dd", "fp_in", "fp_all"]


def read(path):
    head, rows = None, []
    with open(path, encoding="utf-8") as fh:
        for ln in fh:
            if ln.startswith("#"):
                continue
            f = ln.rstrip("\n").split("\t")
            if head is None:
                head = f
            else:
                rows.append(dict(zip(head, f)))
    return rows


def main():
    ref = read(sys.argv[1])
    root = sys.argv[2]
    hosts = sys.argv[3:] or ["H-J", "H-H"]
    bad = n = 0
    for h in hosts:
        for p in PHASES:
            d = os.path.join(root, "%s-p%d" % (h, p), "out", "book.tsv")
            if not os.path.exists(d):
                print("MISSING", d)
                bad += 1
                continue
            got = {r["block"]: r for r in read(d) if r["cell"] == "0" and r["part"] == str(p)}
            want = {r["block"]: r for r in ref if r["cell"] == HOSTCELL[h] and r["part"] == str(p)}
            for blk, w in want.items():
                g = got.get(blk)
                n += 1
                if g is None or any(g.get(c) != w.get(c) for c in COLS):
                    bad += 1
                    print("DIFF", h, p, blk, [(c, g.get(c) if g else None, w.get(c)) for c in COLS if not g or g.get(c) != w.get(c)])
    print("gate: %d blocks compared, %d differ" % (n, bad))
    sys.exit(1 if bad else 0)


main()
