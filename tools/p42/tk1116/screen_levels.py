#!/usr/bin/env python3
"""TK-1116: the list of level sets for ONE screen pass (`screen_pass.py`): a levels file for `breakout grid` + `items.tsv` (id, item, role).

  screen_levels.py <out dir> [--no-k0n] [--no-grid] [--values <values.tsv>]

Block `grid480` — the 480 level sets of TK-790 (384: tf 30 / 60 / 120 / 240 × k 1–3 × d 0.3 / 0.5 / 0.8 / 1.2 × n_bounce 2 / 3 (`lz=0`) × tau 0.1 / 0.15 / 0.2 / 0.3) and TK-792 (96: tf 15),
read from `/data/p42-tk790/levels384.txt` and `levels-tf15.txt` (srv), each with the K0N filter keys of today's base (`nc24=190000 s=2.5 fa=s0004 fo=hi fv=0.5 fu=1`; `--no-k0n` drops them).
Role `base` = the K0N level line (tf 30, k 2, d 0.8, n_bounce 2, tau 0.2); the rest `value`.
`--values` adds the key-value items (tab-separated `id <TAB> level + filter keys <TAB> item <TAB> role`, role base / value / old / old_no — `old`: the value the old record itself named,
`old_no`: a value the old record rejected): the 76 key values + the level-set part of the 398 come from the count by key (another task of TK-1116; not in this file).
`--no-grid` leaves the 480 out (the lists of the evar / long invocations of the full pass: only the lines of `--values`).
`values-gate.tsv` beside this script is a placeholder with the three gate key families that are not in the 480 (no filter, `fu = 0`, the fresh-level pair).
"""
import os
import sys

K0N = "nc24=190000 s=2.5 fa=s0004 fo=hi fv=0.5 fu=1"
SRC = "/data/p42-tk790"
BASE_KEYS = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2"


def main(a):
    if not a:
        print(__doc__)
        return 2
    out = a[0]
    k0n = "--no-k0n" not in a
    values = a[a.index("--values") + 1] if "--values" in a else None
    os.makedirs(out, exist_ok=True)
    lines, items = [], []
    for f in (() if "--no-grid" in a else ("levels384.txt", "levels-tf15.txt")):
        for ln in open(f"{SRC}/{f}"):
            p = ln.split()
            if not p:
                continue
            sid, keys = p[0], " ".join(p[1:])
            lines.append(f"{sid} {keys}" + (f" {K0N}" if k0n else ""))
            items.append((sid, "grid480", "base" if keys == BASE_KEYS else "value"))
    if values:
        for ln in open(values):
            if ln.startswith("#") or not ln.strip():
                continue
            sid, keys, item, role = ln.rstrip("\r\n").split("\t")
            lines.append(f"{sid} {keys}")
            items.append((sid, item, role))
    ids = [i[0] for i in items]
    assert len(ids) == len(set(ids)), "duplicate level-set ids"
    open(f"{out}/levels.txt", "w").write("\n".join(lines) + "\n")
    open(f"{out}/items.tsv", "w").write("".join("\t".join(i) + "\n" for i in items))
    print(f"level sets {len(lines)} ({sum(1 for i in items if i[1] == 'grid480')} in grid480) -> {out}/levels.txt, items.tsv")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
