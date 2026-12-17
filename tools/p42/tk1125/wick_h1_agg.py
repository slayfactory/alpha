#!/usr/bin/env python3
"""TK-1125 H1 aggregation (executor, 17.12.2026): per-coin tables of base vs v2 vs H1, the burst classes (fast <= 30 s / alive > 2 min), the explicit AIN / UAI / ICNT / AGT bursts, the reconcile of variant 0 to the stored v2 fills.
Every number is per coin; no pooled sum and no average anywhere (counts of coins only). Periods (entries, UTC): month 14.10 .. 13.11.2026, two months 14.09 .. 13.11.2026.
  python wick_h1.py agg <attrs> <events> <watch> <wick-only-v2 dir (frozen.npz, run.npz)> <h1 run dir> <out kb dir>"""
import datetime as dt
import os
import sys

import numpy as np
import pandas as pd

import levers as lv
import wick_only as wo
import wick_only_agg as woa
import wick_h1 as h1
from coin_fit import POS

UTC = dt.timezone.utc


def ms(y, m, d):
    return dt.datetime(y, m, d, tzinfo=UTC).timestamp() * 1000.0


PERIODS = {"month": (ms(2026, 10, 14), ms(2026, 11, 14)), "2months": (ms(2026, 9, 14), ms(2026, 11, 14))}
VNAME = {0: "v2", 1: "h1a", 2: "h1b", 3: "h1", 4: "h1c"}
FOUR = ("AINUSDT", "UAIUSDT", "ICNTUSDT", "AGTUSDT")
FAST_MS, ALIVE_MS = 30_000.0, 120_000.0
KEY = ["coin", "sd", "rung", "t_in"]


def per_coin(base, F, lo, hi):
    """One row per coin: fills and $ of the base, v2, H1a, H1b, H1 with entries in [lo, hi)."""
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
    T["h1_minus_v2_usd"] = (T["h1_usd"] - T["v2_usd"]).round(2)
    T["h1_minus_base_usd"] = (T["h1_usd"] - T["base_usd"]).round(2)
    T["h1c_minus_v2_usd"] = (T["h1c_usd"] - T["v2_usd"]).round(2)
    return T.reset_index()


def classes(F, lo, hi):
    """v2 fills of the period by the life of their burst (fade_ms: from the fill to the start of the fade second; NaN = never faded in the tape / no reference) and what each variant did with the SAME fill (key coin, side, rung, t_in)."""
    v0 = F[(F["variant"] == 0) & (F["t_in"] >= lo) & (F["t_in"] < hi)].copy()
    cl = np.where(v0["fade_ms"] <= FAST_MS, "fast_le30s", np.where(v0["fade_ms"] <= ALIVE_MS, "mid_30s_2min", "alive_gt2min_or_never"))
    v0["cls"] = cl
    out = v0[KEY + ["sym", "cls", "fade_ms", "usd", "how", "t_out"]].rename(columns={"usd": "v2_usd", "how": "v2_how", "t_out": "v2_t_out"})
    for v in (1, 2, 3, 4):
        o = F[F["variant"] == v][KEY + ["usd", "how", "t_out"]].rename(columns={"usd": f"{VNAME[v]}_usd", "how": f"{VNAME[v]}_how", "t_out": f"{VNAME[v]}_t_out"})
        out = out.merge(o, on=KEY, how="left")
    return out


def class_table(C, Fh, lo, hi):
    """Per coin x class: v2 fills, their v2 $, what H1 (a + b) did with the same fills (kept: its $ on them; blocked: not filled), what H1b (pull only) did on them; and the fills H1 added (no v2 key)."""
    rows = []
    for (sym, cls), g in C.groupby(["sym", "cls"]):
        kept = g["h1_usd"].notna()
        pulled = g["h1b_usd"].notna()
        rows.append(dict(coin=sym, cls=cls, v2_fills=len(g), v2_usd=round(g["v2_usd"].sum(), 2), h1_kept=int(kept.sum()), h1_usd_on_kept=round(g.loc[kept, "h1_usd"].sum(), 2), v2_usd_on_kept=round(g.loc[kept, "v2_usd"].sum(), 2),
                         h1_blocked=int((~kept).sum()), v2_usd_on_blocked=round(g.loc[~kept, "v2_usd"].sum(), 2), h1b_kept=int(pulled.sum()), h1b_usd_on_kept=round(g.loc[pulled, "h1b_usd"].sum(), 2), v2_usd_on_h1b_kept=round(g.loc[pulled, "v2_usd"].sum(), 2),
                         h1_pulled_exits=int((g["h1_how"] == 7).sum()), h1_pulled_usd=round(g.loc[g["h1_how"] == 7, "h1_usd"].sum(), 2), v2_usd_on_pulled=round(g.loc[g["h1_how"] == 7, "v2_usd"].sum(), 2),
                         h1c_kept=int(g["h1c_usd"].notna().sum()), h1c_usd_on_kept=round(g["h1c_usd"].sum(), 2), v2_usd_on_h1c_kept=round(g.loc[g["h1c_usd"].notna(), "v2_usd"].sum(), 2), h1c_blocked=int(g["h1c_usd"].isna().sum()),
                         v2_usd_on_h1c_blocked=round(g.loc[g["h1c_usd"].isna(), "v2_usd"].sum(), 2), h1c_pulled_exits=int((g["h1c_how"] == 7).sum())))
    T = pd.DataFrame(rows)
    # the fills H1 added: entries with no v2 key (a rung freed earlier by a pulled exit, or re-armed after a block)
    adds = []
    for nm, FH in Fh.items():
        h = FH[(FH["t_in"] >= lo) & (FH["t_in"] < hi)].merge(C[KEY].assign(_v2=1), on=KEY, how="left")
        a = h[h["_v2"].isna()].groupby("sym")["usd"].agg(["size", "sum"]).rename(columns={"size": f"{nm}_added_fills", "sum": f"{nm}_added_usd"})
        a[f"{nm}_added_usd"] = a[f"{nm}_added_usd"].round(2)
        adds.append(a)
    add = pd.concat(adds, axis=1).fillna(0).rename_axis("coin").reset_index()
    return T, add


def block_check(F, variant, lat=4.0):
    """Fills of the variant (a) that sit inside the block of an EARLIER same-side fill of the same coin: te_prev + lat <= te < te_prev + fade_ms + lat (fade_ms finite = the fade second is known); across windows. Must be 0 for the variants with the immediate block."""
    G = F[F["variant"] == variant].sort_values(["sym", "sd", "t_in"])
    rows = []
    for (sym, sd), g in G.groupby(["sym", "sd"]):
        t = g["t_in"].to_numpy()
        end = (g["t_in"] + g["fade_ms"] + lat).to_numpy()
        start = t + lat
        for i in range(1, len(g)):
            m = (start[:i] <= t[i]) & (t[i] < end[:i]) & np.isfinite(end[:i])
            if m.any():
                rows.append(dict(coin=sym, sd=sd, t_in=t[i], usd=g["usd"].iloc[i], blocked_by_t_in=t[:i][m][0]))
    return pd.DataFrame(rows, columns=["coin", "sd", "t_in", "usd", "blocked_by_t_in"])


def reconcile(F, v2run):
    z = np.load(f"{v2run}/run.npz", allow_pickle=True)
    S = pd.DataFrame(z["F"], columns=list(wo.FCOLS))
    S = S[S["setting"] == 4]
    S["usd"] = S["net"] * POS / 1e4
    A = F[F["variant"] == 0]
    m = S[KEY + ["net", "t_out"]].merge(A[KEY + ["net", "t_out"]], on=KEY, how="outer", suffixes=("_v2", "_h1v0"), indicator=True)
    both = m[m["_merge"] == "both"]
    return pd.DataFrame([dict(item="stored v2 headline fills (setting 4)", n=len(S), usd=round(S["usd"].sum(), 4)), dict(item="this run, variant 0", n=len(A), usd=round(A["usd"].sum(), 4)),
                         dict(item="matched on (coin, side, rung, entry time)", n=len(both), usd=np.nan), dict(item="only in v2", n=int((m["_merge"] == "left_only").sum()), usd=np.nan), dict(item="only in this run", n=int((m["_merge"] == "right_only").sum()), usd=np.nan),
                         dict(item="max |net bps difference|", n=np.nan, usd=float((both["net_v2"] - both["net_h1v0"]).abs().max()) if len(both) else np.nan),
                         dict(item="max |exit time difference| ms", n=np.nan, usd=float((both["t_out_v2"] - both["t_out_h1v0"]).abs().max()) if len(both) else np.nan)])


def main(argv):
    attrs, events, watch, wod, rund, kb, v2run = argv[:7]
    os.makedirs(kb, exist_ok=True)
    M0, asyms, df, rank, widx = lv.build_ctx(attrs, events, watch)
    sym_of = {int(i): str(s) for i, s in enumerate(asyms)}
    z = np.load(f"{rund}/run.npz", allow_pickle=True)
    F = pd.DataFrame(z["F"], columns=list(h1.FCOLS))
    Wr = pd.DataFrame(z["W"], columns=list(wo.WCOLS2))
    F["coin"] = F["coin"].astype(int)
    F["setting"] = F["setting"].astype(int)
    F["variant"] = F["setting"].map({v: k for k, v in h1.SETTING.items()}).astype(int)
    F["usd"] = F["net"] * POS / 1e4
    evs = df.copy()
    evs["tk"] = (evs["minute"].astype(np.int64) + 1) * 60_000
    EV = {s: np.sort(g["tk"].to_numpy().astype(np.int64)) for s, g in evs.groupby("sym")}
    TX = {s: np.sort(g["tx_ms"].to_numpy().astype(np.int64)) for s, g in df.groupby("sym")}
    rec = reconcile(F, v2run)
    F = woa.prep(F, EV, TX, sym_of, wo.W24_MS)
    zf = np.load(f"{wod}/frozen.npz", allow_pickle=True)
    base = pd.DataFrame(zf["Bf"], columns=list(zf["bcols"]))
    base["coin"] = base["coin"].astype(int)
    base["sym"] = base["coin"].map(sym_of)
    base["usd"] = base["net"] * POS / 1e4
    rec.to_csv(f"{kb}/reconcile.csv", index=False)
    bc = pd.concat([block_check(F, 1).assign(variant="h1a"), block_check(F, 3).assign(variant="h1")])
    bc.to_csv(f"{kb}/block-check-fills-inside-a-block.csv", index=False)
    print("fills inside the block of an earlier same-side fill: h1a", int((bc["variant"] == "h1a").sum()), "h1", int((bc["variant"] == "h1").sum()), flush=True)
    print(rec.to_string(), flush=True)
    F.drop(columns=["variant"]).to_csv(f"{kb}/fills.csv.gz", index=False, float_format="%.12g")
    Wr.to_csv(f"{kb}/windows.csv.gz", index=False, float_format="%.12g")
    summ = []
    for pn, (lo, hi) in PERIODS.items():
        T = per_coin(base, F, lo, hi)
        T.to_csv(f"{kb}/per-coin-{pn}.csv", index=False)
        d = T[(T["v2_fills"] > 0) | (T["h1_fills"] > 0)]
        summ.append(dict(period=pn, coins_with_a_fill=len(d), h1_above_v2=int((d["h1_minus_v2_usd"] > 0.005).sum()), h1_below_v2=int((d["h1_minus_v2_usd"] < -0.005).sum()), h1_equal_v2=int((d["h1_minus_v2_usd"].abs() <= 0.005).sum()),
                         h1_above_base=int((d["h1_minus_base_usd"] > 0.005).sum()), h1_below_base=int((d["h1_minus_base_usd"] < -0.005).sum()),
                         h1a_above_v2=int(((d["h1a_usd"] - d["v2_usd"]) > 0.005).sum()), h1a_below_v2=int(((d["h1a_usd"] - d["v2_usd"]) < -0.005).sum()),
                         h1b_above_v2=int(((d["h1b_usd"] - d["v2_usd"]) > 0.005).sum()), h1b_below_v2=int(((d["h1b_usd"] - d["v2_usd"]) < -0.005).sum()),
                         h1c_above_v2=int(((d["h1c_usd"] - d["v2_usd"]) > 0.005).sum()), h1c_below_v2=int(((d["h1c_usd"] - d["v2_usd"]) < -0.005).sum()), h1c_equal_v2=int(((d["h1c_usd"] - d["v2_usd"]).abs() <= 0.005).sum())))
        C = classes(F, lo, hi)
        CT, add = class_table(C, {"h1": F[F["variant"] == 3], "h1c": F[F["variant"] == 4]}, lo, hi)
        CT.to_csv(f"{kb}/classes-{pn}.csv", index=False)
        add.to_csv(f"{kb}/h1-added-fills-{pn}.csv", index=False)
        if pn == "2months":
            C.to_csv(f"{kb}/v2-fills-with-burst-life-and-h1-outcome-{pn}.csv.gz", index=False, float_format="%.12g")
    pd.DataFrame(summ).to_csv(f"{kb}/counts-of-coins.csv", index=False)
    # the four coins explicitly: every v2 fill (all days) whose burst was alive > 2 min or never faded, and what H1 did with it
    C = classes(F, 0.0, 1e18)
    E = C[(C["sym"].isin(FOUR)) & (C["cls"] == "alive_gt2min_or_never")].sort_values(["sym", "t_in"]).copy()
    E["t_in_utc"] = pd.to_datetime(E["t_in"], unit="ms").dt.strftime("%Y-%m-%d %H:%M:%S")
    E["in_month"] = (E["t_in"] >= PERIODS["month"][0]) & (E["t_in"] < PERIODS["month"][1])
    E["in_2months"] = (E["t_in"] >= PERIODS["2months"][0]) & (E["t_in"] < PERIODS["2months"][1])
    E["h1_outcome"] = np.where(E["h1_usd"].isna(), "blocked (no fill)", np.where(E["h1_how"] == 7, "pulled target", "kept, centre target"))
    E["h1c_outcome"] = np.where(E["h1c_usd"].isna(), "blocked (no fill)", np.where(E["h1c_how"] == 7, "pulled target", "kept, centre target"))
    E.to_csv(f"{kb}/bursts-AIN-UAI-ICNT-AGT.csv", index=False, float_format="%.6g")
    print("done", flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
