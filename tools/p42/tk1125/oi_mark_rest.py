"""TK-1125, PS-1511 B: the 1-minute mark price of the coin-days the daily files lack (the exchange's public REST), in the files' layout.

Stdin: lines `404 <dir>/<COIN>-<day>.zip` of the fetch. A day after 18.12.2026 is never asked.
"""

import datetime as dt
import json
import sys
import urllib.parse
import urllib.request
import zipfile

for line in sys.stdin:
    path = line.split(" ", 1)[1].strip()
    stem = path.rsplit("/", 1)[1][:-4]
    coin, day = stem[:-11], stem[-10:]
    start = dt.datetime.fromisoformat(day).replace(tzinfo=dt.timezone.utc)
    if start > dt.datetime(2026, 12, 18, tzinfo=dt.timezone.utc):
        continue
    query = urllib.parse.urlencode(
        {"symbol": coin, "interval": "1m", "startTime": int(start.timestamp()) * 1000,
         "endTime": int(start.timestamp() + 86400) * 1000 - 1, "limit": 1440}
    )
    with urllib.request.urlopen(f"https://fapi.binance.com/fapi/v1/markPriceKlines?{query}", timeout=30) as r:
        rows = json.load(r)
    if rows:
        text = "open_time,open\n" + "".join(f"{x[0]},{x[1]}\n" for x in rows)
        with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
            z.writestr(f"{coin}-1m-{day}.csv", text)
    print(f"rest {stem}: {len(rows)} minutes")
