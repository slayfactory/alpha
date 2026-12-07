#!/usr/bin/env python3
"""TK-943: one row per K5N base trade (TK-930 events, t >= 28.06.2025): the base c5n trade and the k5n2 touch part at L (TK-936 run,
the engine's exits / 2,5 % stop from the touch entry). Money = net x 5 (500 $ margin, lev 5); the touch part is half the stake -> x 10.

  python3 join.py <tk930 meta.jsonl> <tk936 root> <out.csv>
"""
import csv
import datetime as dt
import json
import os
import sys

W25 = [("y%02d" % m, None) for m in range(1, 13)]
WIN = {"2025": ["y07", "y08", "y09", "y10", "y11", "y12"], "2026": ["m01", "m02", "m03", "m04", "m05", "m06", "wa", "wb", "wc", "n1", "fwd"]}
T0 = {"y07": "2025-06-11", "y08": "2025-07-12", "y09": "2025-08-12", "y10": "2025-09-11", "y11": "2025-10-12", "y12": "2025-11-11",
      "m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12",
      "wa": "2026-06-17", "wb": "2026-07-25", "wc": "2026-09-01", "n1": "2026-10-25", "fwd": "2026-11-05"}
OWN = {"y07": ("2025-07-01", "2025-07-31"), "y08": ("2025-08-01", "2025-08-31"), "y09": ("2025-09-01", "2025-09-30"), "y10": ("2025-10-01", "2025-10-31"),
       "y11": ("2025-11-01", "2025-11-30"), "y12": ("2025-12-01", "2025-12-31"), "m01": ("2026-01-01", "2026-01-31"), "m02": ("2026-02-01", "2026-02-28"),
       "m03": ("2026-03-01", "2026-03-31"), "m04": ("2026-04-01", "2026-04-30"), "m05": ("2026-05-01", "2026-05-31"), "m06": ("2026-06-01", "2026-06-30"),
       "wa": ("2026-07-01", "2026-08-25"), "wb": ("2026-08-26", "2026-09-24"), "wc": ("2026-09-25", "2026-11-13"), "n1": ("2026-11-14", "2026-11-24"),
       "fwd": ("2026-11-25", "2026-12-04")}
X = 5.0


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def day(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).date().isoformat()


def main(meta, root, out):
    base, touch = {}, {}
    for y, ws in WIN.items():
        for w in ws:
            d = f"{root}/{'y25' if y == '2025' else 'y26'}/{w}"
            b0 = ms(T0[w])
            lo, hi = OWN[w]
            for r in csv.DictReader(open(f"{d}/c5n/short-trades.csv")):
                e = b0 + int(r["entry_ms"])
                if lo <= day(e) <= hi:
                    base[(r["sym"], b0 + int(r["sig_ms"]))] = dict(w=w, b_entry=e, b_exit=b0 + int(r["exit_ms"]), b_kind=r["kind"], b_px=int(r["entry_px_e8"]) / 1e8,
                                                                    b_net=X * float(r["net"]))
            for r in csv.DictReader(open(f"{d}/k5n2/short-ladder.csv")):
                if r["part"] != "touch":
                    continue
                k = (r["sym"], b0 + int(r["sig_ms"]))
                f = r["filled"] == "1"
                touch[k] = dict(t_fill=int(f), t_entry=b0 + int(r["entry_ms"]) if f else "", t_px=int(r["entry_px_e8"]) / 1e8 if f else "",
                                t_exit=b0 + int(r["exit_ms"]) if f else "", t_kind=r["exit_kind"] if f else "", t_net=2 * X * float(r["net"]) if f else 0.0,
                                t_trig=int(r["trig_px_e8"]) / 1e8, t_end=b0 + int(r["end_ms"]))
    rows, miss, diff = [], 0, 0
    for l in open(meta):
        m = json.loads(l)
        if m["ev"] != "trade" or m["status"] != "ok":
            continue
        k = (m["sym"], int(m["t_in"]))
        b = base.get(k)
        if b is None:
            miss += 1
            continue
        if abs(b["b_net"] - float(m["pnl"] or 0)) > 0.05:
            diff += 1
        r = dict(sym=m["sym"], t=int(m["t_in"]), L=float(m["L"]), out=m["out"], pnl930=m["pnl"], day=day(b["b_entry"]), **b)
        r.update(touch.get(k, dict(t_fill=0, t_entry="", t_px="", t_exit="", t_kind="", t_net=0.0, t_trig="", t_end="")))
        rows.append(r)
    with open(out, "w", newline="") as fo:
        w = csv.DictWriter(fo, list(rows[0]))
        w.writeheader()
        w.writerows(rows)
    print(f"rows {len(rows)} · meta trades not in tk936 c5n {miss} · net != TK-930 pnl {diff} · touch filled {sum(r['t_fill'] for r in rows)}")


if __name__ == "__main__":
    main(*sys.argv[1:4])
