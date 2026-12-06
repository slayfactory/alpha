#!/usr/bin/env python3
"""TK-904 step 2: P-42 monthly engine windows from the S3 listing — universe, aggTrades tree, tick-store view (the minute cache is `bars-ref`, run25.sh).

  python3 win25.py build <listing files.tsv> <root> [--within <symbols file>] <name>:<T0>:<lo>:<hi> …        (srv, stdlib)
    --within: universe ∩ that list (the 2026 windows: c539 = /data/p42-tk621/universe/symbols-crypto.txt, TK-700; the 2025 windows: none — c539 is the 2026 list,
              applying it to 2025 would drop the coins delisted before 2026, survivorship; rule of TK-898)
    <root>/<name>/symbols.txt   universe = crypto contracts with an aggTrades file on ≥ 1 day of lo … hi (rule TK-621; TradFi list /data/p42-tk695/tradfi.txt excluded)
    <root>/<name>/aggtrades/<SYM>/<SYM>-aggTrades-<day>.zip   symlinks for every listed day T0 … hi of the universe coins (2026 windows: the same day range)
    <root>/ticks/<SYM>/<SYM>-<day>.tk   symlinks into the tick store holding that day (/data/tk901/tick-store ≤ 2025-12-11, /data/p42-tk599/tick-store after)
  Every link must resolve: a listed coin-day without a zip stub or without a .tk is counted and printed (the run refuses on > 0, run25.sh).
  Zip sources, first hit: /data/tk901/aggtrades (TK-901, 2024-12-12 … 2025-12-11), /data/p42-tk695/<mon>/dl/aggtrades (2025-12-12 on, TK-695 chain).
"""
import collections
import datetime as dt
import glob
import json
import os
import sys

TRADFI = set(open("/data/p42-tk695/tradfi.txt").read().split())
ZIPS = ["/data/tk901/aggtrades"] + sorted(glob.glob("/data/p42-tk695/*/dl/aggtrades"))
TICKS = ["/data/tk901/tick-store", "/data/p42-tk599/tick-store"]


def days(a, b):
    d, e = dt.date.fromisoformat(a), dt.date.fromisoformat(b)
    while d <= e:
        yield d.isoformat()
        d += dt.timedelta(days=1)


def link(src, dst):
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    if os.path.islink(dst):
        if os.readlink(dst) == src:
            return
        os.unlink(dst)
    os.symlink(src, dst)


def main(listing, root, specs, within=None):
    agg = collections.defaultdict(set)
    for ln in open(listing):
        k, s, d, *_ = ln.rstrip("\n").split("\t")
        if k == "aggTrades" and s not in TRADFI:
            agg[s].add(d)
    summ = {}
    for spec in specs:
        name, t0, lo, hi = spec.split(":")
        w = f"{root}/{name}"
        uni = sorted(s for s in agg if any(lo <= d <= hi for d in agg[s]) and (within is None or s in within))
        os.makedirs(w, exist_ok=True)
        open(f"{w}/symbols.txt", "w").write(",".join(uni) + "\n")
        nz = nt = 0
        miss_zip, miss_tk = [], []
        for s in uni:
            for d in days(t0, hi):
                if d not in agg[s]:
                    continue
                f = f"{s}-aggTrades-{d}.zip"
                src = next((f"{z}/{s}/{f}" for z in ZIPS if os.path.exists(f"{z}/{s}/{f}")), None)
                if src is None:
                    miss_zip.append((s, d))
                    continue
                link(src, f"{w}/aggtrades/{s}/{f}")
                nz += 1
                tk = next((f"{t}/{s}/{s}-{d}.tk" for t in TICKS if os.path.exists(f"{t}/{s}/{s}-{d}.tk")), None)
                if tk is None:
                    miss_tk.append((s, d))
                    continue
                link(tk, f"{root}/ticks/{s}/{s}-{d}.tk")
                nt += 1
        summ[name] = dict(t0=t0, lo=lo, hi=hi, coins=len(uni), zips=nz, ticks=nt, miss_zip=len(miss_zip), miss_tk=len(miss_tk), miss_zip_ex=miss_zip[:5], miss_tk_ex=miss_tk[:5])
        print(name, json.dumps(summ[name]), flush=True)
    json.dump(summ, open(f"{root}/build-{'-'.join(s.split(':')[0] for s in specs)}.json", "w"), indent=1)


if __name__ == "__main__":
    if len(sys.argv) < 5 or sys.argv[1] != "build":
        sys.exit(__doc__)
    a = sys.argv[4:]
    w = None
    if a[0] == "--within":
        w = set(open(a[1]).read().replace(",", " ").split())
        a = a[2:]
    main(sys.argv[2], sys.argv[3], a, w)
