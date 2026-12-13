#!/usr/bin/env python3
"""TK-1036 reading-rule extras (protocol section 11, label 1): per cell and year against the control: months with >= 3 affected setups and the share with a month Δ >= 0;
Δ pp a month without the best month, without the best coin; the pooled (2025 + 2026) Δ pp a month and its 90 % 7-day-block interval of the 16 months (two year blocks resampled independently).
  srv: PYTHONPATH=/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 python extras.py <run root> <out.json>
"""
import json
import sys

import numpy as np

import lib as L

ROOT, OUT = sys.argv[1], sys.argv[2]
PAIRS = [(f"{a}_{ln}", ctl) for ln, ctl in (("l1", "x_e25_cn"), ("l2", "cn_s6p0_m2")) for a in ("a1", "a8", "a2", "a9", "a3", "a4", "a7")]


def one(c, b, per):
    cs, bs = {L.skey(r): r for r in L.sel(c, per)}, {L.skey(r): r for r in L.sel(b, per)}
    mo, coin, aff = {}, {}, {}
    tot = 0.0
    for k in set(cs) | set(bs):
        x, y = bs.get(k), cs.get(k)
        d = ((y["pnl"] if y else 0.0) - (x["pnl"] if x else 0.0)) / 25.0
        tot += d
        m = (x or y)["mo"]
        mo[m] = mo.get(m, 0.0) + d
        coin[(x or y)["sym"]] = coin.get((x or y)["sym"], 0.0) + d
        if (x["ext"], round(x["pnl"], 6)) != (y["ext"], round(y["pnl"], 6)) if (x and y) else True:
            aff[m] = aff.get(m, 0) + 1
    M = L.MONTHS[per]
    big = [m for m, n in aff.items() if n >= 3]
    return dict(delta=tot / M, months_ge3=len(big), months_ge3_nonneg=sum(1 for m in big if mo[m] >= 0), no_best_month=(tot - max(mo.values())) / (M - 1), no_best_coin=(tot - max(coin.values())) / M,
                best_month=max(mo, key=mo.get), best_coin=max(coin, key=coin.get))


def pooled(c, b):
    rng = np.random.default_rng(1036)
    from_ = {per: (L.R.daily_sum(L.sel(c, per), per) - L.R.daily_sum(L.sel(b, per), per)) for per in L.PER}
    dr = {per: L._draws(from_[per], rng) for per in L.PER}                      # sums over the year per draw (% of the deposit)
    s = (dr["2025"] + dr["2026"]) / 16.0
    return float(sum(from_[p].sum() for p in L.PER) / 16.0), float(np.percentile(s, 5)), float(np.percentile(s, 95))


def main():
    out = {}
    for c, ctl in PAIRS:
        rc, rb = L.rows(ROOT, c), L.rows(ROOT, ctl)
        out[f"{c} vs {ctl}"] = dict(per={per: one(rc, rb, per) for per in L.PER}, pooled=pooled(rc, rb))
    json.dump(out, open(OUT, "w"), indent=1)
    print("ok", len(out))


if __name__ == "__main__":
    main()
