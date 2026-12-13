#!/usr/bin/env python3
"""TK-1040 pre-run counts (no engine run, no strategy rule): ceilings, own-record coverage and the random-list bar, all on the STORED rows of the base
cell `x_e25_cn` (K0N + e, stop 2.5 %), `kb/task/TK-1003/data/rows.csv` (first-come rows, entries 2025-08-01 .. 2026-11-13 = 615 trades, 16 months).
Money = `pct` = % of the deposit at position = deposit, no leverage; pp a month = Σ % / 16 months (the TK-1024 reader's pooled convention).
Nothing here ranks a coin by a score; the walk-forward lists are NOT built here (they are the run of the protocol).
  python kb/task/TK-1040/data/precount.py kb/task/TK-1003/data/rows.csv > kb/task/TK-1040/data/precount.md
"""
import collections
import csv
import sys

import numpy as np

SRC = sys.argv[1] if len(sys.argv) > 1 else "kb/task/TK-1003/data/rows.csv"
LAST = "2026-11-13"
M = 16.0
SEED, DRAWS = 1040, 2000
rows = [r for r in csv.DictReader(open(SRC)) if r["cell"] == "K0N" and r["fc"] == "1" and r["day"] <= LAST]
for r in rows:
    r["p"] = float(r["pct"])
    r["mo"] = r["day"][:7]
    r["stop"] = r["cl"] == "stop"
rows.sort(key=lambda r: (int(r["ent"]), r["sym"]))
months = sorted({r["mo"] for r in rows})
N = len(rows)
tot = sum(r["p"] for r in rows)
stops = [r for r in rows if r["stop"]]
print(f"# TK-1040 pre-run counts (stored rows, no run): K0N + e `x_e25_cn`, {N} trades, {len(months)} months, {len({r['sym'] for r in rows})} coins\n")
print(f"Base: NET {tot:+.2f} % = {tot / M:+.2f} pp a month (16 months) · stops {len(stops)} · {sum(r['p'] for r in stops):+.2f} % · small minuses "
      f"{sum(1 for r in rows if not r['stop'] and r['p'] <= 0)} · {sum(r['p'] for r in rows if not r['stop'] and r['p'] <= 0):+.2f} % · wins "
      f"{sum(1 for r in rows if not r['stop'] and r['p'] > 0)} · {sum(r['p'] for r in rows if not r['stop'] and r['p'] > 0):+.2f} %\n")

print("## A. By entry month: n, stops, P&L %\n\n| month | n | stops | P&L % |\n|---|---|---|---|")
by_m = collections.defaultdict(list)
for r in rows:
    by_m[r["mo"]].append(r)
for m in months:
    x = by_m[m]
    print(f"| {m} | {len(x)} | {sum(r['stop'] for r in x)} | {sum(r['p'] for r in x):+.1f} |")

# B. own-record coverage: prior EXECUTED first-come trades of the same coin with entry before the 1st of the entry month (monthly refit)
first_ent = {m: min(int(r["ent"]) for r in by_m[m]) for m in months}   # proxy of the month start: not needed; use day strings
prior_n = {}
for r in rows:
    k = sum(1 for q in rows if q["sym"] == r["sym"] and q["mo"] < r["mo"])
    prior_n[id(r)] = k
print("\n## B. Own-record coverage at the monthly refit (prior executed trades of the SAME coin, entered in an earlier month)\n")
print("| prior trades of the coin | trades | stops among them | Σ % of those trades | share of the 615 | share of the 42 stops |\n|---|---|---|---|---|---|")
for k in (1, 2, 3):
    s = [r for r in rows if prior_n[id(r)] >= k]
    print(f"| ≥ {k} | {len(s)} | {sum(r['stop'] for r in s)} | {sum(r['p'] for r in s):+.2f} | {100 * len(s) / N:.0f} % | {100 * sum(r['stop'] for r in s) / len(stops):.0f} % |")
mo_cov = collections.OrderedDict((m, sum(1 for r in by_m[m] if prior_n[id(r)] >= 2)) for m in months)
print("\nTrades with ≥ 2 prior trades of the coin, by month: " + " · ".join(f"{m[2:]} {v}/{len(by_m[m])}" for m, v in mo_cov.items()))

print("\n## C. Ceilings (never-errs, counted on stored rows; pp a month = Σ % / 16)\n")
c_stop = -sum(r["p"] for r in stops)
print(f"- every stop removed, nothing else: +{c_stop:.2f} % = **+{c_stop / M:.2f} pp a month** (42 stops of 615)")
neg_all = -sum(r["p"] for r in rows if r["p"] < 0)
print(f"- every losing trade removed: +{neg_all:.2f} % = +{neg_all / M:.2f} pp a month (not a coin list: a trade-level hindsight)")
coin = collections.defaultdict(float)
coin_n = collections.Counter()
for r in rows:
    coin[r["sym"]] += r["p"]
    coin_n[r["sym"]] += 1
badc = {c for c, v in coin.items() if v < 0}
bt = [r for r in rows if r["sym"] in badc]
print(f"- hindsight coin pool: drop every coin with a negative net over the 16 months ({len(badc)} coins, {len(bt)} trades = {100 * len(bt) / N:.0f} %, "
      f"stops {sum(r['stop'] for r in bt)} of 42): +{-sum(r['p'] for r in bt):.2f} % = **+{-sum(r['p'] for r in bt) / M:.2f} pp a month**")
for k in (1, 2, 3):
    s = [r for r in rows if prior_n[id(r)] >= k]
    print(f"- own-record ceiling, only trades whose coin has ≥ {k} prior trades (what an own-record list can ever touch): every stop removed +{-sum(r['p'] for r in s if r['stop']) / M:.2f} pp a month "
          f"({sum(r['stop'] for r in s)} stops), every loser removed +{-sum(r['p'] for r in s if r['p'] < 0) / M:.2f} pp a month")
print(f"- coins with a stop: {len({r['sym'] for r in stops})} for {len(stops)} stops; coins traded once {sum(1 for v in coin_n.values() if v == 1)}, ≥ 3 times {sum(1 for v in coin_n.values() if v >= 3)}, median {int(np.median(list(coin_n.values())))} trades per coin")

# D. random-list bar (critic FIX 3 / 4): a RANDOM coin list of the same size, each month's membership kept from the previous month with probability rho (rho = 0 independent every month,
#    rho = 1 the same list all 16 months; a character list persists, stage 0 measures its rho). Membership is a Bernoulli(q) draw per coin; coins that never traded do not move any number,
#    so a draw over the traded coins equals a draw over the month's engine pool restricted to them (the real pools are counted in R0, gate G5). Per-year Δ uses the reader's months: 2025 = 5, 2026 = 11.
print("\n## D. The bar: random coin lists, 2000 draws, seed 1040, membership persistence rho (stored rows; first-come knock-on ignored: <= 11 non-first-come rows exist)\n")
coins = sorted(coin)
idx = {c: i for i, c in enumerate(coins)}
rng = np.random.RandomState(SEED)
mat = {m: np.array([idx[r["sym"]] for r in by_m[m]]) for m in months}
pm = {m: np.array([r["p"] for r in by_m[m]]) for m in months}
sm = {m: np.array([r["stop"] for r in by_m[m]]) for m in months}
is25 = {m: m < "2026" for m in months}
MY = {True: 5.0, False: 11.0}


def draw_lists(q, rho):
    cur = rng.random_sample(len(coins)) < q
    out = []
    for _ in months:
        keep = rng.random_sample(len(coins)) < rho
        fresh = rng.random_sample(len(coins)) < q
        cur = np.where(keep, cur, fresh)
        out.append(cur.copy())
    return out


print("| q | rho | Δ pooled pp a month p5 / p50 / p95 | Δ 2025 p5 / p50 / p95 | Δ 2026 p5 / p50 / p95 | stops cut pooled p5 / p50 / p95 (of 42) | trades cut p50 |\n|---|---|---|---|---|---|---|")
for q in (0.10, 0.20, 0.30):
    for rho in (0.0, 0.5, 1.0):
        d, d25, d26, sc, tc = [], [], [], [], []
        for _ in range(DRAWS):
            lists = draw_lists(q, rho)
            a25 = a26 = ss = tt = 0.0
            for m, cut in zip(months, lists):
                h = cut[mat[m]]
                x = -pm[m][h].sum()
                if is25[m]:
                    a25 += x
                else:
                    a26 += x
                ss += sm[m][h].sum()
                tt += h.sum()
            d.append((a25 + a26) / M)
            d25.append(a25 / MY[True])
            d26.append(a26 / MY[False])
            sc.append(ss)
            tc.append(tt)
        P = lambda a, f="{:.2f}": " / ".join(f.format(np.percentile(a, k)) for k in (5, 50, 95))
        print(f"| {int(q * 100)} % | {rho:g} | {P(d)} | {P(d25)} | {P(d26)} | {P(sc, '{:.0f}')} | {np.percentile(tc, 50):.0f} |")
print("\nTrade-matched random lists (rho = 0; per month random coin order until the cut reaches q × n of that month; pooled Δ axis):\n")
print("| trade share cut q | Δ pooled pp a month p5 / p50 / p95 | stops cut p5 / p50 / p95 (of 42) |\n|---|---|---|")
for q in (0.10, 0.20, 0.30):
    d, sc = [], []
    for _ in range(DRAWS):
        dd = ss = 0
        for m in months:
            order = rng.permutation(len(coins))
            want = round(q * len(pm[m]))
            cum = 0
            cutset = set()
            cnt = collections.Counter(mat[m])
            for c in order:
                if cum >= want:
                    break
                if cnt.get(c):
                    cutset.add(c)
                    cum += cnt[c]
            h = np.isin(mat[m], list(cutset)) if cutset else np.zeros(len(mat[m]), bool)
            dd -= pm[m][h].sum()
            ss += sm[m][h].sum()
        d.append(dd / M)
        sc.append(ss)
    print(f"| {int(q * 100)} % | " + " / ".join(f"{np.percentile(d, p):.2f}" for p in (5, 50, 95)) + " | " + " / ".join(f"{np.percentile(sc, p):.0f}" for p in (5, 50, 95)) + " |")

# E. stop bar at the realised trade cut (hypergeometric), pooled and per year
from math import comb  # noqa: E402


def hyper_p95(Nn, K, n):
    acc = 0.0
    for k in range(0, min(K, n) + 1):
        acc += comb(K, k) * comb(Nn - K, n - k) / comb(Nn, n)
        if acc >= 0.95:
            return k
    return K


ny = {"2025": sum(1 for r in rows if r["mo"] < "2026"), "2026": sum(1 for r in rows if r["mo"] >= "2026")}
sy = {"2025": sum(1 for r in stops if r["mo"] < "2026"), "2026": sum(1 for r in stops if r["mo"] >= "2026")}
print("\n## E. Stop bar at the realised trade cut (hypergeometric: a random cut of n trades; the bar of a cell is read at ITS n, per year)\n")
print("| set | N trades · K stops | trades cut | expected stops | p95 of stops cut | stops needed to pass p95 | enrichment needed (stops cut % ÷ trades cut %) |\n|---|---|---|---|---|---|---|")
for nm, Nn, K in (("pooled", N, len(stops)), ("2025", ny["2025"], sy["2025"]), ("2026", ny["2026"], sy["2026"])):
    for q in (0.10, 0.20, 0.30):
        n = round(q * Nn)
        k95 = hyper_p95(Nn, K, n)
        print(f"| {nm} | {Nn} · {K} | {n} ({int(q * 100)} %) | {K * n / Nn:.1f} | {k95} | ≥ {k95 + 1} | {(k95 + 1) / K / q:.2f} |")


# F. descriptive base rate behind the own-record stop-list (a count of the seen rows, not a rule): trades whose coin had a stop EARLIER (strictly earlier entry)
print("\n## F. Own stop history (seen rows; descriptive base rate, never a rule)\n")
seen_stop = set()
after, after_stops, after_sum = 0, 0, 0.0
for r in rows:                                   # rows sorted by entry
    if r["sym"] in seen_stop:
        after += 1
        after_stops += int(r["stop"])
        after_sum += r["p"]
    if r["stop"]:
        seen_stop.add(r["sym"])
print(f"- trades on a coin that had ALREADY stopped us earlier: {after} of {N}, stops among them {after_stops}, Σ {after_sum:+.2f} % (expected by the base rate: {42 * after / N:.1f} stops); "
      f"coins with ≥ 2 stops: {sum(1 for c, k in collections.Counter(r['sym'] for r in stops).items() if k >= 2)}")


# F2. S1b literal list on the base (critic FIX 5: the outcome is known before the run; printed so the prereg carries the expected numbers). Monthly refit: a coin is flagged in month m if it
#     had a stop EXIT in the 90 UTC days before the 1st of m; trades by the month of their SIGNAL (the list switches by signal time). skip = size 0 on flagged coins; x1.5 = leverage row.
import datetime as _dt  # noqa: E402

def _ms(y, mth):
    return int(_dt.datetime(y, mth, 1, tzinfo=_dt.timezone.utc).timestamp() * 1000)

def _mo_of_sig(r):
    d = _dt.datetime.fromtimestamp(int(r["sig"]) / 1000, tz=_dt.timezone.utc)
    return d.year, d.month

flag = []
for r in rows:
    y, mth = _mo_of_sig(r)
    st = _ms(y, mth)
    ok = any(q["stop"] and q["sym"] == r["sym"] and st - 90 * 86400000 <= int(q["ext"]) < st for q in rows)
    if ok:
        flag.append(r)
print("\n## F2. S1b (a stop of the coin in the 90 days before the month): known outcome on the base, to be reproduced, never a test (seen data, overlaps TK-917 / TK-945)\n")
print("| set | flagged trades | stops among them | Σ % of those trades | Δ skip pp a month | Δ ×1.5 pp a month (leverage) |\n|---|---|---|---|---|---|")
for nm, sel, mm in (("pooled", lambda r: True, M), ("2025", lambda r: r["mo"] < "2026", 5.0), ("2026", lambda r: r["mo"] >= "2026", 11.0)):
    f = [r for r in flag if sel(r)]
    sg = sum(r["p"] for r in f)
    print(f"| {nm} | {len(f)} | {sum(r['stop'] for r in f)} | {sg:+.2f} | {-sg / mm:+.2f} | {0.5 * sg / mm:+.2f} |")


# G. tail read (В-293): the base's raw 24 h MAE (no stop, no take; the coin's own movement after the entry) by bucket, from the stored TK-1026 per-trade table
TR = sys.argv[2] if len(sys.argv) > 2 else "kb/task/TK-1026/data/trades.csv"
tr = list(csv.DictReader(open(TR)))
print(f"\n## G. Tail read (В-293): raw 24 h MAE of the {len(tr)} base entries by bucket (`{TR}`; MAE = max price in 24 h ÷ entry − 1, a short's rise; Σ = % of the deposit, the engine's own exit)\n")
print("| raw 24 h MAE | trades | stops | Σ % | stops Σ % | trail wins n · Σ % |\n|---|---|---|---|---|---|")
edges = [(-1e9, 2.5), (2.5, 6), (6, 10), (10, 20), (20, 30), (30, 1e9)]
tot_n = 0
for lo, hi in edges:
    s = [r for r in tr if lo <= (int(r["h24_pmax"]) / int(r["e8"]) - 1) * 100 < hi]
    tot_n += len(s)
    st = [r for r in s if r["kind"] == "stop"]
    tw = [r for r in s if r["kind"] == "trail"]
    print(f"| {'< 2.5' if lo < -1e8 else f'{lo:g} …'} {'∞' if hi > 1e8 else ('' if lo < -1e8 else f'{hi:g}')} % | {len(s)} | {len(st)} | {sum(float(r['pnl_pct']) for r in s):+.2f} | {sum(float(r['pnl_pct']) for r in st):+.2f} | {len(tw)} · {sum(float(r['pnl_pct']) for r in tw):+.2f} |")
fat = [r for r in tr if (int(r["h24_pmax"]) / int(r["e8"]) - 1) * 100 >= 30]
fc_ = collections.Counter(r["sym"] for r in fat)
print(f"\n(buckets sum to {tot_n}). Trades with raw MAE ≥ 30 %: {len(fat)} on {len(fc_)} coins, stops {sum(r['kind'] == 'stop' for r in fat)}, Σ {sum(float(r['pnl_pct']) for r in fat):+.2f} %; "
      f"the five coins with most such trades: {', '.join(f'{c} {k}' for c, k in fc_.most_common(5))}.")
