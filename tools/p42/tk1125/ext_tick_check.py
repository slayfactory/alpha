#!/usr/bin/env python3
"""TK-1125 data to 19.12 (glue; srv): format check of NEW tick-store days — decode a day with the independent Python reader (tools/p42/tk864/tape.py, numba)
and compare with the numbers taken from the source zip BEFORE the pack (the pack stubs the zip to 0 B): rows, first / last price, first / last time, sum of quantity.

  ext_tick_check.py <src-counts.txt> <day YYYY-MM-DD>        lines `SRC <SYM> rows N first_px P last_px P first_t T last_t T sumqty Q`
Exit 1 on any difference."""
import datetime as dt
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tape  # noqa: E402  (tools/p42/tk864/tape.py copied next to this file on srv)


def main():
    day = sys.argv[2]
    d = (dt.date.fromisoformat(day) - dt.date(1970, 1, 1)).days
    bad = 0
    for line in open(sys.argv[1]):
        f = line.split()
        if not f or f[0] != "SRC":
            continue
        sym = f[1]
        v = dict(zip(f[2::2], f[3::2]))
        r = tape.read_day(sym, d)
        if r is None:
            print("FAIL %s %s: not decodable" % (sym, day))
            bad += 1
            continue
        t, p, q, _ = r
        got = dict(rows=len(t), first_px=int(round(float(v["first_px"]) * 1e8)), last_px=int(round(float(v["last_px"]) * 1e8)))
        ok = (len(t) == int(v["rows"]) and int(p[0]) == got["first_px"] and int(p[-1]) == got["last_px"]
              and int(t[0]) == int(v["first_t"]) and int(t[-1]) == int(v["last_t"]) and abs(float(q.sum()) - float(v["sumqty"])) <= 1e-9 * max(1.0, float(v["sumqty"])))
        print("%s %s %s: rows %d / %s, first_px %d / %d, last_px %d / %d, first_t %d / %s, last_t %d / %s, sumqty %.8f / %s" % (
            "OK  " if ok else "FAIL", sym, day, len(t), v["rows"], p[0], got["first_px"], p[-1], got["last_px"], t[0], v["first_t"], t[-1], v["last_t"], q.sum(), v["sumqty"]))
        bad += not ok
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
