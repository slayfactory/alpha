#!/usr/bin/env python3
"""TK-927: Binance archive bookDepth (bands ±0,2 / ±1 % of the mid, ≈ 30 s snapshots) + the tape around every event of events.py.

  python3 book.py fetch   <events.csv> <zipdir> [jobs]     bookDepth zips of the event day and the day before (24 h normal); reuses /data/tk875/book/zip
  python3 book.py extract <events.csv> <zipdir> <out.jsonl> [jobs]

Per event (t = signal / touch, ms UTC), json line:
  snaps  — [[dt_s, a02, a1, b02, b1], ...] every snapshot with t − 90 s ≤ ts ≤ t + 90 s; bands in $ notional, NOT cumulative:
           a02 = asks 0…0,2 % above the mid, a1 = asks 0,2…1 % above, b02 / b1 the same below (bids). Binance publishes only the
           cumulative depth at ±(0,2) / 1 / 2 / 3 / 4 / 5 %; the ±0,2 % row exists only from mid-January 2026 (first seen 15.01.2026):
           before it a02 / b02 are null and a1 / b1 hold the whole 0…1 % — one band per side.
  norm   — the coin's own median of each band over the snapshots of [t − 24 h, t − 60 s] (its normal; null where the band does not exist),
           n_norm = their count; norm_tot — the same for asks ≤ 1 % and bids ≤ 1 %.
  px     — tape [[dt_ms, price], ...] (ticks, at most one per 250 ms: last + low + high of the bucket) in [t − 60 s, t + 60 s]; ref = last price ≤ t.
  touch events: t is moved to the ms of the lowest trade of the pivot minute (tick store), `t_min` keeps the minute.
Ticks: /data/tk901/tick-store (≤ 11.12.2025) / /data/p42-tk599/tick-store (`tk911/tick.py::Tape`).
"""
import csv
import datetime as dt
import io
import json
import os
import sys
import urllib.parse
import urllib.request
import zipfile
from concurrent.futures import ThreadPoolExecutor
from multiprocessing import Pool

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, os.path.join(HERE, "..", "tk911"))
sys.path.insert(0, os.path.join(HERE, "..", "tk908"))

URL = "https://data.binance.vision/data/futures/um/daily/bookDepth/{s}/{s}-bookDepth-{d}.zip"
OLD = "/data/tk875/book/zip"
DAY = 86_400_000
PRE, POST, WIN = 90_000, 90_000, 60_000


def day_of(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).date().isoformat()


def prev(d):
    return (dt.date.fromisoformat(d) - dt.timedelta(days=1)).isoformat()


def events(path):
    return list(csv.DictReader(open(path)))


def need(evs):
    out = set()
    for e in evs:
        t = int(e["t_ms"])
        for d in {day_of(t - DAY), day_of(t), day_of(t + POST)}:
            out.add((e["sym"], d))
    return sorted(out)


def zpath(zipdir, s, d):
    o = f"{OLD}/{s}/{s}-bookDepth-{d}.zip"
    return o if os.path.exists(o) else f"{zipdir}/{s}/{s}-bookDepth-{d}.zip"


def fetch(evs_path, zipdir, jobs=8):
    todo = [(s, d) for s, d in need(events(evs_path)) if not os.path.exists(zpath(zipdir, s, d)) and not os.path.exists(f"{zipdir}/{s}/{s}-bookDepth-{d}.404")]

    def one(sd):
        s, d = sd
        os.makedirs(f"{zipdir}/{s}", exist_ok=True)
        p = f"{zipdir}/{s}/{s}-bookDepth-{d}.zip"
        try:
            with urllib.request.urlopen(URL.format(s=urllib.parse.quote(s), d=d), timeout=60) as r:
                b = r.read()
            with open(p + ".tmp", "wb") as f:
                f.write(b)
            os.replace(p + ".tmp", p)
            return "ok"
        except urllib.error.HTTPError as e:
            if e.code == 404:
                open(p[:-4] + ".404", "w").close()
                return "404"
            return f"err {e.code}"
        except Exception as e:  # noqa: BLE001 — network errors are counted and retried by a re-run
            return f"err {type(e).__name__}"

    with ThreadPoolExecutor(jobs) as ex:
        res = list(ex.map(one, todo))
    print(f"needed {len(need(events(evs_path)))} coin-days, fetched now {len(todo)}: " + ", ".join(f"{k} {res.count(k)}" for k in sorted(set(res))))


def read_zip(p):
    """{ts_ms: {pct: notional}} of one coin-day."""
    out = {}
    try:
        with zipfile.ZipFile(p) as z:
            txt = z.read(z.namelist()[0]).decode()
    except (FileNotFoundError, zipfile.BadZipFile):
        return out
    for ln in io.StringIO(txt):
        c = ln.rstrip().split(",")
        if len(c) < 4 or c[0] == "timestamp":
            continue
        t = int(dt.datetime.fromisoformat(c[0]).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
        out.setdefault(t, {})[round(float(c[1]), 2)] = float(c[3])  # 2025 files write «-1», 2026 «-1.00»
    return out


def bands(m):
    """cumulative ±0,2 / ±1 % -> (a02, a1, b02, b1); without the ±0,2 rows (before mid-January 2026) -> (None, a≤1, None, b≤1); None if ±1 % is missing."""
    if 1.0 not in m or -1.0 not in m:
        return None
    if 0.2 in m and -0.2 in m:
        return m[0.2], m[1.0] - m[0.2], m[-0.2], m[-1.0] - m[-0.2]
    return None, m[1.0], None, m[-1.0]


ZIPDIR = None


def one_coin(arg):
    sym, evs = arg
    import tick  # tk911/tick.py (ticks reader)
    tape = tick.Tape("fut", sym)
    cache = {}

    def snaps(d):
        if d not in cache:
            cache[d] = read_zip(zpath(ZIPDIR, sym, d))
        return cache[d]

    out = []
    for e in evs:
        t = int(e["t_ms"])
        rec = dict(e)
        if e["ev"] == "touch":  # the ms of the lowest trade of the pivot minute
            x = tape.span(t, t + 60_000)
            rec["t_min"] = t
            if x is not None and len(x[0]):
                t = int(x[0][int(np.argmin(x[1]))])
        rec["t_ms"] = t
        allm = {}
        for d in sorted({day_of(t - DAY), day_of(t), day_of(t + POST)}):
            allm.update(snaps(d))
        ts = np.array(sorted(allm), dtype=np.int64)
        win = [(int(k), bands(allm[k])) for k in ts[(ts >= t - PRE) & (ts <= t + POST)]]
        rec["snaps"] = [[round((k - t) / 1000, 1), *[None if v is None else round(v) for v in b]] for k, b in win if b is not None]
        nb = [bands(allm[k]) for k in ts[(ts >= t - DAY) & (ts <= t - WIN)]]
        nb = [b for b in nb if b is not None]
        rec["n_norm"] = len(nb)
        fine = np.array([b for b in nb if b[0] is not None], dtype=float).reshape(-1, 4)
        rec["norm"] = [round(float(np.median(fine[:, i]))) for i in range(4)] if len(fine) else None
        tot = np.array([(b[1] + (b[0] or 0), b[3] + (b[2] or 0)) for b in nb], dtype=float).reshape(-1, 2)
        rec["norm_tot"] = [round(float(np.median(tot[:, 0]))), round(float(np.median(tot[:, 1])))] if len(tot) else None  # asks ≤ 1 %, bids ≤ 1 %
        x = tape.span(t - WIN, t + WIN + 1)
        if x is None or not len(x[0]):
            rec["px"], rec["ref"] = None, None
        else:
            tt, pp = x[0], x[1] / 1e8
            i = np.searchsorted(tt, t, "right") - 1
            rec["ref"] = float(pp[i]) if i >= 0 else float(pp[0])
            px, b = [], (tt - (t - WIN)) // 250
            for k in np.unique(b):
                m = b == k
                ti, pi = tt[m], pp[m]
                for j in sorted({int(np.argmin(pi)), int(np.argmax(pi)), len(pi) - 1}):
                    px.append([int(ti[j] - t), float(pi[j])])
            rec["px"] = px
        out.append(rec)
    return out


def extract(evs_path, zipdir, out, jobs=6):
    global ZIPDIR
    ZIPDIR = zipdir
    by = {}
    for e in events(evs_path):
        by.setdefault(e["sym"], []).append(e)
    with Pool(jobs) as p, open(out, "w") as fo:
        n = 0
        for recs in p.imap_unordered(one_coin, sorted(by.items())):
            for r in recs:
                fo.write(json.dumps(r) + "\n")
                n += 1
    print(f"{n} events written")


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "fetch":
        fetch(sys.argv[2], sys.argv[3], int(sys.argv[4]) if len(sys.argv) > 4 else 8)
    elif cmd == "extract":
        extract(sys.argv[2], sys.argv[3], sys.argv[4], int(sys.argv[5]) if len(sys.argv) > 5 else 6)
