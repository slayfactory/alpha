#!/usr/bin/env python3
"""TK-859 (srv): last trade vs Binance mark price on the trades that kill the account (CROSS) — public 1m markPriceKlines.

  python3 mark.py [feas|all] -> /data/p42-tk859/mark.json, mark.md

For each killing trade: max adverse move from the lot-1 entry until the kill print, by the tape (last trade) and by the 1m mark-price
high; and over the whole trade.
"""
import json
import sys
import urllib.request

import numpy as np

sys.path.insert(0, "/data/p42-tk858/code")
import lib858 as LB  # noqa: E402

OUT = "/data/p42-tk859"


def mark(sym, a, b):
    rows, s = [], a - a % 60000
    while s <= b:
        u = f"https://fapi.binance.com/fapi/v1/markPriceKlines?symbol={sym}&interval=1m&startTime={s}&endTime={b}&limit=1500"
        r = json.load(urllib.request.urlopen(u, timeout=30))
        if not r:
            break
        rows += r
        s = r[-1][0] + 60000
    return rows


def main():
    rk = json.load(open(f"{OUT}/rank-{sys.argv[1] if len(sys.argv) > 1 else 'feas'}.json"))
    T = {tr.i: tr for tr in LB.load()}
    kills = {}
    for per, rows in rk.items():
        for r in rows:
            if r["kill"]:
                k = r["kill"]
                kills.setdefault((k["i"], k["ms"]), []).append(f"{per}:{r['v']}@L{r['fc']}")
    out, md = [], ["| trade | kill print (UTC) | lines | max against to the kill: last % / mark 1m high % | whole trade: last % / mark % |", "|---|---|---|---|---|"]
    for (i, kms), who in sorted(kills.items()):
        tr = T[i]
        e1 = tr.e1
        a = tr.entry_ms
        km = mark(tr.sym, a, tr.last_ms)
        mt = np.array([x[0] for x in km], dtype=np.int64)
        mh = np.array([float(x[2]) for x in km])
        j = np.searchsorted(tr.t, kms, "right")
        last_k = (tr.p[:j].max() / e1 - 1) * 100
        last_all = (tr.p.max() / e1 - 1) * 100
        mk = mh[mt <= kms]
        mark_k = (mk.max() * 1e8 / e1 - 1) * 100 if len(mk) else None
        mark_all = (mh.max() * 1e8 / e1 - 1) * 100 if len(mh) else None
        o = dict(i=i, sym=tr.sym, kill_ms=kms, lines=who, last_to_kill=last_k, mark_to_kill=mark_k, last_all=last_all, mark_all=mark_all, n_mark=len(km))
        out.append(o)
        d = str(np.datetime64(kms, "ms"))
        md.append(f"| {tr.sym} (trade {i}) | {d} | {len(who)}: {', '.join(who[:4])}{' …' if len(who) > 4 else ''} | {last_k:+.2f} / "
                  f"{'—' if mark_k is None else f'{mark_k:+.2f}'} | {last_all:+.2f} / {'—' if mark_all is None else f'{mark_all:+.2f}'} |")
    json.dump(out, open(f"{OUT}/mark.json", "w"), indent=1, default=float)
    open(f"{OUT}/mark.md", "w").write("\n".join(md) + "\n")
    print("\n".join(md))


if __name__ == "__main__":
    main()
