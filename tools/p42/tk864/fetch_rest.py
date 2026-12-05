"""TK-864: 1m klines of the days Binance has not yet published as daily zips (04.12-05.12): public REST, same columns as the zips."""
import json, sys, time, urllib.request, csv
sym, start_ms, out = sys.argv[1], int(sys.argv[2]), sys.argv[3]
rows, t = [], start_ms
while True:
    u = f"https://fapi.binance.com/fapi/v1/klines?symbol={sym}&interval=1m&startTime={t}&limit=1500"
    with urllib.request.urlopen(u, timeout=30) as r:
        k = json.load(r)
    if not k:
        break
    rows += k
    t = k[-1][0] + 60_000
    if len(k) < 1500:
        break
    time.sleep(0.3)
# the last row may be the still-open minute: drop it
rows = [r for r in rows if r[6] < int(time.time() * 1000)]
with open(out, "w", newline="") as f:
    w = csv.writer(f)
    w.writerow(["open_time", "open", "high", "low", "close", "volume", "close_time", "quote_volume", "count", "taker_buy_volume", "taker_buy_quote_volume", "ignore"])
    w.writerows(rows)
print(sym, len(rows), rows[0][0], rows[-1][0])
