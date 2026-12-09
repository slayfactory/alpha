#!/usr/bin/env python3
"""TK-955 tick fix: per setup the dominant tick of its stored window rows (extract955.dom_tick over every book row of its hour files)
vs meta["tick"] (the old gcd) -> TSV sym anchor old_tick win_tick k rows; stdout summary. One process."""
import sys, json, collections
sys.path[:0] = ["/data/tk955/code/tk930", "/data/tk955/code/tk955"]
import numpy as np, pack955, extract955 as X
OUT = sys.argv[1] if len(sys.argv) > 1 else "/data/tk955/win"
cache, n, bad, coins = {}, 0, 0, collections.Counter()
print("sym\tanchor\tday\told_tick\twin_tick\tk\trows")
for l in open(f"{OUT}/meta.jsonl"):
    m = json.loads(l)
    if not m.get("files") or not m.get("tick"):
        continue
    ps = []
    for f in m["files"]:
        if f not in cache:
            meta, c = pack955.read(f"{OUT}/h/{f}")
            p = c["bp"][c["bk"] != 2].astype(np.int64) * int(meta["g"])
            cache = {f: p} if len(cache) > 4 else {**cache, f: p}
        ps.append(cache[f])
    T = X.dom_tick(ps)
    old = int(round(m["tick"] * 1e8))
    k = T / old if T else None
    n += 1
    if T != old:
        bad += 1
        coins[m["sym"]] += 1
    print(f"{m['sym']}\t{m['anchor']}\t{m['day']}\t{m['tick']}\t{T / 1e8 if T else None}\t{k}\t{sum(len(p) for p in ps)}", flush=True)
print(f"# setups {n}, tick != dominant {bad}, coins {len(coins)}: {dict(coins.most_common())}", file=sys.stderr)
