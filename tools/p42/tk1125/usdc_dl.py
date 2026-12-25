#!/usr/bin/env python3
# Glue: downloads the public daily aggTrades zips of the USDC perpetuals (TK-1125 H-564) and lists the contracts; every number is computed by `alpha-look usdcpair`.
"""usdc_dl.py <tape dir> <contracts.tsv> — on srv. Days 2026-10-01 … 2026-12-18; stops on any refusal (403, 429, an empty or short body)."""

import json
import os
import re
import sys
import time
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor

LIST = "https://s3-ap-northeast-1.amazonaws.com/data.binance.vision"
FILES = "https://data.binance.vision"
AGG = "data/futures/um/daily/aggTrades/"
STORE = "/data/p42-tk599/tick-store"
FIRST, LAST = "2026-10-01", "2026-12-18"
CAP = 6 * 10**9


def get(url):
    for attempt in (1, 2, 3):
        try:
            with urllib.request.urlopen(url, timeout=120) as r:
                body = r.read()
            if not body:
                raise SystemExit(f"STOP: empty answer {url}")
            return body
        except urllib.error.HTTPError as e:
            # a server fault (5xx) is tried again; 403, 429 and the rest are a refusal
            if e.code < 500 or attempt == 3:
                raise SystemExit(f"STOP: HTTP {e.code} {url}")
            print(f"HTTP {e.code}, again: {url}", flush=True)
            time.sleep(10 * attempt)
        except (urllib.error.URLError, TimeoutError, ConnectionError) as e:
            if attempt == 3:
                raise SystemExit(f"STOP: {e} {url}")
            time.sleep(3)


def listing(prefix, delim=""):
    marker, out = "", []
    while True:
        x = get(f"{LIST}?prefix={prefix}&marker={marker}{delim}").decode()
        keys = re.findall(r"<Contents><Key>([^<]+)</Key>(?:(?!</Contents>).)*?<Size>(\d+)</Size>", x)
        dirs = re.findall(r"<Prefix>([^<]+/)</Prefix>", x)
        out += [(k, int(s)) for k, s in keys] + [(d, 0) for d in dirs if d != prefix]
        if "<IsTruncated>true</IsTruncated>" not in x:
            return out
        nm = re.search(r"<NextMarker>([^<]+)</NextMarker>", x)
        marker = nm.group(1) if nm else out[-1][0]


def days_of(sym):
    got = []
    for key, size in listing(f"{AGG}{sym}/{sym}-aggTrades-2026-1"):
        m = re.search(r"-(2026-\d\d-\d\d)\.zip$", key)
        if m and FIRST <= m.group(1) <= LAST:
            got.append((m.group(1), key, size))
    return got


def main():
    tape, table = sys.argv[1], sys.argv[2]
    os.makedirs(tape, exist_ok=True)
    info = {s["symbol"]: s for s in json.loads(get("https://fapi.binance.com/fapi/v1/exchangeInfo"))["symbols"]}
    names = {d.rstrip("/").rsplit("/", 1)[-1] for d, _ in listing(AGG, "&delimiter=/")}
    usdc = sorted({n for n in names if n.endswith("USDC")} | {n for n, s in info.items() if s["quoteAsset"] == "USDC" and "_" not in n})
    rows, jobs = [], []
    for sym in usdc:
        s, twin = info.get(sym), sym[:-4] + "USDT"
        t = info.get(twin)
        kind = s["underlyingType"] if s else (t["underlyingType"] if t else "?")
        tick = next((f["tickSize"] for f in s["filters"] if f["filterType"] == "PRICE_FILTER"), "0") if s else "0"
        days = days_of(sym)
        stored = sum(1 for d, _, _ in days if os.path.exists(f"{STORE}/{twin}/{twin}-{d}.tk"))
        cause = "ok"
        if kind not in ("COIN", "?"):
            cause = f"not a coin ({kind}), B-175"
        elif not days:
            cause = "no file in the days"
        elif kind == "?":
            cause = "files in the days but unknown to the exchange info"
        elif stored == 0:
            cause = "no USDT tape in the tick store"
        rows.append([sym, twin, kind, tick, s["onboardDate"] if s else 0, t["onboardDate"] if t else 0, s["status"] if s else "gone", len(days), stored, cause])
        if cause == "ok":
            jobs += [(sym, key, size) for _, key, size in days]
    total = sum(j[2] for j in jobs)
    with open(table, "w") as f:
        f.write("usdc\tusdt\tkind\ttick\tusdc_onboard_ms\tusdt_onboard_ms\tstatus\tdays_archive\tdays_usdt_store\tcause\n")
        f.writelines("\t".join(map(str, r)) + "\n" for r in rows)
    print(f"contracts {len(rows)}, kept {sum(r[-1] == 'ok' for r in rows)}, files {len(jobs)}, {total / 1e9:.2f} GB")
    if total > CAP:
        raise SystemExit(f"STOP: {total / 1e9:.2f} GB is over the 6 GB cap")

    def one(job):
        sym, key, size = job
        path = f"{tape}/{sym}/{key.rsplit('/', 1)[-1]}"
        if os.path.exists(path) and os.path.getsize(path) == size:
            return
        body = get(f"{FILES}/{key}")
        if len(body) != size:
            raise SystemExit(f"STOP: {key}: {len(body)} of {size} bytes")
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path + ".part", "wb") as f:
            f.write(body)
        os.replace(path + ".part", path)

    t0 = time.time()
    with ThreadPoolExecutor(8) as ex:
        for _ in ex.map(one, jobs):
            pass
    print(f"fetched in {time.time() - t0:.0f} s")
    print("liquidationSnapshot um:", len(listing("data/futures/um/daily/liquidationSnapshot/BTCUSDC/")), "keys")


if __name__ == "__main__":
    main()
