#!/usr/bin/env python3
"""TK-1116: the same cell through two runs with different axes must give the same record.

  screen_same_cells.py <screen_pass out dir A> <screen_pass out dir B> [more dirs…]

Reads `plan.json` and `screen-cells.tsv` of each dir (via `screen_coverage.load_run`); every (window, level set, five axis values, window variant) cell present in two or more dirs is compared segment by segment
(the n, n target, Σ net, peak, trough, drawdown, Σ net² text of the table, as written). Prints `compared N, differ M` (no value is printed); exit 1 when any differ or nothing was compared.
Used for: the union axes of the full pass against the default axes (the base cell of all 526 sets), and the main against the evar e axis (the base lines).
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import screen_coverage as sc  # noqa: E402


def compare(dirs):
    runs = [sc.load_run([d])[0] for d in dirs]
    n = bad = 0
    first = []
    for i in range(len(runs)):
        for j in range(i + 1, len(runs)):
            for k, cells in runs[i].items():
                other = runs[j].get(k)
                if not other:
                    continue
                for cell, segs in cells.items():
                    if cell in other:
                        n += 1
                        if segs != other[cell]:
                            bad += 1
                            if len(first) < 5:
                                first.append((dirs[i], dirs[j], k, cell))
    return n, bad, first


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    n, bad, first = compare(argv)
    print(f"SAME CELLS: compared {n}, differ {bad}")
    for f in first:
        print("  differs:", f)
    return 1 if bad or not n else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
