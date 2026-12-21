#!/usr/bin/env python3
"""TK-1125 retune run M-MACD, the cost pass (Chronicle PS-1446 (f)). GLUE ONLY (В-339): clones rows of the main passes; no number is computed here.

  python3 cost_cells.py <root> <mm-cost-pick.tsv> [mt ticks, default 1,2,4]

`mm-cost-pick.tsv` (written by `retune ladder-mm-tables`): per combo the top cell, R1 and R2 (columns combo, X, tag, host, chunk, id). For each phase (0 / 250 / 500 / 750 ms) the row (chunk, id) of
`<root>/M<chunk>-p<phase>/cells.tsv` is cloned once per `mt` value with `;mt=<k>` added to its `base` and `canon` strings (before the `;mo=` phase suffix when there is one) and a new cell id.
Output: `<root>/C-p<phase>/cells.tsv` and `cellmap.tsv` (id, src chunk, src id, host, combo, X, tag, mt). The pass ids are `C-p0` ... `C-p750`."""
import csv
import os
import sys

PHASES = [0, 250, 500, 750]


def with_mt(s, k):
    i = s.rfind(";mo=")
    return (s[:i] + ";mt=%s" % k + s[i:]) if i >= 0 else s + ";mt=%s" % k


def main():
    root, pick = sys.argv[1], sys.argv[2]
    mts = sys.argv[3].split(",") if len(sys.argv) > 3 else ["1", "2", "4"]
    picks = list(csv.DictReader(open(pick), delimiter="\t"))
    seen, uniq = set(), []
    for p in picks:  # one row of a (chunk, id) once, even when R1 / R2 repeat in two combos' lists
        key = (p["combo"], p["X"], p["tag"], p["chunk"], p["id"])
        if key not in seen:
            seen.add(key)
            uniq.append(p)
    for ph in PHASES:
        cache = {}
        out_rows, cmap = [], []
        header = None
        for p in uniq:
            ch = p["chunk"]
            if ch not in cache:
                with open(os.path.join(root, "M%s-p%d" % (ch, ph), "cells.tsv")) as f:
                    rd = list(csv.reader(f, delimiter="\t"))
                header = rd[0]
                cache[ch] = {r[0]: r for r in rd[1:]}
            src = cache[ch][p["id"]]
            ib, ic = header.index("base"), header.index("canon")
            for k in mts:
                r = list(src)
                r[ib], r[ic] = with_mt(r[ib], k), with_mt(r[ic], k)
                r[0] = str(len(out_rows))
                out_rows.append(r)
                cmap.append([r[0], ch, p["id"], p["host"], p["combo"], p["X"], p["tag"], k])
        d = os.path.join(root, "C-p%d" % ph)
        os.makedirs(d, exist_ok=True)
        with open(os.path.join(d, "cells.tsv"), "w", newline="") as f:
            w = csv.writer(f, delimiter="\t", lineterminator="\n")
            w.writerow(header)
            w.writerows(out_rows)
        with open(os.path.join(d, "cellmap.tsv"), "w", newline="") as f:
            w = csv.writer(f, delimiter="\t", lineterminator="\n")
            w.writerow(["id", "src_chunk", "src_id", "host", "combo", "X", "tag", "mt"])
            w.writerows(cmap)
    print("cost pass: %d rows a phase, passes C-p0 ... C-p750 under %s" % (len(out_rows), root))


if __name__ == "__main__":
    main()
