#!/usr/bin/env python3
"""Glue: TK-1125 new-day chain, the daily open / high / low / close of every contract named in the lists, 1 October 2026 to `last`
(Binance fapi 1d klines; `last` is yesterday UTC at the latest) -> `daily.tsv`. Computes nothing. usage: daily.py <names file>... <out.tsv> <last>"""
import datetime
import json
import sys
import time
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor

DAY = 86_400_000
FROM = 20727 * DAY  # 1.10.2026 00:00 UTC


def span(last):
    """(last millisecond of `last`, the klines asked at once): every day from 1 October. The exchange cuts an answer at
    `limit` without a word, so the limit is the number of days, not a constant (99 held until 7.01.2027 only)."""
    days = (datetime.date.fromisoformat(last) - datetime.date(1970, 1, 1)).days + 1 - FROM // DAY
    assert 0 < days <= 1500, f"{days} days: one request holds 1500"
    return FROM + days * DAY - 1, days


def one(sym):
    q = urllib.parse.urlencode({"symbol": sym, "interval": "1d", "startTime": FROM, "endTime": TO, "limit": LIMIT})
    for left in range(5, -1, -1):
        try:
            with urllib.request.urlopen("https://fapi.binance.com/fapi/v1/klines?" + q, timeout=30) as r:
                return [(sym, k[0] // DAY, k[1], k[2], k[3], k[4]) for k in json.load(r)]
        except Exception as e:  # noqa: BLE001
            if not left:
                print(f"no klines: {sym}: {e}", file=sys.stderr)
                return []
            time.sleep(3)


def main(argv):
    global TO, LIMIT
    *lists, out, last = argv
    TO, LIMIT = span(last)
    assert TO < int(time.time() * 1000) // DAY * DAY, "no day after yesterday UTC (В-400)"
    names = sorted({s for p in lists for s in open(p, encoding="utf-8").read().split()})
    with ThreadPoolExecutor(4) as pool:
        rows = [r for got in pool.map(one, names) for r in got]
    with open(out, "w", encoding="utf-8") as f:
        f.write("sym\tday\topen\thigh\tlow\tclose\n")
        for r in sorted(rows):
            f.write("\t".join(map(str, r)) + "\n")
    print(f"names {len(names)}, with klines {len({r[0] for r in rows})}, rows {len(rows)}")


if __name__ == "__main__":
    main(sys.argv[1:])
