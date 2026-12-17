#!/usr/bin/env python3
"""TK-1125 H6c: the per-coin tables of `wick_h6c.py` - v2 vs V10 vs H6 vs the two new variants, fills and $, for 14.10-13.11.2026 and for 14.09-13.11.2026 (entries, UTC). Per coin only: no pooled sum, no average.
Columns (`fills` = positions entered in the period, `usd` = their net at 500 $ a position, `worst` = the worst fill):
  base  the base layer (5 known rungs, 600-s exit)      v2   the v2 headline (ladder A 40 / 55 / 80 sigma, exit at the live centre)      v10  leg-speed depth, the POOLED floor 15 sigma, all rungs (the stored v3 row)
  h6    H6 = leg-speed depth + the coin's own floor + the coin's own rung rule (`on` of h6-fills.csv.gz)
  h6c   leg-speed depth + the coin's OWN floor, NO rung rule (= `h6all` of the H6 run: every setting-13 fill; not re-run, read from h6-fills.csv.gz; the env H6C_REC reconciles it on a few coins)
  h6n   leg-speed depth, NO floor, no rung rule (setting 14, the new run)
base / v2 / v10 come from the per-coin tables of the H6 run (the same frozen windows, reconciled there to the stored rows).
Usage: python wick_h6c_agg.py <h6c out dir (run.npz)> <kb out dir> <v3 kb dir> <stored burst kb dir> <h6 kb dir (h6-fills.csv.gz, per-coin-last-*.csv)>"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_h6_agg as ha

PERIODS = ha.PERIODS
VARS = ("base", "v2", "v10", "h6", "h6c", "h6n")


def load_run14(outd):
    z = np.load(f"{outd}/run.npz", allow_pickle=False)
    F = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    syms = z["syms"]
    assert set(F["setting"].unique()) <= {14}, set(F["setting"].unique())
    F["sym"] = [str(syms[int(c)]) for c in F["coin"]]
    F["usd"] = F["net"] * ha.BPS_USD
    return F


def reconcile_own(recd, H):
    """The re-run of setting 13 (H6C_MODE=own) on a few coins against h6-fills.csv.gz: fill by fill (coin, window D, rung, side, entry ms) -> the rows of reconcile.csv."""
    z = np.load(f"{recd}/run.npz", allow_pickle=False)
    R = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    R = R[R.setting == 13]
    coins = sorted(R.coin.unique().tolist())
    ref = H[H.coin.isin(coins)]
    key = ["coin", "D", "rung", "sd", "t_in"]
    m = R[key + ["net"]].merge(ref[key + ["net"]], on=key, how="outer", suffixes=("_rerun", "_stored"), indicator=True)
    both = m[m["_merge"] == "both"]
    return dict(check="own-floor re-run (setting 13) vs h6-fills.csv.gz, fill by fill", coins=len(coins), fills_run=len(R), fills_stored=len(ref), fills_only_in_rerun=int((m["_merge"] == "left_only").sum()),
                fills_only_in_stored=int((m["_merge"] == "right_only").sum()), max_abs_net_diff_bps=float((both.net_rerun - both.net_stored).abs().max()) if len(both) else float("nan"))


def main(argv):
    outd, kbout, v3kb, burstkb, h6kb = argv[:5]
    os.makedirs(kbout, exist_ok=True)
    F14 = load_run14(outd)
    H = pd.read_csv(f"{h6kb}/h6-fills.csv.gz", float_precision="round_trip")
    assert (H.setting == 13).all()
    rows = {"h6": H[H.on], "h6c": H, "h6n": F14}
    rec = []
    if os.environ.get("H6C_REC"):
        rec.append(reconcile_own(os.environ["H6C_REC"], H))
    # the layer-side check: the own-floor fills of the H6 run, as read here, are the ones the h6 per-coin table counted
    pd.DataFrame(rec).to_csv(f"{kbout}/reconcile.csv", index=False)
    if rec:
        print(pd.DataFrame(rec).to_string(), flush=True)
    F14.sort_values(["coin", "t_in"]).to_csv(f"{kbout}/h6n-fills.csv.gz", index=False)
    tabs = {}
    for per in PERIODS:
        old = pd.read_csv(f"{h6kb}/per-coin-{per}.csv")
        keep = ["coin"] + [f"{v}_{k}" for v in ("base", "v2", "v10") for k in ("fills", "usd", "worst")]
        t = old[keep].set_index("coin")
        new = ha.per_coin(rows, per)
        new.index.name = "coin"
        t = t.join(new, how="outer").fillna(0)
        # the H6 table counted h6 / h6all itself: the recount from the fills must equal it (same fills, same period)
        chk = old.set_index("coin")[["h6_fills", "h6_usd", "h6all_fills", "h6all_usd"]].join(t[["h6_fills", "h6_usd", "h6c_fills", "h6c_usd"]], how="outer", rsuffix="_new").fillna(0)
        assert (chk.h6_fills == chk.h6_fills_new).all() and (chk.h6all_fills == chk.h6c_fills).all(), per
        assert ((chk.h6_usd - chk.h6_usd_new).abs() < 1e-6).all() and ((chk.h6all_usd - chk.h6c_usd).abs() < 1e-6).all(), per
        for a, b in (("h6c", "v2"), ("h6c", "v10"), ("h6c", "h6"), ("h6n", "v2"), ("h6n", "v10"), ("h6n", "h6"), ("h6n", "h6c")):
            t[f"{a}_vs_{b}"] = t[f"{a}_usd"] - t[f"{b}_usd"]
        t = t.reset_index().sort_values("v2_usd", ascending=False)
        cols = ["coin"] + [f"{v}_{k}" for v in VARS for k in ("fills", "usd", "worst")] + [c for c in t.columns if "_vs_" in c]
        t = t[cols]
        t.to_csv(f"{kbout}/per-coin-{per}.csv", index=False)
        tabs[per] = t
    with open(f"{kbout}/tables.md", "w", encoding="utf-8") as fh:
        for per, t in tabs.items():
            a, b = PERIODS[per]
            fh.write(f"### {per} ({a} .. {b}, entries UTC) - per coin, fills | $ (500 $ a position), no pooled sum\n\n")
            cols = ["coin"] + [f"{v}_{k}" for v in ("v2", "v10", "h6", "h6c", "h6n") for k in ("fills", "usd")] + ["h6c_worst", "h6n_worst"]
            fh.write("| " + " | ".join(cols) + " |\n|" + "---|" * len(cols) + "\n")
            for _, r in t.iterrows():
                if all(r[f"{v}_fills"] == 0 for v in ("v2", "v10", "h6", "h6c", "h6n")):
                    continue
                fh.write("| " + " | ".join([str(r["coin"])] + [(f"{r[c]:.0f}" if c.endswith("fills") else f"{r[c]:+.0f}") for c in cols[1:]]) + " |\n")
            fh.write("\n")
        fh.write("### counts of coins (a count of rows, not a sum of $): coins where A is above / equal / below B in $, over the coins with a fill in A or B\n\n| period | A vs B | above | equal | below |\n|---|---|---|---|---|\n")
        for per, t in tabs.items():
            for a, b in (("h6c", "v2"), ("h6c", "v10"), ("h6c", "h6"), ("h6n", "v2"), ("h6n", "v10"), ("h6n", "h6"), ("h6n", "h6c")):
                m = (t[f"{a}_fills"] > 0) | (t[f"{b}_fills"] > 0)
                d = t.loc[m, f"{a}_usd"] - t.loc[m, f"{b}_usd"]
                fh.write(f"| {per} | {a} vs {b} | {int((d > 0.005).sum())} | {int((d.abs() <= 0.005).sum())} | {int((d < -0.005).sum())} |\n")
    print("agg done: h6n fills", len(F14), "coins", F14.sym.nunique(), "h6c (own floor, no rule) fills", len(H), "coins", H.sym.nunique(), flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
