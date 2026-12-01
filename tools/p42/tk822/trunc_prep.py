#!/usr/bin/env python3
"""TK-822 T1 (PS-1117): inputs of a window truncated at grid day D (whole UTC days only, the tick store stays read-only).

  trunc_prep.py <win> <T0 yyyy-mm-dd> <D> <dst-root>
Creates <dst>/<win>/klines/<SYM>/<day>.csv (links, days < D) + funding.csv (rows with time < T), <dst>/<win>/aggtrades/<SYM>/*.zip
(links to the same zip targets, days < D). The minute cache is then built by `alpha breakout convert` (run by trunc_run.sh).
"""
import datetime as dt
import os
import sys

SRC = "/data/p42-tk621"


def main():
    win, t0, d, dst = sys.argv[1], dt.date.fromisoformat(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
    cut = t0 + dt.timedelta(days=d)
    cut_ms = int((dt.datetime(cut.year, cut.month, cut.day) - dt.datetime(1970, 1, 1)).total_seconds() * 1000)
    root = f"{dst}/{win}"
    nk = nz = nf = 0
    for sym in sorted(os.listdir(f"{SRC}/{win}/klines")):
        sd = f"{SRC}/{win}/klines/{sym}"
        if not os.path.isdir(sd):
            continue
        od = f"{root}/klines/{sym}"
        os.makedirs(od, exist_ok=True)
        for f in os.listdir(sd):
            if f == "funding.csv":
                with open(f"{sd}/{f}") as fh:
                    rows = fh.read().splitlines()
                keep = [rows[0]] + [r for r in rows[1:] if r and int(r.split(",")[0]) < cut_ms]
                with open(f"{od}/{f}", "w") as fh:
                    fh.write("\n".join(keep) + "\n")
                nf += 1
            elif f.endswith(".csv") and dt.date.fromisoformat(f[:10]) < cut:
                p = f"{od}/{f}"
                if not os.path.lexists(p):
                    os.symlink(os.path.realpath(f"{sd}/{f}"), p)
                nk += 1
    for sym in sorted(os.listdir(f"{SRC}/{win}/aggtrades")):
        sd = f"{SRC}/{win}/aggtrades/{sym}"
        if not os.path.isdir(sd):
            continue
        od = f"{root}/aggtrades/{sym}"
        os.makedirs(od, exist_ok=True)
        for f in os.listdir(sd):
            if f.endswith(".zip") and dt.date.fromisoformat(f[-14:-4]) < cut:
                p = f"{od}/{f}"
                if not os.path.lexists(p):
                    os.symlink(os.path.realpath(f"{sd}/{f}"), p)
                nz += 1
    print(f"{win} cut {cut} ({cut_ms}) klines {nk} zips {nz} funding files {nf}")


if __name__ == "__main__":
    main()
