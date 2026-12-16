#!/usr/bin/env python3
"""TK-1115 part M: the timing table of `bars_proof.sh time` (the log or `results-time.tsv`): per window and variant the median and the runs of the wall, of the load stage and of phase 2.

  python3 bars_report.py <log or tsv> [--all]      rows with quiet=1 and a timed rep (not the warm-up `m-0`); --all keeps the rows of a machine that was not quiet.
Variants: m master binary · c new binary, cache cold (empty directory) · w new binary, cache warm. wall = the whole `breakout tick` call; load = «загружено символов N за X с» (minute bars,
the stage this change touches); phase 2 = «фаза 2: стена» (the table). Medians of the three runs; a spread is the min–max of the runs.
"""
import statistics
import sys


def rows(path, keep_all):
    out = []
    for line in open(path, encoding="utf-8", errors="replace"):
        f = line.rstrip("\n").split("\t")
        if len(f) < 8 or f[0] not in ("n1", "y08", "fwd", "wb") or f[2] in ("wall_s", "FAIL"):
            continue
        tag = f[1]
        if "-" not in tag or tag.endswith("-0"):
            continue
        quiet = f[7] if len(f) > 10 else "1"
        if not keep_all and quiet not in ("1", "-"):
            continue
        try:
            wall, load, p2 = float(f[2]), float(f[3]), float(f[5])
        except ValueError:
            continue
        out.append((f[0], tag.split("-")[0], wall, load, p2, f[6]))
    return out


def main():
    keep_all = "--all" in sys.argv
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    rs = rows(args[0], keep_all)
    print("| window | variant | runs | wall median (runs) | load median (runs) | phase 2 median | tables md5 |")
    print("|---|---|---|---|---|---|---|")
    for w in ("y08", "n1", "wb", "fwd"):
        base = None
        for v in ("m", "c", "w"):
            x = [r for r in rs if r[0] == w and r[1] == v]
            if not x:
                continue
            wall = [r[2] for r in x]
            load = [r[3] for r in x]
            p2 = [r[4] for r in x]
            md5 = sorted({r[5] for r in x})
            if v == "m":
                base = statistics.median(wall)
            d = "" if v == "m" or base is None else f" ({statistics.median(wall) - base:+.1f} s)"
            print(
                f"| {w} | {v} | {len(x)} | {statistics.median(wall):.1f}{d} ({', '.join(f'{a:.1f}' for a in wall)}) | "
                f"{statistics.median(load):.1f} ({', '.join(f'{a:.1f}' for a in load)}) | {statistics.median(p2):.1f} | {','.join(md5)} |"
            )


if __name__ == "__main__":
    main()
