#!/usr/bin/env python3
"""TK-899 (B2, В-258): merge window minute caches (full `.b42`, 80-day grids from each window's T0) into one store `<store>/<SYM>.m42`
(every coin-day once, funding rows once) + per window a directory of references `<out>/<w>/<SYM>.b42` (`B42\\x02`, tools/p42/bars42.py).

  python3 bars_merge.py --store DIR --out DIR [--keep FILE ...] [--jobs 4] [--level 19] W:T0:CACHE ...

A coin-day present (any open ≠ 0) in several windows must be identical, as must funding rows of the same minute (else: stop). A window's reference
cuts bars at the window's data end (the last day with any minute bar over all its coins) and funding at its own last row, so reading it gives
the window's old file; every reference is checked here against the old file bytes (Python reader). --keep: universe lists — coins in none of
them are dropped. 2025 / new windows: `breakout convert` their klines into a full `.b42` cache, then run this with all windows again."""
import argparse
import datetime as dt
import os
import shutil
import sys
from multiprocessing import Pool

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bars42 as B  # noqa: E402

D = B.D


def ms(day):
    return int(dt.datetime.fromisoformat(day).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def coin(job):
    sym, wins, store, level = job
    days, fund, last = {}, {}, {}
    for w, t0, cache in wins:
        n, cols, fr = B.load_full(f"{cache}/{sym}.b42")
        t0d, t0m = t0 // 86_400_000, t0 // 60000
        live = cols[0].reshape(-1, D).any(axis=1)
        for gd in np.nonzero(live)[0]:
            d = int(t0d + gd)
            blk = np.ascontiguousarray(cols[:, gd * D:(gd + 1) * D])
            if d in days:
                assert (days[d] == blk).all(), f"{sym} day {d}: windows differ"
            else:
                days[d] = blk
        lm = -1
        for m, r, k in fr:
            a = t0m + m
            assert fund.setdefault(a, (r, k)) == (r, k), f"{sym} funding {a}: windows differ"
            lm = max(lm, a)
        last[w] = lm
    chunks = [(d, B.encode_day(days[d], level)) for d in sorted(days)]
    p = f"{store}/{sym}.m42"
    with open(p + ".tmp", "wb") as f:
        f.write(B.store_bytes(chunks, [(m, *fund[m]) for m in sorted(fund)]))
    os.replace(p + ".tmp", p)
    return sym, last, len(chunks), sum(len(z) for _, z in chunks)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--store", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--keep", nargs="*", default=[])
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--level", type=int, default=19)
    ap.add_argument("wins", nargs="+")
    a = ap.parse_args()
    wins = []
    for s in a.wins:
        w, t0, cache = s.split(":", 2)
        wins.append((w, ms(t0), os.path.realpath(cache)))
    keep = set()
    for f in a.keep:
        keep |= {x.strip() for x in open(f).read().replace(",", "\n").split() if x.strip()}
    have = {w: sorted(f[:-4] for f in os.listdir(c) if f.endswith(".b42")) for w, _, c in wins}
    syms = sorted({s for v in have.values() for s in v})
    drop = [s for s in syms if keep and s not in keep]
    syms = [s for s in syms if s not in drop]
    # window data end: the last grid day with any minute bar over its coins
    end = {}
    for w, t0, c in wins:
        e = -1
        for s in have[w]:
            n, cols, _ = B.load_full(f"{c}/{s}.b42")
            live = np.nonzero(cols[0].reshape(-1, D).any(axis=1))[0]
            if len(live):
                e = max(e, int(live[-1]))
        end[w] = t0 + (e + 1) * 86_400_000
        print(w, "data end", dt.datetime.fromtimestamp(end[w] / 1000, dt.timezone.utc).date() - dt.timedelta(days=1), "coins", len(have[w]), flush=True)
    os.makedirs(a.store, exist_ok=True)
    jobs = [(s, [(w, t0, c) for w, t0, c in wins if s in have[w]], a.store, a.level) for s in syms]
    last, nchunk, zb = {}, 0, 0
    with Pool(a.jobs) as pool:
        for i, (s, lw, nc, z) in enumerate(pool.imap_unordered(coin, jobs), 1):
            last[s], nchunk, zb = lw, nchunk + nc, zb + z
            if i % 50 == 0:
                print("coins", i, "of", len(jobs), "chunks", nchunk, "MB", round(zb / 1e6), flush=True)
    bad = 0
    for w, t0, c in wins:
        o = f"{a.out}/{w}"
        shutil.rmtree(o, ignore_errors=True)
        os.makedirs(o)
        for f in os.listdir(c):
            if not f.endswith(".b42") and os.path.isfile(f"{c}/{f}"):
                shutil.copy2(f"{c}/{f}", o)      # tick-sizes.csv etc.
        for s in have[w]:
            if s in drop:
                continue
            r = f"{o}/{s}.b42"
            with open(f"{c}/{s}.b42", "rb") as f:
                n0 = int.from_bytes(f.read(8)[4:8], "little")
            with open(r, "wb") as f:
                f.write(B.ref_bytes(n0, t0, end[w], last[s][w], os.path.realpath(f"{a.store}/{s}.m42")))
            n, cols, fr = B.load_full(r)
            if B.full_bytes(n, cols, fr) != open(f"{c}/{s}.b42", "rb").read():
                bad += 1
                print("MISMATCH", w, s, flush=True)
        print(w, "refs", len([s for s in have[w] if s not in drop]), "dropped", len([s for s in have[w] if s in drop]), flush=True)
    print("coins", len(syms), "dropped", len(drop), drop, "chunks", nchunk, "store MB", round(zb / 1e6), "mismatches", bad)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
