#!/usr/bin/env python3
"""TK-946 step 1 (srv, read-only on the stores): market-regime inputs for the causal per-trade regime flags.

  python extract.py bars  <m42 dir> <out.npz>          hourly close + hourly quote volume of every coin of the merged minute store (TK-899 `.m42`)
  python extract.py fund  <syms.txt> <out dir>         Binance USDT-M funding history (public REST fapi/v1/fundingRate), 2024-12-01 … 2026-12-06
  python extract.py oi    <out dir> SYM [SYM …]        data.binance.vision daily metrics zips (5-min OI value, long / short ratios) 2024-12-01 … 2026-12-05

Hour k = [T0 + k h, T0 + (k + 1) h); its close = the close of the last minute with a bar (o != 0) in the hour, else NaN.
"""
import datetime as dt
import json
import os
import sys
import time
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor

T0_MS = 1733011200000          # 2024-12-01 00:00 UTC
END_MS = 1765065600000 + 365 * 86400000  # 2026-12-07 00:00 UTC
NH = (END_MS - T0_MS) // 3600000


def bars(src, out):
    import numpy as np
    sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
    import bars42
    syms = sorted(f[:-4] for f in os.listdir(src) if f.endswith(".m42"))
    C = np.full((len(syms), NH), np.nan, np.float32)
    Q = np.zeros((len(syms), NH), np.float32)
    d0 = T0_MS // 86400000
    for i, s in enumerate(syms):
        b, days, _ = bars42.read_store(f"{src}/{s}.m42")
        for d, off, ln in days:
            k = d - d0
            if k < 0 or (k + 1) * 24 > NH:
                continue
            m = bars42.decode_day(b[off:off + ln])
            o, c, q = m[0].reshape(24, 60), m[3].reshape(24, 60), m[4].reshape(24, 60)
            ok = o != 0
            last = np.where(ok.any(1), 59 - np.argmax(ok[:, ::-1], 1), -1)
            cl = np.where(last >= 0, c[np.arange(24), np.maximum(last, 0)] / 1e8, np.nan)
            C[i, k * 24:(k + 1) * 24] = cl
            Q[i, k * 24:(k + 1) * 24] = (q / 1e5).sum(1)  # qv is per minute (delta-coded in the chunk)
        if i % 50 == 0:
            print(f"{i + 1}/{len(syms)} {s} {len(days)} days", flush=True)
    np.savez_compressed(out, syms=np.array(syms), close=C, qv=Q, t0=T0_MS)
    print(f"done {len(syms)} coins, {NH} hours", flush=True)


def get(url, tries=6, js=True):
    err = None
    for k in range(tries):
        try:
            with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "alpha-research"}), timeout=30) as r:
                return json.load(r) if js else r.read()
        except urllib.error.HTTPError as e:
            if e.code in (400, 404):
                return None
            err = e
        except Exception as e:  # noqa: BLE001 — network / limit: retry with a pause
            err = e
        time.sleep(2.0 * (k + 1))
    raise RuntimeError(f"{url}: {err}")


def fund(symfile, out):
    os.makedirs(out, exist_ok=True)
    syms = [x.strip() for x in open(symfile) if x.strip()]
    for i, s in enumerate(syms):
        p = f"{out}/{s}.tsv"
        if os.path.exists(p):
            continue
        rows, cur = {}, T0_MS
        while cur < END_MS:
            r = get(f"https://fapi.binance.com/fapi/v1/fundingRate?symbol={urllib.parse.quote(s)}&startTime={cur}&endTime={END_MS - 1}&limit=1000")
            time.sleep(0.25)
            if not r:
                break
            for x in r:
                rows[int(x["fundingTime"])] = x["fundingRate"]
            if len(r) < 1000:
                break
            cur = int(r[-1]["fundingTime"]) + 1
        with open(p + ".tmp", "w") as f:
            for t in sorted(rows):
                f.write(f"{t}\t{rows[t]}\n")
        os.rename(p + ".tmp", p)
        if i % 50 == 0:
            print(f"{i + 1}/{len(syms)} {s} {len(rows)} rows", flush=True)
    print("fund done", flush=True)


def oi(out, syms):
    base = "https://data.binance.vision/data/futures/um/daily/metrics"
    jobs = []
    d = dt.date(2024, 12, 1)
    while d <= dt.date(2026, 12, 5):
        for s in syms:
            jobs.append((s, d.isoformat()))
        d += dt.timedelta(days=1)

    def one(j):
        s, day = j
        fn = f"{s}-metrics-{day}.zip"
        os.makedirs(f"{out}/{s}", exist_ok=True)
        p = f"{out}/{s}/{fn}"
        if os.path.exists(p):
            return "have"
        b = get(f"{base}/{s}/{fn}", js=False)
        if b is None:
            return "404"
        open(p + ".part", "wb").write(b)
        os.replace(p + ".part", p)
        return "ok"
    from collections import Counter
    with ThreadPoolExecutor(6) as ex:
        c = Counter(ex.map(one, jobs))
    print("oi done", dict(c), flush=True)


def fundv(symfile, out):
    """the same funding rows from data.binance.vision monthly / daily fundingRate zips (no REST rate limit); skips coins already fetched."""
    import csv as _csv
    import io as _io
    import zipfile as _zf
    os.makedirs(out, exist_ok=True)
    syms = [x.strip() for x in open(symfile) if x.strip() and not os.path.exists(f"{out}/{x.strip()}.tsv")]
    mons = [f"{y}-{m:02d}" for y in (2024, 2025, 2026) for m in range(1, 13) if "2024-12" <= f"{y}-{m:02d}" <= "2026-11"]
    base = "https://data.binance.vision/data/futures/um"

    def one(s):
        rows = {}
        for mo in mons:
            b = get(f"{base}/monthly/fundingRate/{s}/{s}-fundingRate-{mo}.zip", js=False)
            if b is None:
                continue
            with _zf.ZipFile(_io.BytesIO(b)) as z:
                for nm in z.namelist():
                    for r in _csv.DictReader(_io.TextIOWrapper(z.open(nm), encoding="utf-8")):
                        rows[int(r["calc_time"])] = r["last_funding_rate"]
        # December 2026 (no monthly file yet): REST, one call
        r = get(f"https://fapi.binance.com/fapi/v1/fundingRate?symbol={urllib.parse.quote(s)}&startTime=1796083200000&limit=1000")
        for x in r or []:
            rows[int(x["fundingTime"])] = x["fundingRate"]
        with open(f"{out}/{s}.tsv.tmp", "w") as f:
            for t in sorted(rows):
                f.write(f"{t}\t{rows[t]}\n")
        os.rename(f"{out}/{s}.tsv.tmp", f"{out}/{s}.tsv")
        return len(rows)
    with ThreadPoolExecutor(6) as ex:
        for i, n in enumerate(ex.map(one, syms)):
            if i % 50 == 0:
                print(f"{i + 1}/{len(syms)} {n} rows", flush=True)
    print("fundv done", flush=True)


if __name__ == "__main__":
    {"bars": lambda: bars(sys.argv[2], sys.argv[3]), "fund": lambda: fund(sys.argv[2], sys.argv[3]), "oi": lambda: oi(sys.argv[2], sys.argv[3:]), "fundv": lambda: fundv(sys.argv[2], sys.argv[3])}[sys.argv[1]]()
