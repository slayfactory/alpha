#!/usr/bin/env python3
"""TK-1001 critic, second step (PC, light): cross-tables of the named stretches against the two trade-level candidates of critic.py
(the traded coin's 24 h range before the entry; the coin's age in the store) and what the shuffle test of the months can see.

  PYTHONUTF8=1 python tools/p42/tk1001/critic_local.py docs/research/reviews/tk1001-critic-2026-12-11/critic_trades.csv > docs/research/reviews/tk1001-critic-2026-12-11/critic_local.txt
"""
import csv
import sys

import numpy as np

R = list(csv.DictReader(open(sys.argv[1], encoding="utf-8")))
for r in R:
    for k in ("pct", "pre24", "post1", "post4", "rng24"):
        r[k] = float(r[k]) if r[k] else float("nan")
    r["age"] = int(r["age_days"])
    r["mo"] = r["day"][:7]
STRETCH = (("Aug–Oct 2025", "2025-08", "2025-10"), ("Nov–Dec 2025", "2025-11", "2025-12"), ("Jan–Nov 2026", "2026-01", "2026-11"), ("Dec 2026 (10 d)", "2026-12", "2026-12"),
           ("2025", "2025-08", "2025-12"), ("2026", "2026-01", "2026-12"), ("all", "2025-08", "2026-12"))


def line(g):
    n = len(g)
    if n == 0:
        return "0 | — | — | — | — | — | — | —"
    s = [r["pct"] for r in g if r["class"] == "stop"]
    sm = [r["pct"] for r in g if r["class"] == "small"]
    w = [r["pct"] for r in g if r["class"] == "win"]
    return f"{n} | {len(s)} · {sum(s):+.2f} | {len(sm)} · {sum(sm):+.2f} | {len(w)} · {sum(w):+.2f} | {sum(r['pct'] for r in g):+.2f} | {sum(r['pct'] for r in g) / n:+.3f} | {len(s) / n * 100:.1f} | {len(w) / n * 100:.1f}"


ok = [r for r in R if r["rng24"] == r["rng24"]]
cut = sorted(r["rng24"] for r in ok)[2 * len(ok) // 3]
rng = np.random.default_rng(10011)
print(f"# TK-1001 critic — cross-tables ({len(R)} trades; {len(ok)} with a 24 h range). «Wide» = the traded coin's 24 h range before the entry ≥ {cut:.1f} % of its low (the upper third of the trades — a cut FOUND ON THESE DATA).")
print()
print("## The coin's 24 h range × stretch")
print()
print("| stretch | coin | trades | stops n · Σ % | small n · Σ % | wins n · Σ % | Σ % | per trade % | stop share % | win rate % |")
print("|---|---|---|---|---|---|---|---|---|---|")
for lab, a, b in STRETCH:
    g = [r for r in ok if a <= r["mo"] <= b]
    print(f"| {lab} | wide ({sum(r['rng24'] >= cut for r in g) / len(g) * 100:.0f} % of the trades) | {line([r for r in g if r['rng24'] >= cut])} |")
    print(f"| {lab} | calm | {line([r for r in g if r['rng24'] < cut])} |")
print()


def ci(g):
    days = sorted(set(r["day"] for r in g))
    arr = [np.array([(r["rng24"] >= cut, r["pct"]) for r in g if r["day"] == d]) for d in days]
    out = []
    for _ in range(10000):
        a = np.concatenate([arr[k] for k in rng.integers(0, len(days), len(days))])
        h = a[:, 0] > 0
        if h.sum() and (~h).sum():
            out.append(a[h, 1].mean() - a[~h, 1].mean())
    a = np.concatenate(arr)
    h = a[:, 0] > 0
    lo, hi = np.percentile(out, [5, 95])
    return f"{a[h, 1].mean() - a[~h, 1].mean():+.3f} [{lo:+.3f}; {hi:+.3f}]"


print(f"Per trade, wide minus calm (90 %, resample of entry days): all {ci(ok)}; 2025 {ci([r for r in ok if r['mo'] < '2026'])}; 2026 {ci([r for r in ok if r['mo'] >= '2026'])}.")
aw = np.mean([r["pct"] for r in ok if r["rng24"] >= cut])
ac = np.mean([r["pct"] for r in ok if r["rng24"] < cut])
sa = np.mean([r["rng24"] >= cut for r in ok if r["mo"] <= "2025-10"])
sn = np.mean([r["rng24"] >= cut for r in ok if "2025-11" <= r["mo"] <= "2025-12"])
gap = np.mean([r["pct"] for r in R if "2025-11" <= r["mo"] <= "2025-12"]) - np.mean([r["pct"] for r in R if r["mo"] <= "2025-10"])
print(f"How much of the gap Nov–Dec 2025 minus Aug–Oct 2025 ({gap:+.3f} pp per trade) is the mix of wide and calm coins: ({sn * 100:.0f} % − {sa * 100:.0f} %) × ({aw:+.3f} − {ac:+.3f}) = {(sn - sa) * (aw - ac):+.3f} pp = {(sn - sa) * (aw - ac) / gap * 100:.0f} % of the gap.")
mos = sorted(set(r["mo"] for r in R))
share = [np.mean([r["rng24"] >= cut for r in ok if r["mo"] == m]) * 100 for m in mos]
res = [sum(r["pct"] for r in R if r["mo"] == m) for m in mos]
from scipy.stats import rankdata  # noqa: E402
x, y = np.array(share), np.array(res)
rs = []
for _ in range(10000):
    i = rng.integers(0, 17, 17)
    rs.append(np.corrcoef(rankdata(x[i]), rankdata(y[i]))[0, 1])
print(f"Month share of trades in wide coins: {', '.join(f'{m[2:]} {s:.0f}' for m, s in zip(mos, share))}. Month result against it: Spearman {np.corrcoef(rankdata(x), rankdata(y))[0, 1]:+.2f} [{np.nanpercentile(rs, 5):+.2f}; {np.nanpercentile(rs, 95):+.2f}] (17 months).")
print()
print("## The coin's age in the store (< 90 days = «young») × stretch")
print()
print("| stretch | coin | trades | stops n · Σ % | small n · Σ % | wins n · Σ % | Σ % | per trade % | stop share % | win rate % |")
print("|---|---|---|---|---|---|---|---|---|---|")
for lab, a, b in STRETCH:
    g = [r for r in R if a <= r["mo"] <= b]
    print(f"| {lab} | young ({sum(r['age'] < 90 for r in g) / len(g) * 100:.0f} % of the trades) | {line([r for r in g if r['age'] < 90])} |")
    print(f"| {lab} | old | {line([r for r in g if r['age'] >= 90])} |")
print()
print("## What the shuffle test of the month spread can see (bar: sd of the 17 month results > 5,50 pp = the 95th percentile of the shuffles)")
print()
pct = np.array([r["pct"] for r in R])
mo = np.array([mos.index(r["mo"]) for r in R])
cnt = np.bincount(mo)
for tau in (0, 2, 3, 4, 5, 6):
    hit = 0
    for _ in range(4000):
        ms = np.bincount(mo, weights=rng.choice(pct, len(pct))) + tau * rng.normal(size=len(cnt))
        hit += ms.std(ddof=1) > 5.50
    print(f"- a real month-to-month swing of ±{tau} pp (sd) on top of the trade noise → seen in {hit / 40:.0f} of 100")
S, W, M = (pct[[r["class"] == c for r in R]] for c in ("stop", "win", "small"))
hit = 0
for _ in range(4000):
    ms = []
    for n in cnt:
        ps, pw = (0.109, 0.476) if rng.random() < 0.5 else (0.04, 0.58)
        u = rng.random(n)
        ns, nw = int((u < ps).sum()), int(((u >= ps) & (u < ps + pw)).sum())
        ms.append(rng.choice(S, ns).sum() + rng.choice(W, nw).sum() + rng.choice(M, n - ns - nw).sum())
    hit += np.std(ms, ddof=1) > 5.50
print(f"- two real regimes (half of the months with the Aug–Oct 2025 odds: stops 10,9 %, wins 47,6 %; half with the Nov–Dec 2025 odds: 4,0 %, 58,0 %) → seen in {hit / 40:.0f} of 100")
