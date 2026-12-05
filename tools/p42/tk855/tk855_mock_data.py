#!/usr/bin/env python3
"""TK-855 phase 1: real numbers for the paper-bot page mockup — the forward trades of one line from an engine run with `--keep-orders`
(trades + orders journal + setup): coin, level price, signal / entry / exit time, lot 1 and lot 2 fill prices, stop price, exit price, kind,
$ at lev 3 (position 1 500 $) and % of the 500 $ margin. srv only, stdlib.

  python3 tk855_mock_data.py <run dir>/<line> <T0> <first forward day> > mock.json
"""
from __future__ import annotations

import csv
import datetime
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # srv: flat code copy
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))   # repo: tools/p42/tk855/ → position.py in tools/p42
import position  # noqa: E402

E8 = 1e8


def main(d, t0, lo):
    base = datetime.datetime.fromisoformat(t0).replace(tzinfo=datetime.timezone.utc)
    lo_ms = int((datetime.datetime.fromisoformat(lo).replace(tzinfo=datetime.timezone.utc) - base).total_seconds() * 1000)
    ts = lambda ms: (base + datetime.timedelta(milliseconds=int(ms))).strftime("%Y-%m-%d %H:%M:%S")
    orders = {}
    for r in csv.DictReader(open(os.path.join(d, "short-orders.csv"))):
        orders.setdefault((r["sym"], r["sig_ms"]), []).append(r)
    setup = {}
    for r in csv.DictReader(open(os.path.join(d, "short-setup.csv"))):
        if r["role"] == "main_pierce":
            setup[(r["sym"], r["sig_ms"])] = int(r["px_e8"]) / E8
    lots = {(r["sym"], r["sig_ms"]): r for r in csv.DictReader(open(os.path.join(d, "short-lots.csv")))}
    out = []
    for r in csv.DictReader(open(os.path.join(d, "short-trades.csv"))):
        if int(r["entry_ms"]) < lo_ms:
            continue
        k = (r["sym"], r["sig_ms"])
        od = orders.get(k, [])
        fills = [o for o in od if o["event"] == "fill"]
        e1 = next((o for o in fills if o["role"] == "e1"), None)
        e2 = next((o for o in fills if o["role"] == "e2"), None)
        stop1 = next((o for o in od if o["role"] == "stop" and o["lot"] == "0" and o["event"] == "place"), None)
        exits = [o for o in fills if o["role"] not in ("e1", "e2")]
        lt = lots.get(k, {})
        usd = float(r["net"]) * position.SCALE
        out.append({"sym": r["sym"], "level_px": setup.get(k), "sig": ts(r["sig_ms"]), "entry": ts(r["entry_ms"]), "exit": ts(r["exit_ms"]),
                    "lot1_px": int(e1["px_e8"]) / E8 if e1 else None, "lot2_px": int(e2["px_e8"]) / E8 if e2 else None, "lot2_time": ts(e2["ms"]) if e2 else None,
                    "stop_px": int(stop1["px_e8"]) / E8 if stop1 else None,
                    "exits": [{"role": o["role"], "lot": o["lot"], "time": ts(o["ms"]), "px": int(o["px_e8"]) / E8, "share_pm": int(o["share_pm"])} for o in exits],
                    "kind": r["kind"], "takes": int(r["takes"]), "usd3": round(usd, 2), "pct": round(usd / position.MARGIN_USD * 100, 2),
                    "lot1_usd3": round(float(lt.get("net1", 0)) * position.SCALE, 2), "lot2_usd3": round(float(lt.get("net2", 0)) * position.SCALE, 2)})
    json.dump(out, sys.stdout, indent=1)


if __name__ == "__main__":
    if len(sys.argv) != 4:
        print(__doc__)
        sys.exit(2)
    main(*sys.argv[1:])
