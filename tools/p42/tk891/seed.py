#!/usr/bin/env python3
"""TK-891 (В-257): history of the page line c5n (base + night + overheated; = f190c of the paper bot) WITHOUT an engine run (В-213): the gated TK-886 cell c5n (/data/tk886/gate/hist/<w>/c5n) gives
the trade rows and the setup levels; its short-orders.csv was removed by the TK-886 hygiene, so the orders of each trade are taken from the run b25 (/data/tk861/b25/hist/<w>/b25, = cell c0, byte-equal gate)
BY TRADE KEY (sym, sig_ms) — after checking that the trade row is identical in both (every column, incl. exit, fees, net): the orders of a trade are a function of the trade itself, c5n ⊂ c0.
  python3 seed.py <ROOT> "<KEYS string of run.sh>"          (srv only, stdlib) → ROOT/hist/<w>/c5n/{short-trades,short-setup,short-orders}.csv, meta.json, ROOT/hist/<w>/keys
Exit 1 on any mismatch (the caller then lets run.sh run the engine on the window instead)."""
import csv
import os
import shutil
import sys

ROOT, KEYS = sys.argv[1], sys.argv[2]
G, B = "/data/tk886/gate/hist", "/data/tk861/b25/hist"
LINE = "c5n"
tot = dict(trades=0, orders=0, windows=0)
for w in "m01 m02 m03 m04 m05 m06 wa wb wc n1".split():
    out = f"{ROOT}/hist/{w}/{LINE}"
    if os.path.exists(f"{ROOT}/hist/{w}/keys") and open(f"{ROOT}/hist/{w}/keys").read().strip() == KEYS and os.path.exists(f"{out}/short-orders.csv"):
        continue
    g = list(csv.DictReader(open(f"{G}/{w}/{LINE}/short-trades.csv")))
    b = {(r["sym"], r["sig_ms"]): r for r in csv.DictReader(open(f"{B}/{w}/b25/short-trades.csv"))}
    keys = set()
    for r in g:
        k = (r["sym"], r["sig_ms"])
        if b.get(k) != r:
            print(f"FAIL {w}: trade {k} differs between the gate c5n and b25: {r} vs {b.get(k)}")
            sys.exit(1)
        keys.add(k)
    os.makedirs(out, exist_ok=True)
    n = 0
    with open(f"{B}/{w}/b25/short-orders.csv", newline="") as fi, open(f"{out}/short-orders.csv.tmp", "w", newline="") as fo:
        rd = csv.reader(fi)
        wr = csv.writer(fo, lineterminator="\n")
        head = next(rd)
        wr.writerow(head)
        i, j = head.index("sym"), head.index("sig_ms")
        seen = set()
        for row in rd:
            k = (row[i], row[j])
            if k in keys:
                wr.writerow(row)
                seen.add(k)
                n += 1
    if seen != keys:
        print(f"FAIL {w}: {len(keys - seen)} trades without orders in b25: {sorted(keys - seen)[:3]}")
        sys.exit(1)
    os.replace(f"{out}/short-orders.csv.tmp", f"{out}/short-orders.csv")
    for f in ("short-trades.csv", "short-setup.csv", "meta.json"):
        shutil.copyfile(f"{G}/{w}/{LINE}/{f}", f"{out}/{f}")
    open(f"{ROOT}/hist/{w}/keys", "w").write(KEYS + "\n")
    tot["trades"] += len(g)
    tot["orders"] += n
    tot["windows"] += 1
    print(f"seed {w}: {len(g)} trades identical to b25 rows, {n} order rows")
print("seed done:", tot)
