#!/usr/bin/env python3
# Glue: downloads Binance's public premiumIndexKlines 1m zips (October, November monthly; 1 - 18 December daily) for every coin of the rates file, checksums them, keeps the zips; no number rests on this script (Rust reads the zips).
"""usage: funding_premium_fetch.py <rates.tsv> <out_dir>"""
import concurrent.futures as cf
import hashlib
import os
import sys
import urllib.error
import urllib.parse
import urllib.request

BASE = "https://data.binance.vision/data/futures/um"


def get(url):
    for i in range(5):
        try:
            with urllib.request.urlopen(urllib.parse.quote(url, safe=":/"), timeout=60) as r:
                return r.read()
        except urllib.error.HTTPError as e:
            if e.code == 404:
                return None
        except Exception:
            pass
    raise RuntimeError(url)


def one(job, out):
    sym, kind, tag = job
    name = f"{sym}-1m-{tag}.zip"
    to = os.path.join(out, name)
    if os.path.exists(to):
        return "have"
    url = f"{BASE}/{kind}/premiumIndexKlines/{sym}/1m/{name}"
    body = get(url)
    if body is None:
        return "none"
    want = get(url + ".CHECKSUM")
    if want is None or want.split()[0].decode() != hashlib.sha256(body).hexdigest():
        raise RuntimeError(f"checksum {url}")
    with open(to + ".part", "wb") as f:
        f.write(body)
    os.rename(to + ".part", to)
    return "got"


def main():
    rates, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    syms = sorted({l.split("\t")[0] for l in open(rates) if l.strip()})
    jobs = [(s, "monthly", m) for s in syms for m in ("2026-10", "2026-11")]
    jobs += [(s, "daily", f"2026-12-{d:02d}") for s in syms for d in range(1, 19)]
    count = {}
    with cf.ThreadPoolExecutor(32) as ex:
        for r in ex.map(lambda j: one(j, out), jobs):
            count[r] = count.get(r, 0) + 1
    print(len(syms), "coins", count)


if __name__ == "__main__":
    main()
