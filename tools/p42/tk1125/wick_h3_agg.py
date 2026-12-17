#!/usr/bin/env python3
"""TK-1125 H3: the per-coin tables of `wick_h3.py` — base vs v2 vs H3, fills and $, for 14.10-13.11.2026 and for 14.09-13.11.2026 (entries, UTC, as the runs' `per-coin-last-2-months.csv`). Per coin only: no pooled sum, no average.
Columns (per period): base = the base layer's fills (setting 0, 5 known rungs, 600-s exit); v2 = the v2 headline row (as stored); v2f = the same fills with the fillability check; h3 = the H3 profile
(fills = positions entered, $ = their net); h3_unfill = v2 fills the check or the profile dropped (not entered); h3_vs_v2 = h3 $ - v2 $; h3_vs_v2f = h3 $ - v2f $.
Null (coins only, per coin): 1 000 draws of a random profile per window (a random entry mode x exit rule, same rung rule) on the same fills; `h3_null_p95` = its 95th percentile of the coin's $, `h3_above_null` = h3 $ above it.
Usage: python wick_h3_agg.py <v3 kb dir> <h3 out dir> <kb out dir>"""
import os
import sys

import numpy as np
import pandas as pd

HEAD = 3
PERIODS = {"last-month": ("2026-10-14", "2026-11-13"), "last-2-months": ("2026-09-14", "2026-11-13")}
BPS_USD = 500.0 / 1e4


def ms(d, end=False):
    t = pd.Timestamp(d, tz="UTC")
    return float(t.value // 10**6 + (86_400_000 - 1 if end else 0))


def table(kb, h3, per):
    a, b = PERIODS[per]
    lo, hi = ms(a), ms(b, True)
    f = pd.read_csv(f"{kb}/fills.csv.gz", usecols=["coin", "sym", "setting", "t_in", "usd"])
    f = f[(f.t_in >= lo) & (f.t_in <= hi)]
    base = f[f.setting == 0].groupby("sym").agg(base_fills=("usd", "size"), base_usd=("usd", "sum"))
    v2 = f[f.setting == HEAD].groupby("sym").agg(v2_fills=("usd", "size"), v2_usd=("usd", "sum"))
    h3 = h3.copy()
    h3["t_ent"] = np.where(h3.entered & (h3["mode"] > 0), h3.t_e, h3.t_in)               # the H3 position belongs to the period of its ENTRY (the virtual entry can be seconds after the touch)
    d2 = h3[(h3.t_in >= lo) & (h3.t_in <= hi)].copy()
    d3 = h3[(h3.t_ent >= lo) & (h3.t_ent <= hi)].copy()
    d2["v2f_usd_"] = d2.net_v2_fillable * BPS_USD
    d2["v2_usd_"] = d2.net_v2 * BPS_USD
    d3["h3_usd_"] = d3.net_h3 * BPS_USD
    d3["h3_nd_usd_"] = d3.net_h3_nd * BPS_USD
    g2, g3 = d2.groupby("sym"), d3.groupby("sym")
    t2 = pd.DataFrame({"v2f_fills": g2.fillable_v2.sum(), "v2f_usd": g2.v2f_usd_.sum(), "v2_worst_fill": g2.v2_usd_.min(), "v2_unfillable": g2.size() - g2.fillable_v2.sum()})
    t3 = pd.DataFrame({"h3_fills": g3.taken.sum(), "h3_usd": g3.h3_usd_.sum(), "h3_nd_usd": g3.h3_nd_usd_.sum(), "h3_unfill": g3.size() - g3.taken.sum(), "h3_worst_fill": g3.h3_usd_.min(),
                       "h3_target_hits": g3.apply(lambda x: int(((x.tgt_kind == 1) & x.taken).sum()), include_groups=False),
                       "h3_virtual_entries": g3.apply(lambda x: int(((x["mode"] > 0) & x.taken).sum()), include_groups=False)})
    out = base.join(v2, how="outer").join(t2, how="outer").join(t3, how="outer").fillna(0)
    out["h3_vs_v2"] = out.h3_usd - out.v2_usd
    out["h3_vs_v2f"] = out.h3_usd - out.v2f_usd
    out = out.reset_index().rename(columns={"sym": "coin"}).sort_values("h3_vs_v2f", ascending=False)
    return out


def null_draws(h3, per, nd=1000, seed=7):
    """Per coin and period: the $ of a RANDOM profile (entry mode x exit rule, uniform over the 15 cells, one draw per window, no depth rule) on the same fills, nd draws -> (per coin p5 / p50 / p95 table, the number of coins
    where the random profile is above the v2f $ per draw)."""
    a, b = PERIODS[per]
    lo, hi = ms(a), ms(b, True)
    d = h3[(h3.t_in >= lo) & (h3.t_in <= hi)].reset_index(drop=True)
    if d.empty:
        return pd.DataFrame(), np.zeros(nd)
    N = d[[f"n{m}x{e}" for m in range(3) for e in range(5)]].to_numpy() * BPS_USD          # (F, 15) $
    wid = pd.factorize(d.coin.astype(str) + "|" + d.D.astype(str))[0]
    cid, cnames = pd.factorize(d.sym)
    rng = np.random.default_rng(seed)
    pick_ = rng.integers(0, 15, size=(wid.max() + 1, nd))
    sums = np.zeros((len(cnames), nd))
    for j in range(nd):
        v = N[np.arange(len(d)), pick_[wid, j]]
        sums[:, j] = np.bincount(cid, weights=v, minlength=len(cnames))
    v2f = np.bincount(cid, weights=d.net_v2_fillable.to_numpy() * BPS_USD, minlength=len(cnames))
    q = pd.DataFrame({"coin": cnames, "null_p5": np.percentile(sums, 5, axis=1), "null_p50": np.percentile(sums, 50, axis=1), "null_p95": np.percentile(sums, 95, axis=1)})
    return q, (sums > v2f[:, None]).sum(0)


def main():
    kb, h3d, outd = sys.argv[1], sys.argv[2], sys.argv[3]
    os.makedirs(outd, exist_ok=True)
    h3 = pd.read_csv(f"{h3d}/h3-fills.csv.gz")
    for per in PERIODS:
        t = table(kb, h3, per)
        q, cnt = null_draws(h3, per)
        t = t.merge(q, on="coin", how="left")
        t["h3_nd_above_null_p95"] = t.h3_nd_usd > t.null_p95
        t.round(2).to_csv(f"{outd}/per-coin-{per}.csv", index=False)
        up, dn = int((t.h3_vs_v2f > 0).sum()), int((t.h3_vs_v2f < 0).sum())
        nd_up = int((t.h3_nd_usd - t.v2f_usd > 0).sum())
        print(per, "coins", len(t), "h3 above v2f", up, "below", dn, "equal", len(t) - up - dn, "| no-depth variant above v2f", nd_up, "| random profile above v2f on coins: p50", int(np.percentile(cnt, 50)), "p95", int(np.percentile(cnt, 95)), "| coins where h3 no-depth is above its own null p95", int(t.h3_nd_above_null_p95.sum()))
    h3.to_csv(f"{outd}/h3-fills.csv.gz", index=False)
    for per in PERIODS:                                                       # what each fixed cell of the profile grid would have made on the coin's fills (no selection): where a coin's profile lives
        a, b = PERIODS[per]
        d = h3[(h3.t_in >= ms(a)) & (h3.t_in <= ms(b, True))]
        cells = {f"{('touch', 'stall1s', 'stall3s')[m]}|{('v2', 'x0.25', 'x0.5', 'x0.75', 'x1')[e]}": (d[f"n{m}x{e}"] * BPS_USD).groupby(d.sym).sum() for m in range(3) for e in range(5)}
        pd.DataFrame(cells).round(2).rename_axis("coin").reset_index().to_csv(f"{outd}/fixed-cells-{per}.csv", index=False)


if __name__ == "__main__":
    main()
