#!/usr/bin/env python3
"""TK-1055 recount of a take's own increment over its no-take twin (result critic 14.12 / verifier 14.12): d(k) = paired Δ vs base of cell A minus that of cell B over the base's first-come keys, pp a month.
Prints, for N = 0 / 5 / 10 / 20: the PLAIN pooled value (sum of d without the N largest keys, / 16 months, point estimate on the stored rows) and the BOOTSTRAP percentiles p5 / p50 / p95 (7-day blocks, trim inside each
draw, 4000 draws, seed 7; lib55.boot_trim), the top-10 share, the 2025 / 2026 split, the best month's share. The «+0.12» of the card / critic = the bootstrap p50 of N = 10; the plain point estimate = «+0.10».
  srv: PYTHONPATH=/data/tk1055/code:/data/tk1053/code:/data/tk1045/code:/data/tk1036/code:/data/tk1055/r/tk1024code:/data/tk1055/r/tk985code-s1b-a3 /data/tk592/venv/bin/python incr55.py <run root (<window>/<cell>)> [A=p10k4] [B=p10h0]
"""
import sys

import lib as L
import lib53 as Z
import lib55 as Q
import read53 as R

BASE = Q.BASE


def main(root, a="p10k4", b="p10h0"):
    base_all = Z.all_rows(root, BASE)
    base = Z.reading_a(base_all)
    months = sorted({r["mo"] for r in base})
    assert len(months) == 16
    mo_of = {L.skey(r): r["mo"] for r in base}
    bmap = {L.skey(r): r for r in base}
    day_of = {k: R.day_idx(bmap[k]["ent"]) for k in bmap}
    d = {}
    for nm in (a, b):
        rows, _, _ = Z.reading_apre(Z.all_rows(root, nm), base_all)
        d[nm] = Q.pair_d(rows, base)
    inc = {k: d[a][k] - d[b][k] for k in d[a]}
    ns = (0, 5, 10, 20)
    t = Q.trim_rows(inc, list(inc), mo_of, ns)
    bt = Q.boot_trim(inc, day_of, R.NDAY, ns)
    print(f"# increment {a} - {b}: {len(inc)} keys, {sum(1 for v in inc.values() if abs(v) > 1e-9)} differ ({sum(1 for v in inc.values() if v > 1e-9)} up / {sum(1 for v in inc.values() if v < -1e-9)} down)")
    print("| N out | plain pooled | 2025 | 2026 | share of top N | boot p5 | boot p50 | boot p95 |\n|---|---|---|---|---|---|---|---|")
    for n in ns:
        print(f"| {n} | {t[n]['pooled']:+.3f} | {t[n]['y2025']:+.2f} | {t[n]['y2026']:+.2f} | {100 * t[n]['share']:.0f} % | {bt[n][0]:+.2f} | {bt[n][1]:+.2f} | {bt[n][2]:+.2f} |")
    pm = {m: 0.0 for m in months}
    for k, v in inc.items():
        pm[mo_of[k]] += v / Q.M
    tot = sum(pm.values())
    bm = max(pm, key=lambda m: pm[m])
    print(f"best month {bm} {pm[bm]:+.3f} pp a month of the pooled {tot:+.3f} = {100 * pm[bm] / tot:.0f} %")


if __name__ == "__main__":
    main(sys.argv[1], *(sys.argv[2:4]))
