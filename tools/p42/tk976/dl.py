#!/usr/bin/env python3
"""TK-976 (H-364): download the funding history missing from `.m42` (01–08.2026) and the premium index for extreme coin-months.

  python3 dl.py funding <out_dir>                 REST /fapi/v1/fundingRate (fundingTime, rate, markPrice) for every m42 / tick-store coin,
                                                   2025-12-01 … 2026-09-15 (overlap with m42 on both sides = a consistency check);
                                                   + data.binance.vision monthly fundingRate zips 2026-01 … 2026-08 (funding_interval_hours column).
  python3 dl.py premium <out_dir> <months.tsv>    data.binance.vision monthly premiumIndexKlines 1m for the listed (sym, YYYY-MM).
Weight: fundingRate shares 500 requests / 5 min / IP → ≥ 0,7 s between REST calls. Raw responses are kept (raw data is not deleted).
"""
import json
import os
import sys
import time
import urllib.error
import urllib.request

M42 = "/data/bars/m42"
TICKS = "/data/p42-tk599/tick-store"
T0 = int(os.environ.get("TK976_T0", 1764547200000))      # 2025-12-01 UTC
T1 = int(os.environ.get("TK976_T1", 1789430400000))      # 2026-09-15 UTC
REST = os.environ.get("TK976_REST", "rest")             # second pass: rest2 = 2026-11-01 … 2026-12-09 (the m42 block ends 24.11)
VISION = "https://data.binance.vision/data/futures/um/monthly"
MONTHS = [f"2026-{m:02d}" for m in range(1, 9)]


def get(url, tries=5):
    for k in range(tries):
        try:
            with urllib.request.urlopen(url, timeout=30) as r:
                return r.status, r.read()
        except urllib.error.HTTPError as e:
            if e.code in (404, 400):
                return e.code, e.read()
            if e.code in (418, 429):
                time.sleep(60)
        except Exception:
            time.sleep(2 + 3 * k)
    return -1, b""


def syms():
    s = {f[:-4] for f in os.listdir(M42) if f.endswith(".m42")}
    s |= {d for d in os.listdir(TICKS) if os.path.isdir(f"{TICKS}/{d}")}
    return sorted(s)


def funding(out):
    os.makedirs(f"{out}/{REST}", exist_ok=True)
    os.makedirs(f"{out}/vision", exist_ok=True)
    ss = syms()
    print("coins", len(ss), flush=True)
    import threading
    from concurrent.futures import ThreadPoolExecutor

    def vis(a):
        s, m = a
        z = f"{out}/vision/{s}-fundingRate-{m}.zip"
        if os.path.exists(z) or os.path.exists(z + ".404"):
            return
        st, body = get(f"{VISION}/fundingRate/{s}/{s}-fundingRate-{m}.zip")
        if st == 200:
            open(z, "wb").write(body)
        elif st == 404:
            open(z + ".404", "w").close()

    pool = ThreadPoolExecutor(8)
    th = threading.Thread(target=lambda: list(pool.map(vis, [(s, m) for s in ss for m in (MONTHS if REST == "rest" else [])])))
    th.start()
    for i, s in enumerate(ss):
        p = f"{out}/{REST}/{s}.json"
        if not os.path.exists(p):
            rows, t, st = [], T0, 0
            while t < T1:
                st, body = get(f"https://fapi.binance.com/fapi/v1/fundingRate?symbol={s}&startTime={t}&endTime={T1}&limit=1000")
                time.sleep(0.7)
                if st != 200:
                    break
                r = json.loads(body)
                rows += r
                if len(r) < 1000:
                    break
                t = r[-1]["fundingTime"] + 1
            json.dump({"status": st, "rows": rows}, open(p + ".tmp", "w"))
            os.replace(p + ".tmp", p)
        if i % 50 == 0:
            print(i, s, flush=True)
    th.join()
    print("done", flush=True)


def premium(out, lst):
    os.makedirs(f"{out}/premium", exist_ok=True)
    n = 0
    for line in open(lst):
        s, m = line.split()
        z = f"{out}/premium/{s}-1m-{m}.zip"
        if os.path.exists(z) or os.path.exists(z + ".404"):
            continue
        st, body = get(f"{VISION}/premiumIndexKlines/{s}/1m/{s}-1m-{m}.zip")
        if st == 200:
            open(z, "wb").write(body)
        elif st == 404:          # current / last month: daily files only
            got = 0
            import calendar
            y, mm = map(int, m.split("-"))
            for d in range(1, calendar.monthrange(y, mm)[1] + 1):
                zd = f"{out}/premium/{s}-1m-{m}-{d:02d}.zip"
                if os.path.exists(zd):
                    got += 1
                    continue
                st2, b2 = get(f"https://data.binance.vision/data/futures/um/daily/premiumIndexKlines/{s}/1m/{s}-1m-{m}-{d:02d}.zip")
                if st2 == 200:
                    open(zd, "wb").write(b2)
                    got += 1
            if not got:
                open(z + ".404", "w").close()
        n += 1
        if n % 50 == 0:
            print(n, s, m, flush=True)
    print("done", n, flush=True)


if __name__ == "__main__":
    if sys.argv[1] == "funding":
        funding(sys.argv[2])
    else:
        premium(sys.argv[2], sys.argv[3])
