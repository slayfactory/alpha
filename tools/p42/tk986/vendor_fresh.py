#!/usr/bin/env python3
"""TK-985 audit: vendor freshness + continuity (CryptoHFTData status API, binance_futures, object counts per hour and data type).

  python3 vendor_fresh.py <start YYYY-MM-DD> <out.csv>      (srv; no key needed; one GET per hour)

Same call as tools/p42/tk931/coverage.py (as_of = hour + 1:30, lookback 1 h -> prefix = the hour). Hours up to now are queried.
Out: CSV hour, trades, orderbook, ticker, mark_price, open_interest, liquidations (object counts; 0 = no object; '' = type not listed).
"""
import csv, datetime as dt, json, sys, time, urllib.request
from concurrent.futures import ThreadPoolExecutor

start = dt.datetime.fromisoformat(sys.argv[1])
out = sys.argv[2]
now = dt.datetime.utcnow()
TYPES = ["trades", "orderbook", "ticker", "mark_price", "open_interest", "liquidations"]
hours, h = [], start
while h + dt.timedelta(hours=1) <= now:
    hours.append(h)
    h += dt.timedelta(hours=1)


def one(h):
    a = h + dt.timedelta(hours=1, minutes=30)
    url = f"https://api.cryptohftdata.com/v1/status?as_of={a:%Y-%m-%dT%H:%M:00Z}&lookback_hours=1"
    for k in range(6):
        try:
            d = json.load(urllib.request.urlopen(url, timeout=60))
            assert d["target"]["prefix"] == f"{h:%Y-%m-%d/%H}", d["target"]
            c = {t["key"]: t["objects"] for e in d["exchanges"] if e["exchange"] == "binance_futures" for t in e["data_types"]}
            return h, [c.get(t, "") for t in TYPES]
        except Exception:  # noqa
            time.sleep(2 * (k + 1))
    return h, ["ERR"] * len(TYPES)


with open(out, "w", newline="") as f, ThreadPoolExecutor(8) as ex:
    w = csv.writer(f)
    w.writerow(["hour"] + TYPES)
    for h, r in ex.map(one, hours):
        w.writerow([f"{h:%Y-%m-%d %H}"] + r)
print("DONE", len(hours))
