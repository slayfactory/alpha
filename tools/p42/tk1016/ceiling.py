#!/usr/bin/env python3
"""TK-1016: how often the portfolio pauses of the engine act in stored runs — the rejections by the coin cooldown `c` / coin pause `m` `mm`, by the common pause `s_glob` `w` `ww`
and by the slots `p`, and the deepest cluster of hard stops inside the common-pause window. Reads `meta.json` and `short-trades.csv` of variant directories; seconds, srv or PC.

  python3 ceiling.py '<glob of variant dirs>' ['<glob>' ...]     one line per glob; stdout

Per glob: dirs, trades (all window days, as the engine counted), hard stops, rejections [consumed, busy, coin_pause (c, m, mm), global_pause (s_glob), cap (p), no_outcome],
and the deepest cluster: the most hard stops (`kind == stop`, by exit time) inside any 10 minutes of one window (the base `w` = 10; the common pause needs `s_glob` = 4).
Rule of the engine (`src/breakout/tick/run.rs`): a stop is dropped from the window when exit >= its time + w, so a cluster = stops with exit - first < w.
"""
import csv
import glob
import json
import os
import sys

REJ = "rej_[consumed,busy,coin_pause,global_pause,cap,no_outcome]"
W_MS = 10 * 60_000  # `w` of the base portfolio


def deepest(path, win=W_MS):
    """(hard stops, the most of them inside any `win` ms) of one short-trades.csv."""
    with open(path, newline="") as f:
        ex = sorted(int(r["exit_ms"]) for r in csv.DictReader(f) if r["kind"] == "stop")
    best, j = 0, 0
    for i, t in enumerate(ex):
        while t - ex[j] >= win:
            j += 1
        best = max(best, i - j + 1)
    return len(ex), best


def count(pattern):
    dirs = sorted(d for d in glob.glob(pattern) if os.path.isfile(f"{d}/meta.json"))
    rej, trades, stops, deep = [0] * 6, 0, 0, 0
    for d in dirs:
        s = json.load(open(f"{d}/meta.json"))["short"]
        rej = [a + b for a, b in zip(rej, s[REJ])]
        trades += s["trades"]
        n, b = deepest(f"{d}/short-trades.csv")
        stops += n
        deep = max(deep, b)
    return len(dirs), trades, stops, rej, deep


def main(patterns):
    for p in patterns:
        n, trades, stops, rej, deep = count(p)
        print(f"{p}\n  dirs {n}  trades {trades}  hard stops {stops}  rej [consumed, busy, coin_pause, global_pause, cap, no_outcome] {rej}  deepest cluster in 10 min {deep}")


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    main(sys.argv[1:])
