#!/usr/bin/env python3
"""TK-1114 part S: two stake weight columns for the check, made from the exported `pre_atr1m_bps` of each window (engine ftab files from `xcols --ftab-cols pre_atr1m_bps`).

usage: wt_make.py <dir with ftab-<window>.csv> <out dir>   -> <out>/wts-<window>.csv = sym,sig_ms,wt_ia,wt_hs
  wt_ia  the inverse-volatility stake: min(1, 20 / atr_bps) to three decimals (nan where the atr is unknown: weight 0)
  wt_hs  a stake from a hash of the signal key: 0.25 / 0.5 / 0.75 / 1 / 0.125 / 0 (a trade at weight 0: its place is taken, its money is 0, its class stays)
Both are known at the signal (a feature of the minute before it, a hash of its key) and in [0, 1]: what the importer takes as a stake weight."""
import csv, glob, os, sys, zlib

HS = ["0.25", "0.5", "0.75", "1", "0.125", "0"]


def main():
    src, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    n = 0
    for f in sorted(glob.glob(os.path.join(src, "ftab-*.csv"))):
        w = os.path.basename(f)[5:-4]
        with open(f, newline="") as fh, open(os.path.join(out, f"wts-{w}.csv"), "w") as g:
            r = csv.reader(fh)
            head = next(r)
            ai = head.index("pre_atr1m_bps")
            g.write("sym,sig_ms,wt_ia,wt_hs\n")
            for row in r:
                try:
                    a = float(row[ai])
                except ValueError:
                    a = float("nan")
                ia = "nan" if (a != a or a <= 0) else f"{min(1.0, 20.0 / a):.3f}"
                hs = HS[zlib.crc32(f"{row[0]},{row[1]}".encode()) % 6]
                g.write(f"{row[0]},{row[1]},{ia},{hs}\n")
                n += 1
    print(f"wt_make: {n} rows")


main()
