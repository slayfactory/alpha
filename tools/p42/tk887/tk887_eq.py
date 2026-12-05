#!/usr/bin/env python3
"""TK-887 (В-256): the «Эквити» line of one «Сделки» run — data/equity/runs/<tag>.json (the format of eq_runs.py: t = exit ms ascending, d = UTC day of the ENTRY from lo, v = engine $ after fees)
+ `lev` (the page scales v by margin × lev / engine, tk593_template.html runScale) + the entry of runs.json (first = the tab opens on it). Built from the run's own index.json — Σ and n are the trade file's.
  python3 tk887_eq.py <page /data/pages/ml> <tag> "<name>"            (srv only; stdlib)
"""
import datetime as dt
import json
import os
import sys

page, tag, name = sys.argv[1:4]
sub = "trades-" + tag      # TK-891: any run tag with a «Сделки» directory (k0n, c5n)
idx = json.load(open(f"{page}/data/{sub}/index.json", encoding="utf-8"))
c = {k: i for i, k in enumerate(idx["cols"])}
lo, hi = idx["lo"], max(dt.datetime.fromtimestamp(t[c["exit_ms"]] / 1000, dt.timezone.utc).date().isoformat() for t in idx["trades"])
hi = max(hi, idx["hi"], idx.get("live_hi") or idx["hi"])
start = int(dt.datetime.combine(dt.date.fromisoformat(lo), dt.time(), dt.timezone.utc).timestamp() * 1000)
days = (dt.date.fromisoformat(hi) - dt.date.fromisoformat(lo)).days + 1
rows = []
for t in idx["trades"]:
    di = (t[c["entry_ms"]] - start) // 86400000
    assert 0 <= di < days, ("trade outside the window", t[0])
    rows.append((t[c["exit_ms"]], t[c["entry_ms"]], int(di), round(t[c["pnl"]], 6), int(t[c["kind"]] == "stop")))
rows.sort()
out = dict(tag=tag, lo=lo, hi=hi, start_ms=start, days=days, lev=int(idx["lev"]), n=len(rows), sum=round(sum(r[3] for r in rows), 6),
           t=[r[0] for r in rows], d=[r[2] for r in rows], v=[r[3] for r in rows], s=[r[4] for r in rows])      # TK-892: s = 1 for a stop exit (the stats line of the period selection)
root = f"{page}/data/equity"
os.makedirs(f"{root}/runs", exist_ok=True)


def put(path, data):
    open(path + ".tmp", "w", encoding="utf-8").write(data)
    os.replace(path + ".tmp", path)


p = f"{root}/runs/{tag}.json"
put(p, json.dumps(out, ensure_ascii=False, separators=(",", ":"), allow_nan=False))
lp = f"{root}/runs.json"
lst = json.load(open(lp, encoding="utf-8")) if os.path.exists(lp) else []
name = name.replace("{hi}", ".".join(reversed(hi[5:].split("-"))))      # TK-891: {hi} = the last day dd.mm (the daily timer extends the line)
ent = dict(tag=tag, name=name, v=int(os.path.getmtime(p) * 1000))
ix = [i for i, e in enumerate(lst) if e["tag"] == tag]
if ix:
    lst[ix[0]] = ent
else:
    lst.append(ent)
lst.sort(key=lambda e: e["tag"] != tag)      # first = the tab opens on it
put(lp, json.dumps(lst, ensure_ascii=False, separators=(",", ":")))
print("equity %s: %d trades, Σ engine %+.6f $ × lev %d = %+.2f $, window %s–%s (%d days)" % (tag, out["n"], out["sum"], out["lev"], out["sum"] * out["lev"], lo, hi, days))
