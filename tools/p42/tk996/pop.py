#!/usr/bin/env python3
"""TK-996 step 1: the population of the order-book count = the 258 stored trades that fire the zone exit at E + 20 bps (hold 1 s) of `tk994/stall_count.py`
(42 stops · 90 small minuses · 126 wins), with symbol, class, fill / fire time (ms), month, year, vendor-book coverage (vendor L2 starts 28.06.2025).

  TK991_TICKFIX=/data/tk991/entry_sec.json python3 pop.py /data/tk985/p3/run /data/tk991/tape75 <out.json>      (srv; tools/p42/tk994 + tools/p42/tk991 copies on the path, see PATHS)
No money here: only who fires and when. Fire second = end of the 1-s bar `b1` (`t_ms` of stall_count.one).
"""
from __future__ import annotations

import collections
import datetime as dt
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
for p in (os.path.join(HERE, "..", "tk994"), "/tmp/tk994", "/data/tk991/code"):
    if os.path.isdir(p):
        sys.path.insert(0, p)
import stall_count as S  # noqa: E402

K, Cn = S.K, S.Cn
BOOK_FROM_MS = int(dt.datetime(2025, 6, 28, tzinfo=dt.timezone.utc).timestamp() * 1000)
G_BPS = 20.0
PRE_S = 30


def population(root: str, tape: str, g_bps: float = G_BPS):
    T = K.load_trades(root, tape)
    ctxs = Cn.Ctxs(tape)
    natrs = {t.id: t.natr() for t in T}
    rows = []
    for t in T:
        d = S.one(t, ctxs, natrs[t.id], t.E * (1.0 + g_bps / 1e4), 1, t.i0)
        if not d:
            continue
        b1 = t.ke + d["fire_s"]                      # fire bar index (fire_s = b1 - ke)
        fire_ms = int((t.b0 + b1 + 1) * 1000)
        fill_ms = int(t.ent)
        rows.append(dict(id=t.id, sym=t.sym, cl=t.cl, mo=t.mo, part=t.period, line=t.line, L=t.L, E=t.E, ent_px=t.ent_px / 1e8,
                         fill_ms=fill_ms, fire_ms=fire_ms, ext_ms=int(t.ext), fire_s=int(d["fire_s"]),
                         win_from_ms=fill_ms - PRE_S * 1000, covered=bool(fill_ms - PRE_S * 1000 >= BOOK_FROM_MS),
                         day=dt.datetime.fromtimestamp(fill_ms / 1000, dt.timezone.utc).strftime("%Y-%m-%d")))
    return T, rows


def main(root: str, tape: str, outp: str):
    T, rows = population(root, tape)
    cnt = collections.Counter(r["cl"] for r in rows)
    print("population", len(rows), dict(cnt), "of", len(T), "trades", dict(collections.Counter(t.cl for t in T)))
    print("cov  | n   | stop small win  (covered = fill - 30 s >= 2025-06-28 00:00 UTC)")
    for nm, f in (("all", lambda r: True), ("covered", lambda r: r["covered"]), ("2025 cov", lambda r: r["covered"] and r["part"] == "2025"), ("2026 cov", lambda r: r["covered"] and r["part"] == "2026"),
                  ("2025 all", lambda r: r["part"] == "2025"), ("2026 all", lambda r: r["part"] == "2026")):
        c = collections.Counter(r["cl"] for r in rows if f(r))
        print(f"{nm:9s}| {sum(c.values()):3d} | {c['stop']:3d} {c['small']:4d} {c['win']:4d}")
    cd = collections.Counter((r["sym"], r["day"]) for r in rows if r["covered"])
    print("coin-days to download (covered):", len(cd), "; by month:", dict(sorted(collections.Counter(r["mo"] for r in rows if r["covered"]).items())))
    print("first / last fill day:", min(r["day"] for r in rows), max(r["day"] for r in rows), "; months all:", dict(sorted(collections.Counter(r["mo"] for r in rows).items())))
    json.dump(rows, open(outp, "w"))


if __name__ == "__main__":
    main(*sys.argv[1:4])
