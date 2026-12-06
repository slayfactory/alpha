#!/usr/bin/env python3
"""TK-925 (PS-1198 #6): the CSV candidate table of a 2025 window for the N1 + fu cells on the current bases.

  python3 mkftab.py <TK-904 ftab_<w>.csv> <out.csv>

Columns (1 = skip, 0 = keep, empty = undefined → the engine lets the candidate pass):
  s0004 night 00:00–03:59 GMT+4 (= src/breakout/ftab.rs night_s0004; sig_ms is counted from a UTC-midnight T0)
  h3n   s0004 OR h3 (= ftab.rs hot_or_night)            → gate: c5n_t byte-equal to the @hot c5n
  q1n   s0004 OR q1 (TK-867 C1: NATR30 ≤ 3 % and coin_240 / NATR30 > −0,417)
  q1hn  h3n OR q1
"""
import csv
import sys

DAY, H = 86_400_000, 3_600_000


def v(x):
    return None if x in ("", "nan", None) else float(x)


def orv(*xs):
    if any(x is not None and x >= 0.5 for x in xs):
        return 1.0
    return 0.0 if all(x is not None for x in xs) else None


def main(src, out):
    n = 0
    with open(out, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["sym", "sig_ms", "s0004", "h3n", "q1n", "q1hn"])
        for r in csv.DictReader(open(src)):
            ms = int(r["sig_ms"])
            s = 1.0 if ((ms % DAY) + 4 * H) % DAY // H < 4 else 0.0
            h3 = v(r["h3"])
            h3n = 1.0 if s >= 0.5 else h3
            q1 = v(r["q1"])
            vals = [s, h3n, orv(s, q1), orv(h3n, q1)]
            w.writerow([r["sym"], r["sig_ms"]] + ["" if x is None else str(int(x)) for x in vals])
            n += 1
    print(f"{out}: {n} candidates")


if __name__ == "__main__":
    main(*sys.argv[1:3])
