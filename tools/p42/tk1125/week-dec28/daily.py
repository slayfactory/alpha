#!/usr/bin/env python3
"""Glue: TK-1125 26 - 28.12, the daily open / high / low / close of every contract of the store, 1 October - 28 December 2026
(Binance fapi 1d klines; no later day asked) -> `daily.tsv`. Computes nothing. usage: daily.py <names file> <out.tsv>"""
import json
import sys
import time
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor

DAY = 86_400_000
FROM, TO = 20727 * DAY, 20816 * DAY - 1  # 1.10.2026 00:00 .. 28.12.2026 23:59:59.999 UTC


def one(sym):
    q = urllib.parse.urlencode({"symbol": sym, "interval": "1d", "startTime": FROM, "endTime": TO, "limit": 99})
    for left in range(5, -1, -1):
        try:
            with urllib.request.urlopen("https://fapi.binance.com/fapi/v1/klines?" + q, timeout=30) as r:
                return [(sym, k[0] // DAY, k[1], k[2], k[3], k[4]) for k in json.load(r)]
        except Exception as e:  # noqa: BLE001
            if not left:
                print(f"no klines: {sym}: {e}", file=sys.stderr)
                return []
            time.sleep(3)


names = [s for s in open(sys.argv[1], encoding="utf-8").read().split() if s]
with ThreadPoolExecutor(4) as pool:
    rows = [r for got in pool.map(one, names) for r in got]
with open(sys.argv[2], "w", encoding="utf-8") as f:
    f.write("sym\tday\topen\thigh\tlow\tclose\n")
    for r in sorted(rows):
        f.write("\t".join(map(str, r)) + "\n")
print(f"names {len(names)}, with klines {len({r[0] for r in rows})}, rows {len(rows)}")
