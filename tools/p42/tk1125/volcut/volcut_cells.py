#!/usr/bin/env python3
"""TK-1125 volatility cut-off study, part 1: the cell files of the label run and the one-axis profiles (glue only: a string edit of the three centres' base strings, no arithmetic).

usage: volcut_cells.py <out dir> <name>=<cells.tsv>:<cell id> [...]      e.g. hbest=/data/tk1125/retune-h/cells-joint.tsv:2 hr7=/data/tk1125/retune-h/cells-joint.tsv:18 ctrl1=/data/tk1125/retune/ctrl/cells.tsv:1
Writes `cells-label.tsv` (the centres as they are: cell 1000 * (k + 1)), `cells-prof.tsv` (the centres + every profile level), `levels.tsv` (centre, axis, level, cell id; a level whose base string
equals an earlier cell's points to that cell: it is not run twice) and `trials.txt` (distinct base strings of the profile file, and how many of them are new against the three centres).
Axes (ONE AXIS AT A TIME, never crossed; every other token stays as the centre has it):
  S-A  hour rank N  `topn=`   5 10 15 20 25 30 40 60 1000 (1000 = all: ranks are <= 539)
  S-B  1-s range gate, sigma `rg=`  0 (off) 1.0 1.25 1.5 1.75 2.0 2.5 3.0 4.0
  S-K5 sigma floor, share of the price `sf=`  0.0001 0.0002 0.0004 0.0008  (= 0.01 / 0.02 / 0.04 / 0.08 %)
"""
import os
import sys

AXES = [
    ("S-A", "topn", ["5", "10", "15", "20", "25", "30", "40", "60", "1000"]),
    ("S-B", "rg", ["0", "1", "1.25", "1.5", "1.75", "2", "2.5", "3", "4"]),
    ("S-K5", "sf", ["0.0001", "0.0002", "0.0004", "0.0008"]),
]


def read_base(path, cid):
    with open(path, encoding="utf-8", newline="") as f:
        lines = [l.rstrip("\n").split("\t") for l in f if l.strip() and not l.startswith("#")]
    head = lines[0]
    ic, ib = head.index("cell"), head.index("base")
    for r in lines[1:]:
        if int(r[ic]) == cid:
            return r[ib]
    sys.exit(f"{path}: no cell {cid}")


def set_token(base, key, val):
    toks = base.split(";")
    hit = [i for i, t in enumerate(toks) if t.startswith(key + "=")]
    if len(hit) != 1:
        sys.exit(f"base {base!r}: token {key}= found {len(hit)} times")
    toks[hit[0]] = f"{key}={val}"
    return ";".join(toks)


def main():
    out = sys.argv[1].rstrip("/")
    os.makedirs(out, exist_ok=True)
    centres = []
    for spec in sys.argv[2:]:
        name, rest = spec.split("=", 1)
        path, cid = rest.rsplit(":", 1)
        centres.append((name, read_base(path, int(cid)), f"{path}:{cid}"))
    label, prof, levels = [], [], []
    seen = {}
    centre_bases = set()
    for k, (name, base, src) in enumerate(centres):
        cid0 = 1000 * (k + 1)
        label.append((cid0, f"label:{name}", base))
        prof.append((cid0, f"prof:{name}", base))
        seen[base] = cid0
        centre_bases.add(base)
        levels.append((name, "centre", "-", cid0, src))
        for slot, (ax, key, vals) in enumerate(AXES):
            for j, v in enumerate(vals):
                b = set_token(base, key, v)
                if b in seen:
                    levels.append((name, ax, v, seen[b], "same base as cell %d" % seen[b]))
                    continue
                cid = cid0 + 10 * (slot + 1) + j + 1
                seen[b] = cid
                prof.append((cid, f"prof:{name}:{ax}", b))
                levels.append((name, ax, v, cid, ""))
    for fn, rows in (("cells-label.tsv", label), ("cells-prof.tsv", prof)):
        with open(f"{out}/{fn}", "w", encoding="utf-8", newline="") as f:
            f.write("cell\tgroup\tbase\n")
            for cid, g, b in rows:
                f.write(f"{cid}\t{g}\t{b}\n")
    with open(f"{out}/levels.tsv", "w", encoding="utf-8", newline="") as f:
        f.write("centre\taxis\tlevel\tcell\tnote\n")
        for r in levels:
            f.write("\t".join(str(x) for x in r) + "\n")
    new = [b for _, _, b in prof if b not in centre_bases]
    with open(f"{out}/trials.txt", "w", encoding="utf-8", newline="") as f:
        f.write(f"profile rows {len(prof)}; distinct base strings {len({b for _, _, b in prof})}; new against the three centres {len(new)}; label rows {len(label)}\n")
    print(open(f"{out}/trials.txt", encoding="utf-8").read().strip())


main()
