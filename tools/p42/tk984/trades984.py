#!/usr/bin/env python3
"""TK-984: engine trades + their order logs of the P-42 cells -> one JSON line per trade (input of ext984 / cap984).

  nice -n 19 python3 trades984.py <out.jsonl> <cell>=<root>[,<engine cell>] ...      (srv, stdlib)
  e.g.  trades984.py /data/tk984/trades-p3.jsonl K0N+e=/data/tk960/b2,x_e25_cn K5N+e=/data/tk960/b3,k5n_e25

Rows = the same window cut as /data/tk960/code/cmp.py `ld` (asserted per window: n and Σ net equal). Times are absolute epoch ms.
A line: cell, w, sym, level, sig, ent, ext, kind, gross, fees, funding, net (engine $ at the engine notional 500 $ = 2 lots × 250 $),
orders = [[lot, oid, role, type, event, ms, px_e8, size_u, note], ...] in file order.
"""
import collections
import csv
import json
import os
import sys

sys.path.insert(0, "/data/tk960/code")
import cmp as C  # noqa: E402


def load(root, cell):
    out = []
    for w, t0, lo, hi in C.W25 + C.W26:
        p = f"{root}/run/{w}/{cell}"
        if not os.path.isdir(p):  # amendment 2 (PS-1339, В-266): y01…y07 cannot be re-run; listed, never silent
            print(f"  {cell}: window {w} not run — skipped", file=sys.stderr)
            continue
        b = C.ms(t0)
        ref = C.ld(p, w, t0, lo, hi)
        orders = collections.defaultdict(list)
        for r in csv.DictReader(open(f"{p}/short-orders.csv")):
            orders[(r["sym"], r["level"], r["sig_ms"])].append(
                [int(r["lot"]), int(r["oid"]), r["role"], r["type"], r["event"], b + int(r["ms"]), int(r["px_e8"]), int(r["size_u"]), r["note"]])
        mine = []
        for r in csv.DictReader(open(f"{p}/short-trades.csv")):
            ent = b + int(r["entry_ms"])
            d = C.day_of(ent)
            if not (lo <= d <= hi):
                continue
            if w == "fwd" and d > C.FWD_FORCED_AFTER and r["kind"] == "forced":
                continue
            k = (r["sym"], r["level"], r["sig_ms"])
            mine.append(dict(w=w, sym=r["sym"], level=int(r["level"]), sig=b + int(r["sig_ms"]), ent=ent, ext=b + int(r["exit_ms"]), day=d,
                             kind=r["kind"], gross=float(r["gross"]), fees=float(r["fees"]), funding=float(r["funding"]), net=float(r["net"]),
                             entry_px_e8=int(r["entry_px_e8"]), orders=orders[k]))
        assert len(mine) == len(ref) and abs(sum(x["net"] * 5 for x in mine) - sum(x["pnl"] for x in ref)) < 1e-6, (w, len(mine), len(ref))
        out += mine
    return out


def main():
    dst = sys.argv[1]
    n = 0
    with open(dst, "w") as f:
        for spec in sys.argv[2:]:
            name, rest = spec.split("=", 1)
            root, cell = rest.split(",")
            for r in load(root, cell):
                r["cell"] = name
                f.write(json.dumps(r) + "\n")
                n += 1
            print(name, root, cell, "ok")
    print(n, "trades ->", dst)


if __name__ == "__main__":
    main()
