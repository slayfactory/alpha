#!/usr/bin/env python3
"""TK-1125, В-378: the recorder's and the probe's coins (run on srv: `ssh ... python3 -I - <K> < make_pool.py > pool.json`).
The coins whose median price step is under 0.01 %, and the K coins with the most sticks of 2.5 % (`marks25.tsv`), live perpetuals only; BTCUSDT as the reference."""
import collections, csv, json, statistics, sys, urllib.request

k = int(sys.argv[1])
steps = collections.defaultdict(list)
with open("/data/tk1125/who-blow/marks25.tsv", encoding="utf-8") as f:
    for r in csv.DictReader(f, delimiter="\t"):
        steps[r["coin"]].append(float(r["step_pct"]))
info = json.load(urllib.request.urlopen("https://fapi.binance.com/fapi/v1/exchangeInfo"))
live = {s["symbol"] for s in info["symbols"] if s["status"] == "TRADING" and s["contractType"] == "PERPETUAL"}
fine = {c for c, v in steps.items() if statistics.median(v) < 0.01}
top = sorted(steps, key=lambda c: (-len(steps[c]), c))[:k]
pool = sorted(((fine | set(top)) & live) | {"BTCUSDT"}, key=lambda c: (-len(steps.get(c, [])), c))
json.dump({"pool": pool}, sys.stdout, ensure_ascii=False)
