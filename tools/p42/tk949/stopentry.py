#!/usr/bin/env python3
"""TK-949 (critic of TK-943 A): exchange-side conditional sell-stop at L − b bps instead of a model or «eat + 200 ms» entry.
Trigger = the first CHFT taker-sell print at or below L·(1 − b/1e4) after the arrival at L (within the ±60 s window); fill = that
print (lat 0) or the last taker-sell print at trigger + 50 ms; P&L = the k5n2 touch part + 2 500 $ × (fill − ref)/ref, ref = the last
taker-sell print at the touch fill (TK-943 amendment-A pricing). Touch part exited before the trigger → «broken» (counted, P&L = touch
part). Never triggers → no trade. Proxy exits as TK-943 A (touch-part exits), stated.

  python3 stopentry.py <frames-events.jsonl> <join.csv> <win root>
"""
import csv, json, os, sys
import numpy as np

POS = 2500.0
LATS = (0, 10, 50, 200)
J = {(r["sym"], int(r["t_entry"])): r for r in csv.DictReader(open(sys.argv[2])) if r["t_fill"] == "1"}
ev = [json.loads(l) for l in open(sys.argv[1])]
W = sys.argv[3]
meta = {}
for l in open(f"{W}/meta.jsonl"):
    m = json.loads(l)
    meta[(m["sym"], int(m["t_in"]))] = m


def tape(sym, t):
    z = np.load(f"{W}/w/{sym}-{t}.npz")
    m = (z["tr_px"] > 0) & (z["tr_qty"] > 0) & z["tr_bm"].astype(bool)
    return z["tr_t"][m], z["tr_px"][m]


def last(tt, pp, t):
    i = int(np.searchsorted(tt, t, "right")) - 1
    return float(pp[i]) if i >= 0 else None


def cls(kind, pn):
    return "stop" if kind == "stop" else ("win" if pn > 0 else "small")


rows = []
for i in ev:
    if "err" in i:
        continue
    sym, tk = i["key"][0], int(i["key"][1])
    r = J[(sym, tk)]
    m = meta[(sym, tk)]
    L = float(m["L"])
    tt, pp = tape(sym, m["t"])
    ref = last(tt, pp, int(r["t_entry"]))
    pn = float(r["t_net"])
    arr = int(i["arr"])
    rec = dict(y=r["day"][:4], mo=r["day"][:7], t=int(r["t_entry"]), pn=pn, kind=r["t_kind"], eaten=i["t_eat"] is not None, ex=int(r["t_exit"]))
    for b in (0, 5, 10, 20):
        thr = L * (1 - b / 1e4) if b else L - 0.5 * float(m["tick"])
        j = np.where((tt >= arr) & (pp <= thr) & (tt <= arr + 55_000))[0]
        if not len(j):
            rec[b] = None
            continue
        t0 = int(tt[j[0]])
        for lat in LATS:
            f = float(pp[j[0]]) if lat == 0 else last(tt, pp, t0 + lat)
            q = pn + POS * (f - ref) / ref
            brk = rec["ex"] < t0 + lat
            rec[(b, lat)] = (cls(r["t_kind"], pn if brk else q), pn if brk else q, brk, t0 - arr, 1e4 * (f / L - 1))
    rows.append(rec)


def line(tr):
    out = []
    for k in ("stop", "small", "win"):
        x = [p for c, p in tr if c == k]
        out.append(f"{k} {len(x)} ({sum(x):+.0f})")
    return " · ".join(out) + f" · Σ {sum(p for _, p in tr):+.0f} (n {len(tr)})"


print("| year | line | stops · small minuses · wins · Σ (not broken) | broken n ($ = touch part) | median trigger−arrival s | median fill vs L bps |")
print("|---|---|---|---|---|---|")
for y in ("2025", "2026"):
    R = [x for x in rows if x["y"] == y]
    print(f"| {y} | touch line (every window) | {line([(cls(x['kind'], x['pn']), x['pn']) for x in R])} | | | |")
    for b in (0, 5, 10, 20):
        sel = [x for x in R if (b, 0) in x]
        print(f"| {y} | touch line, same setups as sell-stop L−{b if b else '½tick'} | {line([(cls(x['kind'], x['pn']), x['pn']) for x in sel])} | | | |")
    for b in (0, 5, 10, 20):
        for lat in LATS:
            T = [x[(b, lat)] for x in R if (b, lat) in x]
            if not T:
                continue
            nb = [(c, q) for c, q, brk, *_ in T if not brk]
            bk = [q for c, q, brk, *_ in T if brk]
            print(f"| {y} | sell-stop L−{b if b else '½tick'}{' bps' if b else ''}, lat {lat} ms | {line(nb)} | {len(bk)} ({sum(bk):+.0f}) | "
                  f"{np.median([t[3] for t in T]) / 1000:.2f} | {np.median([t[4] for t in T]):+.1f} |")
json.dump([{k if isinstance(k, str) else str(k): v for k, v in x.items()} for x in rows], open(os.environ.get("OUT", "/tmp/tk949-stopentry.json"), "w"))
