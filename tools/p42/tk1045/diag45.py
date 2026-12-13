#!/usr/bin/env python3
"""TK-1045 diagnostic (G0-d, engine vs raw-path reach): for the pool setups with a +6R touch on the raw path (paths_h383.json) that the engine's F3n cell (fzf -1, fzs 6, H3 exit at the touch) did NOT exit at the xx row:
how did the far part end (engine exit kind, exit time vs the touch, stop repricing in the order log)?   python3-only: no ticks.

  srv: PYTHONPATH=/data/tk1045/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python diag45.py <h383 run root> <paths json> <cell> <xx id> <xe csv>
"""
import collections
import csv
import json
import sys

import common45 as K
import ev_tape as T

root, pj, cell, xid, xe = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), sys.argv[5]
pool = K.pool()
paths = json.load(open(pj))
rows = {(int(r["cell"]), r["sym"], int(r["sig_ms"])): int(r["t_ms"]) for r in csv.DictReader(open(xe))}
key = {(p["w"], p["sym"], p["level"], p["sig"]): i for i, p in enumerate(pool)}
cnt = collections.Counter()
seen = set()
ex = []
for w in K.WINS:
    b = T.ms_of(T.WINDOWS[w][0])
    tr = {(r["sym"], r["level"], r["sig_ms"]): r for r in csv.DictReader(open(f"{root}/{w}/{cell}/short-trades.csv"))}
    place, rep, lots_exit = {}, collections.Counter(), collections.defaultdict(list)
    for r in csv.DictReader(open(f"{root}/{w}/{cell}/short-orders.csv")):
        k = (r["sym"], r["level"], r["sig_ms"])
        if r["role"] == "tx" and r["event"] == "place":
            place[k] = b + int(r["ms"])
        if r["role"] == "stop" and r["event"] == "reprice":
            rep[k] += 1
        if r["event"] == "fill" and r["role"] not in ("e1", "e2"):
            lots_exit[k].append((b + int(r["ms"]), r["role"], r["lot"]))
    for k, r in tr.items():
        i = key.get((w, k[0], int(k[1]), b + int(k[2])))
        if i is None or paths[i]["6"] is None:
            continue
        seen.add(i)
        t = rows.get((xid, k[0], b + int(k[2])))
        drv = k in place and t is not None and 0 <= place[k] - t < 60000
        if drv:
            cnt["touch reached in the engine's life"] += 1
            continue
        tt = paths[i]["6"]["touch"]
        ext = b + int(r["exit_ms"])
        last = max(lots_exit[k]) if lots_exit[k] else None
        why = "far part ended before the touch" if ext < tt else "exit after the touch but not at the row"
        cnt[f"{why}; kind {r['kind']}; stop repriced {'yes' if rep[k] else 'no'}"] += 1
print("pool setups with a raw +6R touch:", sum(1 for p in paths if p['6'] is not None), "; of them first-come", sum(1 for p, r in zip(paths, pool) if p['6'] is not None and r['fc']))
print("touched pool setups present in the cell's trade file:", len(seen), "; absent:", [(pool[i]['w'], pool[i]['sym'], pool[i]['mo'], pool[i]['fc']) for i, p in enumerate(paths) if p['6'] is not None and i not in seen][:15])
for k, v in sorted(cnt.items(), key=lambda x: -x[1]):
    print(v, k)
