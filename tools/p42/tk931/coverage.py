"""TK-931 step 1: object counts per hour for binance_futures (CHD status API, as_of = hour+1:30 -> prefix = hour).
Out: CSV hour, trades, orderbook, ticker, mark_price, open_interest, liquidations."""
import csv, datetime as dt, json, sys, time, urllib.request
from concurrent.futures import ThreadPoolExecutor

out = sys.argv[1]
start, end = dt.datetime(2025, 6, 27), dt.datetime(2026, 12, 7)
hours = []
h = start
while h < end:
    hours.append(h); h += dt.timedelta(hours=1)
TYPES = ["trades", "orderbook", "ticker", "mark_price", "open_interest", "liquidations"]


def one(h):
    a = h + dt.timedelta(hours=1, minutes=30)
    url = f"https://api.cryptohftdata.com/v1/status?as_of={a:%Y-%m-%dT%H:%M:00Z}&lookback_hours=1"
    for k in range(6):
        try:
            d = json.load(urllib.request.urlopen(url, timeout=60))
            assert d["target"]["prefix"] == f"{h:%Y-%m-%d/%H}", d["target"]
            c = {t["key"]: t["objects"] for e in d["exchanges"] if e["exchange"] == "binance_futures" for t in e["data_types"]}
            return h, [c.get(t, "") for t in TYPES]
        except Exception as e:  # noqa
            err = repr(e); time.sleep(2 * (k + 1))
    return h, ["ERR"] * len(TYPES)


with open(out, "w", newline="") as f, ThreadPoolExecutor(24) as ex:
    w = csv.writer(f); w.writerow(["hour"] + TYPES)
    for h, r in ex.map(one, hours):
        w.writerow([f"{h:%Y-%m-%d %H}"] + r)
print("DONE")
