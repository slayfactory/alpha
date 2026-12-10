#!/usr/bin/env python3
"""TK-986: bytes and object counts of the vendor (CryptoHFTData S3) per data type for sampled hours = the transfer / storage budget of an ordered event stream.

  python3 vendor_sizes.py <out csv> <hour> [<hour> ...]        hour = 'YYYY-MM-DD HH' (UTC); srv venv /data/tk931/venv; key from env (never printed)

One LIST per hour (no download). Per hour and type (suffix of the object name; dated contracts and PERP files folded into the type): objects, total bytes, bytes of USDT-quoted perpetual
objects only (symbol ends with USDT and no '_<digits>' contract suffix) = the coins of our universe.
"""
import csv
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import chd  # noqa: E402

TYP = re.compile(r"^(?P<sym>[A-Z0-9]+?)_(?P<typ>aggTrades|trades|orderbook|ticker|mark_price|open_interest|liquidations|kline)\.parquet(\.zst)?$")


def main():
    out = sys.argv[1]
    w = csv.writer(open(out, "w", newline=""))
    w.writerow(["hour", "type", "objects", "bytes", "usdt_objects", "usdt_bytes"])
    for h in sys.argv[2:]:
        keys = chd.list_hour(f"binance_futures/{h[:10]}/{h[11:13]}/")
        agg = {}
        for k, sz in keys.items():
            m = TYP.match(k.rsplit("/", 1)[-1])
            if not m:
                continue
            a = agg.setdefault(m["typ"], [0, 0, 0, 0])
            a[0] += 1
            a[1] += sz
            if m["sym"].endswith("USDT"):
                a[2] += 1
                a[3] += sz
        for t, a in sorted(agg.items()):
            w.writerow([h, t] + a)
        print(h, {t: (a[0], round(a[1] / 1e6, 1)) for t, a in sorted(agg.items())}, flush=True)


if __name__ == "__main__":
    main()
