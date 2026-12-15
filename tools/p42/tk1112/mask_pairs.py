#!/usr/bin/env python3
"""TK-1112 part B (F3): in ONE masked run, an entry config the engine built with a filter (its own ftab reader) against the `from=` entry that puts the same filter on the unfiltered config.

usage: mask_pairs.py <run dir> <entries file> <twin=derived>...
The variant id of the run is `e * N * P + k * P + rest` (k = the line of the entry config in the file, P the portfolio variants of one config). Per pair: the boxes of the twin and of the derived
entry (id without k, 112-byte dump record without the id) and the CELLS by outcome (the records without id and cell count, the cell counts added): the boxes are the same when both lists hold the same
rows (`fu = 1`: the dropped rows are in both), the cells are the same whenever the walks give the same results — a `fu = 0` twin holds no dropped rows, the derived entry holds them (they pass the
book's checks and record margins, then are left out), so its boxes may be narrower while every cell gives the same.
"""
import glob, json, os, sys
from collections import Counter

REC = 112


def recs(d):
    out = []
    for f in sorted(glob.glob(os.path.join(d, "dump", "dump-*.bin"))):
        b = open(f, "rb").read()
        assert len(b) % REC == 0, f
        out += [b[i:i + REC] for i in range(0, len(b), REC)]
    return out


def main():
    run, ent, pairs = sys.argv[1], sys.argv[2], sys.argv[3:]
    ids = [l.split()[0] for l in open(ent) if l.strip() and not l.lstrip().startswith("#")]
    n = len(ids)
    js = json.load(open(os.path.join(run, "run.json")))
    e_count = round(js["exit_configs_per_s"] * js["wall_s"])
    p = (js["variants"] + js["invalid_variants"]) // e_count // n
    boxes = {i: {} for i in ids}
    cells = {i: Counter() for i in ids}
    for r in recs(run):
        rid = int.from_bytes(r[:8], "little")
        k = (rid // p) % n
        e, rest = rid // (n * p), rid % p
        boxes[ids[k]][(e, rest)] = r[8:]
        cells[ids[k]][r[16:]] += int.from_bytes(r[8:16], "little")
    print(f"mask_pairs: N={n} P={p} exit configs={e_count}; boxes per entry: " + ", ".join(f"{i} {len(boxes[i])}" for i in ids))
    rc = 0
    for pr in pairs:
        neg = pr.startswith("!")  # a negative control: the pair must differ
        a, b = pr.lstrip("!").split("=")
        same_boxes = boxes[a] == boxes[b]
        same_cells = cells[a] == cells[b] and sum(cells[a].values()) > 0
        print(f"mask_pairs: {a} (engine reader) vs {b} (from= line){' [negative control, must differ]' if neg else ''}: boxes {len(boxes[a])} vs {len(boxes[b])} {'EQUAL' if same_boxes else 'different'}; "
              f"cells {sum(cells[a].values())} in {len(cells[a])} outcomes vs {sum(cells[b].values())} in {len(cells[b])}: {'EQUAL' if same_cells else 'DIFFERENT'}")
        if same_cells == neg:
            rc = 1
    return rc


if __name__ == "__main__":
    sys.exit(main())
