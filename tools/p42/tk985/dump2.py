#!/usr/bin/env python3
"""TK-985: lot-2 path per trade of the two base lines (stored TK-960 cells, no engine run) — critic round 6 item 3, amendment 5.

  nice -n 19 python3 dump2.py <out_dir>        (srv /data/tk985; stdlib; windows and cut as /data/tk983/slots_check.py)

Columns: sym, ent (abs ms, join key with rows-<cell>.csv), l2ev (fill / cancel / none), l2note (order-log note of the e2 fill / cancel),
l2dt (ms from lot-1 entry to the e2 fill / cancel), net1, net2 ($ on 2 500 $ max notional, engine net × 5), kind1, kind2.
"""
import collections
import csv
import sys

sys.path.insert(0, "/data/tk983")
sys.path.insert(0, "/data/tk960/code")
import cmp as C  # noqa: E402
import slots_check as S  # noqa: E402

out = sys.argv[1]
for name, root, cell in S.CELLS:
    res = []
    notes = collections.Counter()
    for w, t0, lo, hi in C.W25 + C.W26:
        p = f"{root}/run/{w}/{cell}"
        b = C.ms(t0)
        lots = {(r["sym"], r["level"], r["sig_ms"]): r for r in csv.DictReader(open(f"{p}/short-lots.csv"))}
        e2 = collections.defaultdict(list)
        for r in csv.DictReader(open(f"{p}/short-orders.csv")):
            if r["role"] == "e2" and r["event"] in ("fill", "cancel"):
                e2[(r["sym"], r["level"], r["sig_ms"])].append(r)
        for r in csv.DictReader(open(f"{p}/short-trades.csv")):
            ent = b + int(r["entry_ms"])
            d = C.day_of(ent)
            if not (lo <= d <= hi):
                continue
            if w == "fwd" and d > C.FWD_FORCED_AFTER and r["kind"] == "forced":
                continue
            k = (r["sym"], r["level"], r["sig_ms"])
            ev = e2.get(k, [])
            lt = lots.get(k, {})
            if ev:
                o = ev[0]
                l2ev, l2note, l2dt = o["event"], o["note"], b + int(o["ms"]) - ent
            else:
                l2ev, l2note, l2dt = "none", "", ""
            notes[(l2ev, l2note)] += 1
            res.append([r["sym"], ent, l2ev, l2note, l2dt, float(lt.get("net1", 0) or 0) * 5, float(lt.get("net2", 0) or 0) * 5,
                        lt.get("kind1", ""), lt.get("kind2", "")])
    with open(f"{out}/lot2-{cell}.csv", "w", newline="") as fh:
        wr = csv.writer(fh)
        wr.writerow(["sym", "ent", "l2ev", "l2note", "l2dt", "net1", "net2", "kind1", "kind2"])
        wr.writerows(res)
    print(name, cell, len(res), dict(notes))
