# Glue: one set of the site's version 4 (grid 0, x1; `0-f10h` the half taken, `0-f10t` a third, `0-f10n` none) joined with
# its lots file as one flat table for `second site`. It counts nothing. `site.py <set> <out.tsv>`
import csv
import json
import sys

S = "/data/tk1125/assembly/site/4/"
lots = {(r["coin"], int(r["sd"]), int(r["t_in_ms"])): r for r in csv.DictReader(open(S + "lots.tsv"), delimiter="\t")}
rows = json.load(open(f"/data/pages/ml/data/runs/wk-v4/sets/{sys.argv[1]}.json"))["rows"]
w = open(sys.argv[2], "w")
print(*"coin sd fill size usd out_px out take_ms take_usd stop kind arr ord stop_px planned rejected".split(), sep="\t", file=w)
for r in rows:
    sd = 1 if r[2] else -1
    l = lots.get((r[0], sd, r[1]))
    if l is None:
        sys.exit(f"no lot for {r[0]} {sd} {r[1]}")
    t = r[11] or [0, 0, 0, 0]
    print(r[0], sd, r[1], r[3], r[4], r[5], r[10], t[0], t[2], r[12], r[13], l["t_arrive_ms"], l["order_px"], l["stop_px"],
          l["planned_usd"], l["rejected"], sep="\t", file=w)
