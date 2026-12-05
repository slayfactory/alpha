#!/usr/bin/env python3
"""TK-855 phase 1: is the live Binance collector (G-022) a complete source of aggTrades for the paper bot?
Compares one collector trade shard of a closed day (+ the REST backfill file of the same run) with the Binance aggTrades zips of that day, per symbol:
rows in the zip, rows in the collector (websocket / backfill), missing ids, extra ids, field mismatches (price, qty, first/last trade id, time, side),
and the receive delay rx - T (websocket rows only). srv only, stdlib + tools/collector/wscore/codec.py.

  python3 tk855_live_check.py <trade-shard.tsv.zst> <backfill.tsv.zst> <zip tree aggtrades/> <day YYYY-MM-DD> <out.json>
"""
from __future__ import annotations

import csv
import datetime
import io
import json
import os
import subprocess
import sys
import zipfile
from decimal import Decimal

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "collector"))   # srv: flat copy next to tools/collector
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "collector"))   # repo: tools/p42/tk855/ → tools/collector
from wscore import codec  # noqa: E402

EDGE_MS = 5_000          # rows within 5 s of midnight may sit in the neighbouring day's file (rx day ≠ T day) — not counted as missing
DAY_MS = 86_400_000


def zst_lines(p):
    proc = subprocess.Popen(["zstd", "-dc", p], stdout=subprocess.PIPE, text=True, encoding="utf-8")
    yield from proc.stdout
    proc.wait()


def norm(x):
    return str(Decimal(x).normalize())


def pct(v, q):
    if not v:
        return None
    v = sorted(v)
    return v[min(len(v) - 1, int(q * len(v)))]


def main(shard, backfill, tree, day, out):
    d0 = int(datetime.datetime.fromisoformat(day).replace(tzinfo=datetime.timezone.utc).timestamp() * 1000)
    ws, lag = {}, {}
    for r in codec.decode(zst_lines(shard)):
        if r["t"] != "t":
            continue
        s = r["s"]
        ws.setdefault(s, {})[r["a"]] = (norm(r["p"]), norm(r["q"]), r["f"], r["l"], r["T"], r["m"])
        if d0 <= r["T"] < d0 + DAY_MS:
            lag.setdefault(s, []).append(r["rx_ns"] // 1_000_000 - r["T"])
    bf = {}
    for ln in zst_lines(backfill):
        f = ln.rstrip("\n").split("\t")
        if f[0] != "rt" or f[2] not in ws:
            continue
        bf.setdefault(f[2], {})[int(f[3])] = (norm(f[5]), norm(f[6]), int(f[7]), int(f[8]), int(f[4]), f[9] == "1")
    res = {"day": day, "shard": os.path.basename(shard), "symbols": {}}
    for s in sorted(ws):
        zp = os.path.join(tree, s, f"{s}-aggTrades-{day}.zip")
        if not os.path.exists(zp):
            res["symbols"][s] = {"zip": "absent"}
            continue
        with zipfile.ZipFile(zp) as z:
            txt = z.read(z.namelist()[0]).decode()
        ref = {}
        for row in csv.reader(io.StringIO(txt)):
            if not row or not row[0].isdigit():
                continue
            ref[int(row[0])] = (norm(row[1]), norm(row[2]), int(row[3]), int(row[4]), int(row[5]), row[6].strip().lower() == "true")
        w, b = ws[s], bf.get(s, {})
        got = dict(b)
        got.update(w)                                    # websocket row wins where both exist
        inner = {a for a, v in ref.items() if d0 + EDGE_MS <= v[4] < d0 + DAY_MS - EDGE_MS}
        miss = [a for a in inner if a not in got]
        mism = [a for a in ref if a in got and got[a] != ref[a]]
        extra = [a for a, v in got.items() if d0 + EDGE_MS <= v[4] < d0 + DAY_MS - EDGE_MS and a not in ref]
        lg = lag.get(s, [])
        res["symbols"][s] = {"zip_rows": len(ref), "ws_rows_in_day": sum(1 for a in ref if a in w), "backfill_rows_used": sum(1 for a in ref if a in b and a not in w),
                             "missing": len(miss), "missing_first": sorted(miss)[:5], "mismatch": len(mism), "mismatch_first": [(a, got[a], ref[a]) for a in sorted(mism)[:3]],
                             "extra": len(extra), "lag_ms_p50": pct(lg, 0.5), "lag_ms_p99": pct(lg, 0.99), "lag_ms_max": max(lg) if lg else None}
    tot = {k: sum(v.get(k, 0) for v in res["symbols"].values() if isinstance(v.get(k, 0), int)) for k in ("zip_rows", "ws_rows_in_day", "backfill_rows_used", "missing", "mismatch", "extra")}
    res["total"] = tot
    json.dump(res, open(out, "w"), indent=1, default=str)
    print(json.dumps(tot))
    for s, v in res["symbols"].items():
        print(s, {k: v.get(k) for k in ("zip_rows", "ws_rows_in_day", "backfill_rows_used", "missing", "mismatch", "extra", "lag_ms_p50", "lag_ms_p99", "lag_ms_max")})


if __name__ == "__main__":
    if len(sys.argv) != 6:
        print(__doc__)
        sys.exit(2)
    main(*sys.argv[1:])
