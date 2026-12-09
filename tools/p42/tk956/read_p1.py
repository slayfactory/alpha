#!/usr/bin/env python3
"""TK-956 P-1 «un-skip» read by В-267 (amendment PS-1287): actions u10 / u20 / u30 (= c0z + xk(L − R_q), batch p1 of `unskip.py`) vs the
base lev (= c0z + xk(L), the levers as a skip, same batch) on the AFFECTED setups, against the chain-pattern null nu<q>_* (400 cells each).
Shared module tools/p42/affected.py (no own affected logic).

Before any read: levers validation (lev traded keys == c5n traded keys of the same batch, ≤ 5 % unmatched per year, else void); the n check
per year (|n action − null p50| ≤ 10 % of n, else that line's null is void); identity (Σ affected Δ = full-line Δ); affected keys outside the
candidate set (expected 0; > 0 → listed, read stops).
Per year (2025 = Sep–Dec, 2026 = Jan … 11-24) and line: affected n / Δ / excess (Δ − null p50) / null p50, p95 / CI / stops, small, wins
n · $ separately / months / drop-best / guards / verdict; full-line key metrics vs K5N (c5n): перехай, win rate, Sharpe, max stops in a row,
max minuses in a row, stops n · $, small n · $, R:R; per month the affected split; variant pick by excess on one year checked on the other,
both ways; the chance of «кандидат» or better per line (each null draw vs the others) and for the family of 3.

  python3 read_p1.py <p1 dir> <out.json>    (+ markdown on stdout)
"""
import csv
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import c5extra as X  # noqa: E402
import read_c5 as R  # noqa: E402

A = R.A
LINES = (("u10", "nu10", "un-skip q10"), ("u20", "nu20", "un-skip q20"), ("u30", "nu30", "un-skip q30"))


def keyline(t, y, lo, hi):
    ln, m = A.line(t, y, lo, hi), X.metrics(t, y)
    return dict(n=m["n"], gap=ln["gap"], wr=m["wr"], sh=ln["sh"], ss=ln["ss"], mm=ln["mm"], stops=m["stops"], small=m["small"], wins=m["wins"],
                rr=m["rr"], tot=ln["tot"])


def chance(base, nulls):
    d = {y: np.array([A.delta(base, n, A.affected(base, n, y)) for n in nulls]) for y in R.YEARS}
    hit = 0
    for i in range(len(nulls)):
        o = {y: np.delete(d[y], i) for y in R.YEARS}
        p50 = {y: np.percentile(o[y], 50) for y in R.YEARS}
        p95 = {y: np.percentile(o[y], 95) for y in R.YEARS}
        a, b = d["2025"][i], d["2026"][i]
        hit += a > 0 and b > 0 and ((a > p95["2025"] and b > p50["2026"]) or (b > p95["2026"] and a > p50["2025"]))
    return hit / len(nulls)


def main(p1, outp):
    cj = json.load(open(f"{p1}/counts.json"))
    ndraw = cj["draws"]
    base = R.load(p1, "lev")
    k5n = R.load(p1, "c5n")
    cand = {(r["sym"], int(r["sig_abs"])) for r in csv.DictReader(open(f"{p1}/cand.csv"))}  # every owned c0z candidate (unskip.py)
    pre, res = {}, {}
    for y in R.YEARS:
        a, b = {k for k, r in base.items() if r["y"] == y}, {k for k, r in k5n.items() if r["y"] == y}
        pre[f"lev_{y}"] = dict(c5n=len(b), lev=len(a), lev_only=len(a - b), c5n_only=len(b - a), ok=len(a ^ b) <= 0.05 * len(b))
        print("levers validation", y, pre[f"lev_{y}"])
    rng = np.random.default_rng(1287)
    chances = {}
    for cell, npre, lab in LINES:
        act = R.load(p1, cell)
        nulls = [R.load(p1, f"n{cell}_{d:03d}") for d in range(ndraw)]
        void = {}
        for y in R.YEARS:
            ns = np.array([R.nline(n, y) for n in nulls])
            na = R.nline(act, y)
            p5, p50, p95 = np.percentile(ns, [5, 50, 95])
            void[y] = abs(na - p50) > 0.1 * na or not pre[f"lev_{y}"]["ok"]
            pre[f"{cell}_{y}"] = dict(n=na, null_p5=p5, null_p50=p50, null_p95=p95, void=void[y])
            print("n check", cell, y, pre[f"{cell}_{y}"])
        r = R.read(base, act, nulls, 0, cand, rng)
        r["label"], r["null_void"] = lab, void
        if any(void.values()):
            r["verdict"] = "нулевая недействительна (n или проверка рычагов)"
        r["key"] = {y: dict(act=keyline(act, y, lo, hi), k5n=keyline(k5n, y, lo, hi)) for y, (lo, hi) in R.YEARS.items()}
        r["months"] = {mo: v for mo, v in X.per_month(act).items()}
        r["months_k5n"] = {mo: v for mo, v in X.per_month(k5n).items()}
        ks = {y: A.affected(base, act, y) for y in R.YEARS}
        r["aff_month"] = {y: A.by_group(base, act, ks[y], A.month_key) for y in R.YEARS}
        chances[cell] = chance(base, nulls)
        r["chance"] = chances[cell]
        res[cell] = r
    pick = {}
    for fit_y, chk_y in (("2025", "2026"), ("2026", "2025")):
        best = max((c for c, _, _ in LINES), key=lambda c: res[c][fit_y]["excess"])
        pick[f"pick_on_{fit_y}"] = dict(line=best, excess_fit=res[best][fit_y]["excess"], check_year=chk_y, excess_check=res[best][chk_y]["excess"],
                                        delta_check=res[best][chk_y]["delta"], p95_check=res[best][chk_y]["p95"])
    fam = 1 - np.prod([1 - p for p in chances.values()])
    res["pre"], res["pick"], res["chance_family"] = pre, pick, fam
    json.dump(R.j(res), open(outp, "w"), indent=1, ensure_ascii=False)
    print("| line | year | affected n | Δ $ | Δ − p50 $ | null p50 / p95 | CI 95 % | stops Δ n · $ | small Δ n · $ | wins Δ n · $ | months ≥ 3 (share ≥ 0) | "
          "drop month / coin | identity | outside cand | verdict |")
    print("|" + "---|" * 15)
    for cell, _, _ in LINES:
        r = res[cell]
        for y in R.YEARS:
            v = r[y]
            s = v["split"]
            cl = lambda c: f"{s['added'][c][0] - s['removed'][c][0]:+d} · {s['by_cls'][c]:+.0f}"  # noqa: E731
            print(f"| {r['label']} | {y} | {v['n']} | {v['delta']:+.0f} | {v['excess']:+.0f} | {v['p50']:+.0f} / {v['p95']:+.0f} | {v['ci'][0]:+.0f} … {v['ci'][1]:+.0f} | "
                  f"{cl('stop')} | {cl('small')} | {cl('win')} | {v['n_months']} ({v['month_share']:.2f}) | {v['drop_month']:+.0f} / {v['drop_coin']:+.0f} | "
                  f"{'ok' if v['identity']['ok'] else 'MISMATCH'} | {v['outside_cand']} | {r['verdict'] if y == '2026' else ''} |")
    print("\n| line | year | n | перехай d | win rate % | Sharpe | max stops row | max minuses row | stops n · $ | small n · $ | R:R | Σ $ |")
    print("|" + "---|" * 12)
    for y in R.YEARS:
        for nm, k in [("K5N (c5n)", res[LINES[0][0]]["key"][y]["k5n"])] + [(lab, res[c]["key"][y]["act"]) for c, _, lab in LINES]:
            print(f"| {nm} | {y} | {k['n']} | {k['gap']:.0f} | {k['wr']:.1f} | {k['sh']:.2f} | {k['ss']} | {k['mm']} | {k['stops'][0]} · {k['stops'][1]:+.0f} | "
                  f"{k['small'][0]} · {k['small'][1]:+.0f} | {k['rr']:.2f} | {k['tot']:+.0f} |")
    print("\npick:", pick)
    print("chance of «кандидат» or better:", {c: round(p, 3) for c, p in chances.items()}, "family of 3:", round(fam, 3))


if __name__ == "__main__":
    main(*sys.argv[1:3])
