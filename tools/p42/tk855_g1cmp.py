#!/usr/bin/env python3
"""TK-855 gate G1: the engine on day D cut at C vs the whole-day (archive) run.

  python3 tk855_g1cmp.py <archive short-trades.csv> <cut short-trades.csv> <cut, ms from T0> <label>

PASS when (1) the cut run's non-forced rows are byte-equal, in order, to the archive rows closed before the cut (exit_ms < C), and (2) its
forced rows (`kind = forced`, the open position at the data end) are the archive trades spanning the cut (entry_ms < C ≤ exit_ms), same coin,
level, signal and entry minute and lot-1 price. Prints one line.
"""
import sys


def rows(p):
    ls = open(p).read().splitlines()
    h = ls[0].split(",")
    return h, [(x, dict(zip(h, x.split(",")))) for x in ls[1:]]


def main(a, b, c, label):
    c = int(c)
    _, ar = rows(a)
    _, br = rows(b)
    closed = [x for x, r in ar if int(r["exit_ms"]) < c]
    span = sorted((r["sym"], r["level"], r["sig_min"], r["entry_min"], r["entry_px_e8"]) for _, r in ar if int(r["entry_ms"]) < c <= int(r["exit_ms"]))
    got = [x for x, r in br if r["kind"] != "forced"]
    forced = sorted((r["sym"], r["level"], r["sig_min"], r["entry_min"], r["entry_px_e8"]) for _, r in br if r["kind"] == "forced")
    ok1, ok2 = got == closed, forced == span
    print(f"{label} {'PASS' if ok1 and ok2 else 'FAIL'} closed {len(got)}/{len(closed)}{'' if ok1 else ' DIFF'} forced {len(forced)}/{len(span)}"
          f"{'' if ok2 else ' DIFF ' + str(sorted(set(forced) ^ set(span)))}")
    if not ok1:
        for x in sorted(set(got) ^ set(closed))[:6]:
            print("  ", "cut" if x in got else "arch", x)


if __name__ == "__main__":
    main(*sys.argv[1:])
