#!/usr/bin/env python3
"""TK-1125 H1b aggregation (executor, 17.12.2026): per-coin tables of base vs v2 vs H1 (as stored, state reset per window) vs H1 (state carried) vs the H1b variants, the reconcile of the control variants to the stored runs, the fills in the format of
the Trades-tab exporter (`fills.csv.gz`, `windows.csv.gz`, `per-coin-last-2-months.csv` with the column `h1b_usd`). Every number is per coin; no pooled sum and no average anywhere.
Periods (entries, UTC): month 14.10 .. 13.11.2026, two months 14.09 .. 13.11.2026.
  python wick_h1b_agg.py <attrs> <events> <watch> <wick-only-v2 dir (frozen.npz, run.npz)> <h1b run dir> <out kb dir> <stored H1 median-ref fills.csv.gz>"""
import datetime as dt
import os
import sys

import numpy as np
import pandas as pd

import levers as lv
import wick_only as wo
import wick_only_agg as woa
import wick_h1b as hb
from coin_fit import POS

UTC = dt.timezone.utc


def ms(y, m, d):
    return dt.datetime(y, m, d, tzinfo=UTC).timestamp() * 1000.0


PERIODS = {"month": (ms(2026, 10, 14), ms(2026, 11, 14)), "2months": (ms(2026, 9, 14), ms(2026, 11, 14))}
VNAME = {0: "v2", 6: "h1s", 1: "h1", 2: "pull50", 3: "blk", 4: "h1b", 5: "h1bage"}        # variant -> column prefix (h1s = H1 as stored, state reset per window)
SHOW = ("AGTUSDT", "AKEUSDT", "BRUSDT", "LYNUSDT", "UAIUSDT", "AINUSDT", "ICNTUSDT")
FAST_MS, ALIVE_MS = 30_000.0, 120_000.0
KEY = ["coin", "sd", "rung", "t_in"]


def per_coin(base, F, lo, hi):
    """One row per coin: fills and $ of the base and of every variant with entries in [lo, hi)."""
    parts = {}
    b = base[(base["t_in"] >= lo) & (base["t_in"] < hi)]
    parts["base"] = b.groupby("sym")["usd"].agg(["size", "sum"])
    for v, nm in VNAME.items():
        g = F[(F["variant"] == v) & (F["t_in"] >= lo) & (F["t_in"] < hi)]
        parts[nm] = g.groupby("sym")["usd"].agg(["size", "sum"])
    syms = sorted(set().union(*[set(x.index) for x in parts.values()]))
    T = pd.DataFrame(index=pd.Index(syms, name="coin"))
    for nm, x in parts.items():
        T[f"{nm}_fills"] = x["size"].reindex(syms).fillna(0).astype(int)
        T[f"{nm}_usd"] = x["sum"].reindex(syms).fillna(0.0).round(2)
    for nm in ("h1s", "h1", "pull50", "blk", "h1b", "h1bage"):
        T[f"{nm}_minus_v2_usd"] = (T[f"{nm}_usd"] - T["v2_usd"]).round(2)
    T["h1b_minus_h1_usd"] = (T["h1b_usd"] - T["h1_usd"]).round(2)
    T["h1b_minus_h1s_usd"] = (T["h1b_usd"] - T["h1s_usd"]).round(2)
    return T.reset_index()


def classes(F, lo, hi):
    """v2 fills of the period by the life of their burst (fade_ms; NaN = never faded in the tape / no reference) and what every variant did with the SAME fill (key coin, side, rung, entry time)."""
    v0 = F[(F["variant"] == 0) & (F["t_in"] >= lo) & (F["t_in"] < hi)].copy()
    v0["cls"] = np.where(v0["fade_ms"] <= FAST_MS, "fast_le30s", np.where(v0["fade_ms"] <= ALIVE_MS, "mid_30s_2min", "alive_gt2min_or_never"))
    out = v0[KEY + ["sym", "cls", "fade_ms", "usd", "how", "t_out"]].rename(columns={"usd": "v2_usd", "how": "v2_how", "t_out": "v2_t_out"})
    for v, nm in VNAME.items():
        if v == 0:
            continue
        o = F[F["variant"] == v][KEY + ["usd", "how", "t_out"]].rename(columns={"usd": f"{nm}_usd", "how": f"{nm}_how", "t_out": f"{nm}_t_out"})
        out = out.merge(o, on=KEY, how="left")
    return out


def class_table(C, F, lo, hi):
    """Per coin x class of the v2 fills: what H1 (stored), H1 (carried), H1b and H1b-age did with the same fills (kept: n and v2 $ -> own $; not filled: n and the v2 $ lost or saved); the fills a variant has that v2 has not."""
    rows = []
    for (sym, cls), g in C.groupby(["sym", "cls"]):
        r = dict(coin=sym, cls=cls, v2_fills=len(g), v2_usd=round(g["v2_usd"].sum(), 2))
        for nm in ("h1s", "h1", "h1b", "h1bage"):
            kept = g[f"{nm}_usd"].notna()
            r.update({f"{nm}_kept": int(kept.sum()), f"{nm}_usd_on_kept": round(g.loc[kept, f"{nm}_usd"].sum(), 2), f"v2_usd_on_{nm}_kept": round(g.loc[kept, "v2_usd"].sum(), 2),
                      f"{nm}_not_filled": int((~kept).sum()), f"v2_usd_on_{nm}_not_filled": round(g.loc[~kept, "v2_usd"].sum(), 2), f"{nm}_pulled": int((g[f"{nm}_how"] == 7).sum())})
        rows.append(r)
    T = pd.DataFrame(rows)
    adds = []
    for nm in ("h1s", "h1", "h1b", "h1bage"):
        v = [k for k, x in VNAME.items() if x == nm][0]
        FH = F[F["variant"] == v]
        h = FH[(FH["t_in"] >= lo) & (FH["t_in"] < hi)].merge(C[KEY].assign(_v2=1), on=KEY, how="left")
        a = h[h["_v2"].isna()].groupby("sym")["usd"].agg(["size", "sum"]).rename(columns={"size": f"{nm}_added_fills", "sum": f"{nm}_added_usd"})
        a[f"{nm}_added_usd"] = a[f"{nm}_added_usd"].round(2)
        adds.append(a)
    add = pd.concat(adds, axis=1).fillna(0).rename_axis("coin").reset_index()
    return T, add


def stack_table(C, F, lo, hi):
    """Per coin: the v2 fills split by the state of the same-side stack at their decision time (n_open, stack_ret_bps of the v2 run): under water (an open same-side stack with a negative sum of returns) or not, with the v2 $ of each part and how many of
    them H1b did not take. Shows what the under-water state can separate."""
    v0 = F[(F["variant"] == 0) & (F["t_in"] >= lo) & (F["t_in"] < hi)][KEY + ["n_open", "stack_ret_bps"]]
    X = C.merge(v0, on=KEY, how="left")
    X["uw"] = (X["n_open"] > 0) & (X["stack_ret_bps"] < 0)
    X["h1b_taken"] = X["h1b_usd"].notna()
    rows = []
    for (sym, uw), g in X.groupby(["sym", "uw"]):
        rows.append(dict(coin=sym, under_water_stack=bool(uw), v2_fills=len(g), v2_usd=round(g["v2_usd"].sum(), 2), h1b_not_filled=int((~g["h1b_taken"]).sum()), v2_usd_on_h1b_not_filled=round(g.loc[~g["h1b_taken"], "v2_usd"].sum(), 2),
                         v2_fills_winning=int((g["v2_usd"] > 0).sum()), not_filled_winning=int(((~g["h1b_taken"]) & (g["v2_usd"] > 0)).sum())))
    return pd.DataFrame(rows)


def reconcile(F, v2run, stored_h1):
    z = np.load(f"{v2run}/run.npz", allow_pickle=True)
    S = pd.DataFrame(z["F"], columns=list(wo.FCOLS))
    S = S[S["setting"] == 4]
    S["usd"] = S["net"] * POS / 1e4
    rows = []

    def one(name, ref, mine, rounded=False):
        if rounded:                                                       # the stored csv holds 12 significant digits: the times are rounded to 10 ms there
            mine = mine.copy()
            for c in ("t_in", "t_out"):
                mine[c] = mine[c].map(lambda x: float(f"{x:.12g}"))
        m = ref[KEY + ["net", "t_out"]].merge(mine[KEY + ["net", "t_out"]], on=KEY, how="outer", suffixes=("_ref", "_new"), indicator=True)
        both = m[m["_merge"] == "both"]
        rows.extend([dict(item=f"{name}: stored fills", n=len(ref)), dict(item=f"{name}: this run", n=len(mine)), dict(item=f"{name}: matched on (coin, side, rung, entry time)", n=len(both)),
                     dict(item=f"{name}: only in the stored", n=int((m["_merge"] == "left_only").sum())), dict(item=f"{name}: only in this run", n=int((m["_merge"] == "right_only").sum())),
                     dict(item=f"{name}: max |net bps difference|", n=float((both["net_ref"] - both["net_new"]).abs().max()) if len(both) else np.nan),
                     dict(item=f"{name}: max |exit time difference| ms", n=float((both["t_out_ref"] - both["t_out_new"]).abs().max()) if len(both) else np.nan)])

    one("v2 (setting 4) vs the stored v2 run", S, F[F["variant"] == 0])
    one("H1 as stored (setting 103, state reset) vs the stored H1 median-ref run (csv, times to 12 digits)", stored_h1, F[F["variant"] == 6], rounded=True)
    return pd.DataFrame(rows)


def main(argv):
    attrs, events, watch, wod, rund, kb, stored_h1_path = argv[:7]
    os.makedirs(kb, exist_ok=True)
    M0, asyms, df, rank, widx = lv.build_ctx(attrs, events, watch)
    sym_of = {int(i): str(s) for i, s in enumerate(asyms)}
    z = np.load(f"{rund}/run.npz", allow_pickle=True)
    F = pd.DataFrame(z["F"], columns=list(hb.FCOLS))
    Wr = pd.DataFrame(z["W"], columns=[str(c) for c in z["wcols"]])
    F["coin"] = F["coin"].astype(int)
    F["setting"] = F["setting"].astype(int)
    F["variant"] = F["setting"].map({v: k for k, v in hb.SETTING.items()}).astype(int)
    F["usd"] = F["net"] * POS / 1e4
    evs = df.copy()
    evs["tk"] = (evs["minute"].astype(np.int64) + 1) * 60_000
    EV = {s: np.sort(g["tk"].to_numpy().astype(np.int64)) for s, g in evs.groupby("sym")}
    TX = {s: np.sort(g["tx_ms"].to_numpy().astype(np.int64)) for s, g in df.groupby("sym")}
    sh = pd.read_csv(stored_h1_path)
    sh = sh[sh["setting"] == 103].copy()
    sh["coin"] = sh["coin"].astype(int)
    rec = reconcile(F, wod, sh)
    F = woa.prep(F, EV, TX, sym_of, wo.W24_MS)
    zf = np.load(f"{wod}/frozen.npz", allow_pickle=True)
    base = pd.DataFrame(zf["Bf"], columns=list(zf["bcols"]))
    base["coin"] = base["coin"].astype(int)
    base["sym"] = base["coin"].map(sym_of)
    base["usd"] = base["net"] * POS / 1e4
    rec.to_csv(f"{kb}/reconcile.csv", index=False)
    print(rec.to_string(), flush=True)
    F.drop(columns=["variant"]).to_csv(f"{kb}/fills.csv.gz", index=False, float_format="%.15g")
    Wr.to_csv(f"{kb}/windows.csv.gz", index=False, float_format="%.12g")
    for pn, (lo, hi) in PERIODS.items():
        T = per_coin(base, F, lo, hi)
        T.to_csv(f"{kb}/per-coin-{pn}.csv", index=False)
        if pn == "2months":
            T.to_csv(f"{kb}/per-coin-last-2-months.csv", index=False)
        C = classes(F, lo, hi)
        CT, add = class_table(C, F, lo, hi)
        CT.to_csv(f"{kb}/classes-{pn}.csv", index=False)
        stack_table(C, F, lo, hi).to_csv(f"{kb}/stack-state-{pn}.csv", index=False)
        add.to_csv(f"{kb}/added-fills-{pn}.csv", index=False)
        if pn == "2months":
            C.to_csv(f"{kb}/v2-fills-with-burst-life-and-outcomes-2months.csv.gz", index=False, float_format="%.6g")
    # the stack at the fill (diagnostic of the block): per variant, fills in the two months by the number of open same-side positions at the decision
    lo, hi = PERIODS["2months"]
    g = F[(F["t_in"] >= lo) & (F["t_in"] < hi)]
    G = g.groupby(["sym", "variant"]).agg(fills=("usd", "size"), usd=("usd", "sum"), with_open_stack=("n_open", lambda x: int((x > 0).sum())), pulled=("how", lambda x: int((x == 7).sum()))).reset_index()
    G["usd"] = G["usd"].round(2)
    G["variant"] = G["variant"].map(VNAME)
    G.to_csv(f"{kb}/fills-by-variant-2months.csv", index=False)
    print("done", flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
