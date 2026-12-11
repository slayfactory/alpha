#!/usr/bin/env python3
"""TK-988: the universe the TK-956 sample was drawn from — active days (quote volume > 0, the `sample.py` definition) per coin inside the test months 2025-09 … 2026-11.
The 2 436 coin-days of the run are a random sample of it (TK-956: one random day per 1/60 of a coin's active days, jobs 1 … 3 000 of a random order), so every
«a month» number of the run is count / sample · universe / 15 (critic review 6, R1).   python universe.py <out.json>   (needs P42=<tools/p42>)"""
import datetime as dt
import glob
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
import bars42  # noqa: E402

STORE = "/data/bars/m42"


def absday(d):
    return (dt.date.fromisoformat(d) - dt.date(1970, 1, 1)).days


def main(out):
    a0, a1 = absday("2025-09-01"), absday("2026-11-30")
    coins = [l.split(",")[0] for l in open("/data/tk956/coins.csv").read().split("\n")[1:] if l]
    res = {}
    for s in coins:
        b, days, _ = bars42.read_store(f"{STORE}/{s}.m42")
        n = 0
        for d, off, ln in days:
            if a0 <= d <= a1:
                x = bars42.decode_day(b[off: off + ln])
                if float(x[4].sum()) > 0:
                    n += 1
        res[s] = n
    json.dump(res, open(out, "w"))
    print(len(res), "coins, active coin-days", sum(res.values()), "max a coin", max(res.values()), "min", min(res.values()))


if __name__ == "__main__":
    main(sys.argv[1])
