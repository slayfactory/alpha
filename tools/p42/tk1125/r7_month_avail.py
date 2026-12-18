#!/usr/bin/env python3
"""TK-1125 R7: data availability of the two candidate second months, per coin of the base month (glue only: counts files, computes nothing).

Rule (written before any outcome of either month was opened; `kb/task/TK-1125/r7-month-choice.md`): first choice 14.11-13.12.2026; if the srv data for it are incomplete, 14.09-13.10.2026.
A coin is COMPLETE in a month when the tick store holds a non-empty day file for every one of the month's 30 UTC dates AND the minute store holds a non-empty candle day for every date of the month plus the day before (the NATR look-back).
The base-month coins = the `sym` column of the base month's context (`/data/tk1125/wick-entries/ctx/windows.tsv`, 71 coins).

  PYTHONPATH=/data/tk1125/code-wickentry /data/tk592/venv/bin/python r7_month_avail.py <windows.tsv> [tick store] [minute store dir]   (srv; writes the table to stdout)
"""
import datetime as dt
import os
import sys

EPOCH = dt.date(1970, 1, 1)
MONTHS = [("A 14.11-13.12.2026", dt.date(2026, 11, 14), dt.date(2026, 12, 13)),
          ("B 14.09-13.10.2026", dt.date(2026, 9, 14), dt.date(2026, 10, 13))]


def dates(a, b):
    return [a + dt.timedelta(days=i) for i in range((b - a).days + 1)]


def minute_days(path):
    """the set of epoch days with a non-empty candle chunk in a .m42 file (`bars42.read_store` as the NATR code reads it)"""
    from bars42 import read_store
    _, days, _ = read_store(path)
    return {int(d) for d, _off, ln in days if ln > 0}


def main():
    wtsv = sys.argv[1]
    root = sys.argv[2] if len(sys.argv) > 2 else "/data/p42-tk599/tick-store"
    m42 = sys.argv[3] if len(sys.argv) > 3 else "/data/bars/m42"
    coins = sorted({ln.split("\t")[1] for ln in open(wtsv, encoding="utf-8").read().splitlines()[1:] if ln})
    print(f"base-month coins: {len(coins)}")
    mins = {}
    for c in coins:
        p = f"{m42}/{c}.m42"
        mins[c] = minute_days(p) if os.path.exists(p) else set()
    for name, a, b in MONTHS:
        ds = dates(a, b)
        full = 0
        bad = []
        for c in coins:
            tk = sum(1 for d in ds if os.path.exists(f"{root}/{c}/{c}-{d.isoformat()}.tk") and os.path.getsize(f"{root}/{c}/{c}-{d.isoformat()}.tk") > 0)
            md = sum(1 for d in [a - dt.timedelta(days=1)] + ds if (d - EPOCH).days in mins[c])
            if tk == len(ds) and md == len(ds) + 1:
                full += 1
            else:
                bad.append(f"{c} tick {tk}/{len(ds)} minute {md}/{len(ds) + 1}")
        print(f"month {name}: {len(ds)} dates, coins complete {full} of {len(coins)}, incomplete {len(bad)}")
        for x in bad:
            print("  incomplete:", x)


if __name__ == "__main__":
    main()
