#!/usr/bin/env python3
"""TK-912 (H19): spot / futures $ volume ratio over the closed 24 h before the signal minute, for every key of the dump rows (TK-911 PS-1188 definition, its code reused).

  python3 ratio.py <tk911 dir with spot.py> <rows-2025.csv> <rows-2026.csv> <out.csv> [<tk911 feat.csv> for the gate]

sp12_24h = spot quote $ volume / futures quote $ volume over the minutes [t − 1440, t), t = the signal minute (sig_ms // 60000 from the window T0).
Spot = the TK-907 daily 1m klines zips read by TK-911 `parse_zip` (open time µs → ms from 01.01.2025); futures = the window minute cache (`bars42`).
listed = the coin has a Binance spot pair (map.tsv) with aggTrades on the signal day (TK-911 rule); nodata = no spot bar in the 24 h; ratio undefined when futures $ = 0.
Gate: equal to the TK-911 feat.csv value on every key both define (relative 1e-9). µs check: spot / futures close at the signal minute, 2024-12 vs 2025+ days.
"""
import collections
import csv
import datetime as dt
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, os.path.join(HERE, "..", "tk908"))
import bars42 as B  # noqa: E402
import nested as N  # noqa: E402

KL = "/data/spot/klines"
D = 1440


def day_iso(d):
    return (dt.date(1970, 1, 1) + dt.timedelta(days=d)).isoformat()


def main():
    sys.path.insert(0, sys.argv[1])
    import spot as SP  # TK-911 (read-only copy of its branch file)
    rows = [r for p in sys.argv[2:4] for r in csv.DictReader(open(p))]
    out = sys.argv[4]
    gate = sys.argv[5] if len(sys.argv) > 5 else None
    mp = SP.spot_map()
    days = collections.defaultdict(set)
    for line in open(SP.FILES):
        k, p, d = line.split("\t")[:3]
        if k == "aggTrades":
            days[p].add(d)
    t0 = {w: t for _, w, t, *_ in N.windows()}
    cache = {w: c for _, w, _, _, _, _, c in N.windows()}
    keys = sorted({(r["year"], r["w"], r["sym"], int(r["sig"]), int(r["sig_abs"])) for r in rows})
    zmemo, fmemo, res = {}, {}, []
    chk = collections.defaultdict(list)
    for year, w, sym, sig, sabs in keys:
        sp, mult = mp.get(sym, ("-", 1))
        sday = N.day_of(sabs)
        listed = int(sp != "-" and sday in days[sp])
        row = dict(year=year, w=w, sym=sym, sig=sig, sig_abs=sabs, spot=sp, listed=listed, nodata="", spot_usd="", fut_usd="", sp12_24h="", px_dev="")
        res.append(row)
        if not listed:
            continue
        tm = sabs // 60000
        S = np.zeros((5, D * 2), np.int64)
        d0 = (tm - D) // D
        for j, d in enumerate((d0, d0 + 1)):
            k = (sp, d)
            if k not in zmemo:
                fn = f"{KL}/{sp}/{sp}-1m-{day_iso(d)}.zip"
                zmemo[k] = SP.parse_zip(fn).get(d) if os.path.exists(fn) else None
            if zmemo[k] is not None:
                S[:, j * D:(j + 1) * D] = zmemo[k]
        a = tm - D - d0 * D
        sw = S[:, a:a + D]
        if not sw[0].any():
            row["nodata"] = 1
            continue
        row["nodata"] = 0
        fk = (w, sym)
        if fk not in fmemo:
            fmemo[fk] = B.load_full(f"{cache[w]}/{sym}.b42")[1]
        F = fmemo[fk]
        t = sig // 60000
        fq = F[4, max(t - D, 0):t].sum()
        sq = sw[4].sum()
        row["spot_usd"], row["fut_usd"] = sq / 1e5, fq / 1e5
        row["sp12_24h"] = sq / fq if fq > 0 else ""
        # µs check: spot close × mult vs futures close at the last closed minute with both
        for i in range(D - 1, -1, -1):
            ti = t - D + i
            if sw[3, i] > 0 and 0 <= ti < F.shape[1] and F[3, ti] > 0:
                dv = sw[3, i] * mult / F[3, ti] - 1
                row["px_dev"] = dv
                chk["2024-12" if sday < "2025-01-01" else sday[:4]].append(abs(dv))
                break
    with open(out, "w", newline="") as f:
        wr = csv.DictWriter(f, fieldnames=list(res[0]))
        wr.writeheader()
        wr.writerows(res)
    print("keys", len(res), "listed", sum(r["listed"] for r in res), "nodata", sum(r["nodata"] == 1 for r in res), "defined", sum(r["sp12_24h"] != "" for r in res))
    for r in res:
        if r["px_dev"] != "" and abs(r["px_dev"]) > 0.02:
            print(f"px_dev > 2 %: {r['w']} {r['sym']} spot {r['spot']} {r['px_dev'] * 100:+.2f} % R {r['sp12_24h']}")
    for k in sorted(chk):
        v = np.array(chk[k])
        print(f"µs check {k}: n {len(v)}, |spot/fut − 1| p50 {np.median(v) * 1e4:.1f} bp, p99 {np.percentile(v, 99) * 1e4:.1f} bp, > 2 % {int((v > 0.02).sum())}")
    if gate:
        g = {}
        for r in csv.DictReader(open(gate)):
            if r["sp12_24h"] != "":
                g[(r["w"], r["sym"], int(r["sig_abs"]))] = float(r["sp12_24h"])
        n = bad = 0
        for r in res:
            k = (r["w"], r["sym"], r["sig_abs"])
            if k in g and r["sp12_24h"] != "":
                n += 1
                bad += abs(r["sp12_24h"] / g[k] - 1) > 1e-9
        print(f"gate vs TK-911 feat: {n} common keys, {bad} differ")
        if bad or not n:
            sys.exit(1)


if __name__ == "__main__":
    main()
