#!/usr/bin/env python3
# Glue: TK-1125 PS-1532: Binance's public one-minute mark-price candles for the coin-days of the blows of `wide.tsv` of MIN % and more (the blow's
# minute and the one before it), one csv a coin-day. usage: python3 -I mark_fetch.py <wide.tsv> <out dir> [MIN]. Computes nothing.
import csv, datetime as dt, io, os, sys, urllib.error, urllib.parse, urllib.request, zipfile

src, out = sys.argv[1], sys.argv[2]
low = float(sys.argv[3]) if len(sys.argv) > 3 else 8.0
os.makedirs(out, exist_ok=True)
need = set()
for r in csv.DictReader(open(src), delimiter="\t"):
    if r["sym"] != "LYNUSDT" and float(r["size_pct"]) >= low:
        for t in (int(r["t_blow"]) - 60_000, int(r["t_blow"])):
            need.add((r["sym"], (dt.date(1970, 1, 1) + dt.timedelta(days=t // 86_400_000)).isoformat()))
got, miss = 0, []
for sym, day in sorted(need):
    name = f"{sym}-1m-{day}"
    q = urllib.parse.quote(sym)
    url = f"https://data.binance.vision/data/futures/um/daily/markPriceKlines/{q}/1m/{q}{name[len(sym):]}.zip"
    try:
        with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "research-client"}), timeout=60) as h:
            body = zipfile.ZipFile(io.BytesIO(h.read())).read(f"{name}.csv")
    except (urllib.error.URLError, KeyError, zipfile.BadZipFile) as e:
        miss.append(f"{name}: {e}")
        continue
    with open(os.path.join(out, f"{name}.csv"), "wb") as f:
        f.write(body)
    got += 1
print(f"coin-days {len(need)}, fetched {got}, missed {len(miss)}")
print("\n".join(miss[:30]))
