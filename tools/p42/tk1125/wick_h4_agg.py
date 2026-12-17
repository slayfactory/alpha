#!/usr/bin/env python3
"""TK-1125 H4: the per-coin tables of `wick_h4.py` - base vs v2 vs H4, fills and $, for 14.10-13.11.2026 and for 14.09-13.11.2026 (entries, UTC, as the runs' `per-coin-last-2-months.csv`). Per coin only: no pooled sum, no average.
Columns (per period): base = the base layer's fills (setting 0, 5 known rungs, 600-s exit); v2 = the v2 headline row (as stored); v2f = the same fills with the fillability check; h4 = the per-coin entry rule (touch / stall 1 s / stall 3 s
by the coin's own earlier fills, fills = positions entered, $ = their net); h4_unfill = v2 fills the rule did not enter (no stall before the v2 exit, or unfillable); h4_vs_v2 = h4 $ - v2 $; h4_vs_v2f = h4 $ - v2f $.
Fixed cells (NO selection, in-sample: what the mode would have made on all the coin's fills): stall1s, stall3s and the CONTROLS wait1s, wait3s (a taker 1 s / 3 s after the touch, no stall condition): fills and $; `stall_over_wait_*` = stall $ - wait $
of the same length (what the stall condition adds over waiting).
Entry price (count only): `imp_n` = virtual entries of the rule, `imp_better` = of them with an entry price better than the touch price.
Null (coins only, per coin): 1 000 draws of a random entry mode (touch / stall1s / stall3s, one draw per window, uniform) on the same fills; `h4_above_null_p95` = h4 $ above its 95th percentile.
Usage: python wick_h4_agg.py <v3 kb dir> <h4 out dir> <kb out dir>"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_h45_layer as wl

HEAD = 3
PERIODS = {"last-month": ("2026-10-14", "2026-11-13"), "last-2-months": ("2026-09-14", "2026-11-13")}
BPS_USD = 500.0 / 1e4
CELLS = ("stall1s", "stall3s", "wait1s", "wait3s")


def ms(d, end=False):
    t = pd.Timestamp(d, tz="UTC")
    return float(t.value // 10**6 + (86_400_000 - 1 if end else 0))


def table(kb, h4, per):
    a, b = PERIODS[per]
    lo, hi = ms(a), ms(b, True)
    f = pd.read_csv(f"{kb}/fills.csv.gz", usecols=["coin", "sym", "setting", "t_in", "usd"])
    f = f[(f.t_in >= lo) & (f.t_in <= hi)]
    base = f[f.setting == 0].groupby("sym").agg(base_fills=("usd", "size"), base_usd=("usd", "sum"))
    v2 = f[f.setting == HEAD].groupby("sym").agg(v2_fills=("usd", "size"), v2_usd=("usd", "sum"))
    h4 = h4.copy()
    h4["t_ent"] = np.where(h4.taken & (h4["mode"] > 0), h4.t_e, h4.t_in)                  # the H4 position belongs to the period of its ENTRY (a virtual entry is seconds after the touch)
    d2 = h4[(h4.t_in >= lo) & (h4.t_in <= hi)].copy()                                    # by the touch: v2, v2f, the fixed cells
    d4 = h4[(h4.t_ent >= lo) & (h4.t_ent <= hi)].copy()                                  # by the entry: the H4 rule
    d2["v2f_usd_"] = d2.n0 * BPS_USD * d2.ent0
    d2["v2_usd_"] = d2.net_v2 * BPS_USD
    d4["h4_usd_"] = d4.net_h4 * BPS_USD
    g2, g4 = d2.groupby("sym"), d4.groupby("sym")
    t2 = pd.DataFrame({"v2f_fills": g2.ent0.sum(), "v2f_usd": g2.v2f_usd_.sum(), "v2_worst_fill": g2.v2_usd_.min(), "v2_unfillable": g2.size() - g2.ent0.sum()})
    for m, nm in enumerate(("touch",) + CELLS, 0):
        if m == 0:
            continue
        t2[f"{nm}_fills"] = g2[f"ent{m}"].sum()
        t2[f"{nm}_usd"] = d2.assign(u=d2[f"n{m}"] * BPS_USD * d2[f"ent{m}"]).groupby("sym").u.sum()
    t2["stall_over_wait_1s"] = t2.stall1s_usd - t2.wait1s_usd
    t2["stall_over_wait_3s"] = t2.stall3s_usd - t2.wait3s_usd
    t4 = pd.DataFrame({"h4_fills": g4.taken.sum(), "h4_usd": g4.h4_usd_.sum(), "h4_unfill": g4.size() - g4.taken.sum(), "h4_worst_fill": g4.h4_usd_.min(),
                       "h4_virtual_entries": g4.apply(lambda x: int(((x["mode"] > 0) & x.taken).sum()), include_groups=False),
                       "imp_better": g4.apply(lambda x: int(((x["mode"] > 0) & x.taken & (x.imp_sel > 0)).sum()), include_groups=False)})
    out = base.join(v2, how="outer").join(t2, how="outer").join(t4, how="outer").fillna(0)
    out["h4_vs_v2"] = out.h4_usd - out.v2_usd
    out["h4_vs_v2f"] = out.h4_usd - out.v2f_usd
    return out.reset_index().rename(columns={"sym": "coin"}).sort_values("h4_vs_v2f", ascending=False)


def null_draws(h4, per, nd=1000, seed=7):
    """Per coin and period: the $ of a RANDOM entry mode (uniform over touch / stall1s / stall3s, one draw per window) on the same fills, nd draws -> (per coin p5 / p50 / p95 table, per draw the number of coins above the v2f $)."""
    a, b = PERIODS[per]
    lo, hi = ms(a), ms(b, True)
    d = h4[(h4.t_in >= lo) & (h4.t_in <= hi)].reset_index(drop=True)
    if d.empty:
        return pd.DataFrame(), np.zeros(nd)
    N = np.column_stack([d[f"n{m}"].to_numpy() * BPS_USD * d[f"ent{m}"].to_numpy() for m in range(3)])
    wid = pd.factorize(d.coin.astype(str) + "|" + d.D.astype(str))[0]
    cid, cnames = pd.factorize(d.sym)
    rng = np.random.default_rng(seed)
    pk = rng.integers(0, 3, size=(wid.max() + 1, nd))
    sums = np.zeros((len(cnames), nd))
    for j in range(nd):
        sums[:, j] = np.bincount(cid, weights=N[np.arange(len(d)), pk[wid, j]], minlength=len(cnames))
    v2f = np.bincount(cid, weights=N[:, 0], minlength=len(cnames))
    q = pd.DataFrame({"coin": cnames, "null_p5": np.percentile(sums, 5, axis=1), "null_p50": np.percentile(sums, 50, axis=1), "null_p95": np.percentile(sums, 95, axis=1)})
    return q, (sums > v2f[:, None] + 0.005).sum(0)


def main():
    kb, h4d, outd = sys.argv[1], sys.argv[2], sys.argv[3]
    os.makedirs(outd, exist_ok=True)
    h4 = pd.read_csv(f"{h4d}/h4-fills.csv.gz")
    h4["imp_sel"] = np.choose(h4["mode"].to_numpy(), [h4[f"imp{m}"].to_numpy() for m in range(5)])
    per_tables = {}
    for per in PERIODS:
        t = table(kb, h4, per)
        q, cnt = null_draws(h4, per)
        t = t.merge(q, on="coin", how="left")
        t["h4_above_null_p95"] = t.h4_usd > t.null_p95
        per_tables[per] = t.round(2)
        per_tables[per].to_csv(f"{outd}/per-coin-{per}.csv", index=False)
        up, dn = int((t.h4_vs_v2f > 0.005).sum()), int((t.h4_vs_v2f < -0.005).sum())
        print(per, "coins", len(t), "h4 above v2f", up, "below", dn, "equal", len(t) - up - dn, "| random entry mode above v2f on coins: p50", int(np.percentile(cnt, 50)), "p95", int(np.percentile(cnt, 95)),
              "| coins where h4 is above its own null p95", int(t.h4_above_null_p95.sum()))
    h4.to_csv(f"{outd}/h4-fills.csv.gz", index=False)
    d = h4[h4.taken].copy()                                                                # the layer: the positions the per-coin rule entered (setting 4), by their ENTRY
    virt = d["mode"] > 0
    lay = pd.DataFrame({"coin": d.coin.astype(int), "D": d.D, "vid": d.vid, "sd": d.sd, "rung": d.rung, "d_sig": d.d_sig, "t_in": np.where(virt, d.t_e, d.t_in), "p_in": np.where(virt, d.p_e, d.p_in), "t_out": d.t_out_v2,
                        "p_out": d.p_out_v2, "how": np.where(d.fee_out_v2 == 1.4, 0, 3), "net": d.net_h4, "level": np.where(virt, d.p_e, d.level), "centre": d.centre, "usd": d.net_h4 * BPS_USD, "sym": d.sym, "k": d.k})
    nl, nc = wl.write_layer(lay, kb, outd, "h4_usd", per_tables["last-2-months"])
    print("layer fills", nl, "coins", nc)


if __name__ == "__main__":
    main()
