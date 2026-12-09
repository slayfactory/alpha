#!/usr/bin/env python3
"""TK-956 C5 re-read, critic review 9 item 3: full-line key metrics per year (n, win rate, stops n · $, small n · $, R:R) for c0z / xk623 /
xk613 / c5n; the xk623 line per month (stops / small / wins n · $); equal-risk side lines (from c5read.json); the chance of a «кандидат» or
better per label under its own null and for the family of the 2 labels.

  python3 c5extra.py <x0all> <n5> <c5read.json>
"""
import collections
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import read_c5 as R  # noqa: E402

A = R.A


def metrics(t, y):
    rs = [r for r in t.values() if r["y"] == y]
    w = [r["pnl"] for r in rs if r["cl"] == "win"]
    st = [r["pnl"] for r in rs if r["cl"] == "stop"]
    sm = [r["pnl"] for r in rs if r["cl"] == "small"]
    loss = st + sm
    rr = (np.mean(w) / -np.mean(loss)) if w and loss and np.mean(loss) < 0 else float("nan")
    return dict(n=len(rs), wr=100 * len(w) / len(rs) if rs else float("nan"), stops=(len(st), sum(st)), small=(len(sm), sum(sm)), wins=(len(w), sum(w)), rr=rr)


def per_month(t):
    m = collections.defaultdict(lambda: {c: [0, 0.0] for c in A.CLS})
    for r in t.values():
        m[r["mo"]][r["cl"]][0] += 1
        m[r["mo"]][r["cl"]][1] += r["pnl"]
    return dict(sorted(m.items()))


def main(x0all, n5, c5json):
    rd = json.load(open(c5json))
    base = R.load(x0all, "c0z")
    lines = {"K0z c0z": base, "skip P(minus)": R.load(x0all, "xk623"), "skip P(stop)": R.load(x0all, "xk613"), "K5N c5n": R.load(n5, "c5n")}
    print("| line | year | n | win rate % | stops n · $ | small n · $ | wins n · $ | R:R |\n|---|---|---|---|---|---|---|---|")
    for nm, t in lines.items():
        for y in R.YEARS:
            m = metrics(t, y)
            print(f"| {nm} | {y} | {m['n']} | {m['wr']:.1f} | {m['stops'][0]} · {m['stops'][1]:+.0f} | {m['small'][0]} · {m['small'][1]:+.0f} | "
                  f"{m['wins'][0]} · {m['wins'][1]:+.0f} | {m['rr']:.2f} |")
    print("\n| month | stops n · $ | small n · $ | wins n · $ | Σ $ |\n|---|---|---|---|---|")
    for mo, v in per_month(lines["skip P(minus)"]).items():
        print(f"| {mo} | {v['stop'][0]} · {v['stop'][1]:+.0f} | {v['small'][0]} · {v['small'][1]:+.0f} | {v['win'][0]} · {v['win'][1]:+.0f} | "
              f"{sum(x[1] for x in v.values()):+.0f} |")
    print("\n| line | year | equal risk: max dd = c0z ×f · $ | daily SD = c0z ×f · $ | reinvest % (dd / sd / c0z) |\n|---|---|---|---|---|")
    for c in ("xk623", "xk613", "levers"):
        for y in R.YEARS:
            e = rd[c][y]["eqr"]
            print(f"| {c} | {y} | ×{e['dd']['f']:.2f} · {e['dd']['usd']:+.0f} | ×{e['sd']['f']:.2f} · {e['sd']['usd']:+.0f} | "
                  f"{e['dd']['pct']:+.0f} / {e['sd']['pct']:+.0f} / {e['base_pct']:+.0f} |")
    # chance of «кандидат» or better per label: each null draw read as an action against the other draws' p50 / p95 (leave-one-out)
    ndraw = json.load(open(f"{n5}/counts.json"))["draws"]
    ps = {}
    for c, pre in (("xk623", "n623"), ("xk613", "n613")):
        d = {y: [] for y in R.YEARS}
        for i in range(ndraw):
            nl = R.load(n5, f"{pre}_{i:03d}")
            for y in R.YEARS:
                d[y].append(A.delta(base, nl, A.affected(base, nl, y)))
        d = {y: np.array(v) for y, v in d.items()}
        hit = 0
        for i in range(ndraw):
            o = {y: np.delete(d[y], i) for y in R.YEARS}
            p50 = {y: np.percentile(o[y], 50) for y in R.YEARS}
            p95 = {y: np.percentile(o[y], 95) for y in R.YEARS}
            a, b = d["2025"][i], d["2026"][i]
            pos = a > 0 and b > 0
            hit += pos and ((a > p95["2025"] and b > p50["2026"]) or (b > p95["2026"] and a > p50["2025"]))
        ps[c] = hit / ndraw
    fam = 1 - np.prod([1 - p for p in ps.values()])
    print(f"\nP(«кандидат» or better by chance): P(minus) {ps['xk623']:.3f}, P(stop) {ps['xk613']:.3f}; family of 2 labels {fam:.3f}")


if __name__ == "__main__":
    main(*sys.argv[1:4])
