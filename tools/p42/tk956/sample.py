#!/usr/bin/env python3
"""TK-956: the coin × day sample — Binance USDT-M crypto coins stratified by liquidity, days spread over 08.2025 … 12.2026.

  python3 sample.py <out jobs.csv> <out coins.csv> [n_coins=100] [n_days=60]

Liquidity = the coin's median daily quote volume over its active days in [2025-08-01, 2026-12-05] (minute bars of the merged store
/data/bars/m42, TK-899). Eligible: crypto (the union of the P-42 window universes), ≥ 90 active days, median ≥ LO (5 M$ by the bars' quote volume) and
≤ 1 B$ (the majors — BTC, ETH, SOL … — are ≥ 10× the data of a P-42 coin per day and few P-42 setups; their count is
printed). Strata = quartiles of log liquidity; n_coins / 4 coins per stratum at random (seed 956). Days: the coin's active days split
into n_days equal consecutive chunks, one random day per chunk. Jobs are written in a random order (a partial run is a random subset).
"""
import csv
import datetime as dt
import glob
import os
import random
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
import bars42  # noqa: E402

D0, D1 = "2025-08-01", "2026-12-05"
STORE = "/data/bars/m42"
UNIV = ["/data/p42-tk700/universe/*.txt", "/data/tk904/w/y*/symbols.txt", "/data/p42-tk621/*/symbols-crypto.txt", "/data/p42-tk790/syms-*.txt"]
LO, HI = float(os.environ.get("TK956_LO", 5e6)), 1e9


def absday(d):
    return (dt.date.fromisoformat(d) - dt.date(1970, 1, 1)).days


def daily_qv(path):
    b, days, _ = bars42.read_store(path)
    a0, a1 = absday(D0), absday(D1)
    out = {}
    for d, off, ln in days:
        if a0 <= d <= a1:
            x = bars42.decode_day(b[off: off + ln])
            out[d] = float(x[4].sum()) / 1e5
    return out


def main(jobs_out, coins_out, n_coins=100, n_days=60):
    syms = set()
    for g in UNIV:
        for f in glob.glob(g):
            for x in open(f).read().replace("\n", ",").split(","):
                if x.strip():
                    syms.add(x.strip())
    rows = []
    for s in sorted(syms):
        p = f"{STORE}/{s}.m42"
        if not os.path.exists(p):
            continue
        q = daily_qv(p)
        act = sorted(d for d, v in q.items() if v > 0)
        if len(act) < 90:
            continue
        rows.append((s, float(np.median([q[d] for d in act])), act))
    with open(coins_out + ".all", "w") as f:
        for r in sorted(rows, key=lambda r: -r[1]):
            f.write(f"{r[0]},{r[1]:.0f},{len(r[2])}" + "\n")
    big = [r for r in rows if r[1] > HI]
    el = [r for r in rows if LO <= r[1] <= HI]
    print(f"universe {len(syms)}, with bars ≥ 90 active days {len(rows)}, eligible {len(el)}, majors > 1 B$ excluded {len(big)}: "
          + " ".join(r[0] for r in sorted(big, key=lambda r: -r[1])))
    lq = np.log([r[1] for r in el])
    cuts = np.quantile(lq, [0.25, 0.5, 0.75])
    rnd = random.Random(956)
    chosen = []
    for st in range(4):
        pool = [r for r, x in zip(el, lq) if np.searchsorted(cuts, x) == st]
        rnd.shuffle(pool)
        chosen += [(st, r) for r in pool[: n_coins // 4]]
    jobs = []
    with open(coins_out, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["sym", "stratum", "median_qv_usd", "active_days"])
        for st, (s, med, act) in chosen:
            w.writerow([s, st, round(med), len(act)])
            ch = np.array_split(np.array(act), n_days)
            for c in ch:
                if len(c):
                    d = int(rnd.choice(list(c)))
                    jobs.append((s, (dt.date(1970, 1, 1) + dt.timedelta(days=d)).isoformat()))
    rnd.shuffle(jobs)
    with open(jobs_out, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["sym", "day"])
        w.writerows(jobs)
    print(f"coins {len(chosen)}, jobs {len(jobs)}; strata cuts (M$) {[round(float(np.exp(c)) / 1e6, 1) for c in cuts]}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], *(int(x) for x in sys.argv[3:5]))
