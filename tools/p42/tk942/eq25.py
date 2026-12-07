#!/usr/bin/env python3
"""TK-942 (owner 07.12 «эквити за 2025 и 2026 год обновлён на сайте?»): the «Эквити» lines of the base c5n for 2025 and for 2025 + 2026 in one line.
  python3 -I eq25.py <page /data/pages/ml> y25 [<tk928 root /data/tk928>]   — data/equity/runs/c5n-2025.json from the TK-928 engine cell c5n, windows y01–y12 (once)
  python3 -I eq25.py <page /data/pages/ml> join                              — data/equity/runs/c5n-2025-26.json = c5n-2025.json + c5n.json (timer tk891-c5n, after the 2026 line)
Format = tk887_eq.py (t = exit ms ascending, d = UTC day of the ENTRY from lo, v = engine net $ after fees, s = 1 for a stop, lev); c5n (2026) stays first in runs.json.
Cell c5n = the keys of tk891/c5n.sh BASEKEYS (s 2,5, lev 5); the trade filter = tk928/micro.py load(): entry day inside the window's month. srv only; stdlib.
"""
import csv
import datetime as dt
import json
import os
import sys

DAY = 86_400_000
NAME = "База + ночь + перегретая · 2,5 % · плечо 5 · "
W25 = [("y01", "2024-12-12", "2025-01-01", "2025-01-31"), ("y02", "2025-01-12", "2025-02-01", "2025-02-28"), ("y03", "2025-02-09", "2025-03-01", "2025-03-31"),
       ("y04", "2025-03-12", "2025-04-01", "2025-04-30"), ("y05", "2025-04-11", "2025-05-01", "2025-05-31"), ("y06", "2025-05-12", "2025-06-01", "2025-06-30"),
       ("y07", "2025-06-11", "2025-07-01", "2025-07-31"), ("y08", "2025-07-12", "2025-08-01", "2025-08-31"), ("y09", "2025-08-12", "2025-09-01", "2025-09-30"),
       ("y10", "2025-09-11", "2025-10-01", "2025-10-31"), ("y11", "2025-10-12", "2025-11-01", "2025-11-30"), ("y12", "2025-11-11", "2025-12-01", "2025-12-31")]


def ms(day):
    return int(dt.datetime.combine(dt.date.fromisoformat(day), dt.time(), dt.timezone.utc).timestamp() * 1000)


def day_of(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).date().isoformat()


def put(path, data):
    open(path + ".tmp", "w", encoding="utf-8").write(data)
    os.replace(path + ".tmp", path)


def line(tag, lo, hi, lev, rows):
    rows.sort()
    start, days = ms(lo), (dt.date.fromisoformat(hi) - dt.date.fromisoformat(lo)).days + 1
    assert all(0 <= r[1] < days for r in rows), "trade outside the window"
    return dict(tag=tag, lo=lo, hi=hi, start_ms=start, days=days, lev=lev, n=len(rows), sum=round(sum(r[2] for r in rows), 6),
                t=[r[0] for r in rows], d=[r[1] for r in rows], v=[r[2] for r in rows], s=[r[3] for r in rows])


def save(page, out, name):
    root = f"{page}/data/equity"
    p = f"{root}/runs/{out['tag']}.json"
    put(p, json.dumps(out, ensure_ascii=False, separators=(",", ":"), allow_nan=False))
    lp = f"{root}/runs.json"
    lst = json.load(open(lp, encoding="utf-8")) if os.path.exists(lp) else []
    ent = dict(tag=out["tag"], name=name, v=int(os.path.getmtime(p) * 1000))
    ix = [i for i, e in enumerate(lst) if e["tag"] == out["tag"]]
    if ix:
        lst[ix[0]] = ent
    else:
        lst.append(ent)
    order = {"c5n": 0, "c5n-2025": 1, "c5n-2025-26": 2}      # the 2026 line stays first (the tab opens on it), then 2025, then both years
    lst.sort(key=lambda e: order.get(e["tag"], 9))
    put(lp, json.dumps(lst, ensure_ascii=False, separators=(",", ":")))
    print("equity %s: %d trades, Σ engine %+.6f $ × lev %d = %+.2f $, %s–%s (%d days)" % (out["tag"], out["n"], out["sum"], out["lev"], out["sum"] * out["lev"], out["lo"], out["hi"], out["days"]))


def y25(page, src):
    start, rows = ms("2025-01-01"), []
    for w, t0, lo, hi in W25:
        base = ms(t0)
        for r in csv.DictReader(open(f"{src}/y25/{w}/c5n/short-trades.csv")):
            ent = base + int(r["entry_ms"])
            if not (lo <= day_of(ent) <= hi):
                continue
            assert r["kind"] != "forced", ("forced exit at the window end", w, r["sym"])
            rows.append((base + int(r["exit_ms"]), (ent - start) // DAY, round(float(r["net"]), 6), int(r["kind"] == "stop")))
    save(page, line("c5n-2025", "2025-01-01", "2025-12-31", 5, rows), NAME + "01.01–31.12.2025")


def join(page):
    a, b = (json.load(open(f"{page}/data/equity/runs/{t}.json", encoding="utf-8")) for t in ("c5n-2025", "c5n"))
    assert a["lev"] == b["lev"] and a["hi"] < b["lo"]
    start = ms(a["lo"])
    rows = [(r["t"][i], r["d"][i] + (r["start_ms"] - start) // DAY, r["v"][i], r["s"][i]) for r in (a, b) for i in range(r["n"])]
    out = line("c5n-2025-26", a["lo"], b["hi"], a["lev"], rows)
    assert out["n"] == a["n"] + b["n"] and abs(out["sum"] - a["sum"] - b["sum"]) < 1e-5
    save(page, out, NAME + "01.01.2025–" + ".".join(reversed(b["hi"].split("-"))))


if __name__ == "__main__":
    page, mode = sys.argv[1:3]
    if mode == "y25":
        y25(page, sys.argv[3] if len(sys.argv) > 3 else "/data/tk928")
    else:
        join(page)
